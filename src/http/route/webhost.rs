pub mod gql_mutation;
pub mod gql_query;

use crate::FrontendAssets;
use crate::http::route::RouterState;
use crate::http::route::webhost::gql_mutation::WebhostMutation;
use crate::http::route::webhost::gql_query::WebhostQuery;
use crate::jwt_manager::JwtManager;
use async_graphql::http::GraphiQLSource;
use async_graphql::{EmptySubscription, Schema};
use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use axum::extract::{Multipart, Path, Request, State};
use axum::http::{HeaderName, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{Html, IntoResponse};
use axum::routing::{get, post, post_service};
use axum::{Extension, Json, Router, middleware};
use axum_embed::{FallbackBehavior, ServeEmbed};
use axum_extra::extract::cookie::Cookie;
use axum_openapi3::utoipa::openapi::{InfoBuilder, OpenApiBuilder};
use axum_openapi3::{AddRoute, build_openapi, endpoint};
use ferry_ap::db;
use ferry_ap::db::create_seed;
use ferry_ap::db::seed::GetSeedResponse;
use ferry_ap::word_list::to_words;
use serde::{Deserialize, Serialize};
use tower_cookies::cookie::time::{Duration, OffsetDateTime};
use tower_cookies::{CookieManagerLayer, Cookies};
use tower_http::cors::CorsLayer;
use tracing::error;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Clone)]
struct SchemaExtensionData {
    schema: Schema<WebhostQuery, WebhostMutation, EmptySubscription>,
}

#[derive(Clone)]
pub struct WebhostAuthData {
    session_id: Uuid,
} 

#[derive(Serialize, Deserialize)]
pub struct JwtClaims {
    room_id: Vec<u8>
}

pub fn create_webhost_router(config: &crate::config::Config) -> Router<RouterState> {
    let gql_schema = Schema::build(WebhostQuery, WebhostMutation, EmptySubscription).finish();
    let jwt_manager = JwtManager::new();

    let frontend_assets = ServeEmbed::<FrontendAssets>::with_parameters(
        Some("index.html".to_string()),
        FallbackBehavior::Ok,
        Some("index.html".to_string()),
    );

    Router::<RouterState>::new()
        .route("/api/graphql", get(graphiql).post(graphql_handler))
        .add(openapi())
        .add(post_seed())
        .add(get_seed())
        .add(create_room_from_seed())
        .fallback_service(frontend_assets)
        .layer(middleware::from_fn(auth))
        .layer(Extension(jwt_manager))
        .layer(Extension(config.clone()))
        .layer(Extension(SchemaExtensionData { schema: gql_schema }))
        .layer(
            CorsLayer::new()
                .allow_origin("*".parse::<HeaderValue>().unwrap())
                .allow_headers(["content-type".parse::<HeaderName>().unwrap()]),
        )
        .layer(CookieManagerLayer::new())
}

async fn graphiql() -> impl IntoResponse {
    Html(GraphiQLSource::build().endpoint("/api/graphql").finish())
}

async fn graphql_handler(
    state: State<RouterState>,
    schema: Extension<SchemaExtensionData>,
    webhost_auth: Extension<WebhostAuthData>,
    config: Extension<crate::config::Config>,
    jwt_manager: Extension<JwtManager>,
    req: GraphQLRequest,
) -> GraphQLResponse {
    schema
        .schema
        .execute(
            req.into_inner()
                .data(state.0)
                .data(webhost_auth.0)
                .data(config.0)
                .data(jwt_manager.0),
        )
        .await
        .into()
}

async fn auth(cookies: Cookies, mut request: Request, next: Next) -> impl IntoResponse {
    let session_id = if let Some(mut session_id) = cookies.get("session")
        && let Ok(session_id) = Uuid::parse_str(session_id.value())
    {
        session_id
    } else {
        Uuid::new_v4()
    };

    cookies.add({
        let mut cookie = Cookie::new("session", session_id.to_string());
        cookie.set_expires(OffsetDateTime::now_utc() + Duration::days(365));
        cookie
    });

    request
        .extensions_mut()
        .insert(WebhostAuthData { session_id });

    next.run(request).await
}

#[endpoint(
    method = "GET",
    path = "/api/openapi",
    description = "Get openapi schema"
)]
async fn openapi(_: State<RouterState>) -> impl IntoResponse {
    let openapi = build_openapi(|| {
        OpenApiBuilder::new().info(InfoBuilder::new().title("Ferry").version("0.1"))
    });

    Json(openapi)
}

#[derive(Serialize)]
struct PostSeedResponse {
    seed_uuid: String,
}

#[endpoint(
    method = "POST",
    path = "/api/seed",
    description = "Import a seed into the multiworld server"
)]
async fn post_seed(
    state: State<RouterState>,
    webhost_auth: Extension<WebhostAuthData>,
    mut multipart: Multipart,
) -> Result<Json<PostSeedResponse>, StatusCode> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| StatusCode::BAD_REQUEST)?
    {
        if field.name().is_some_and(|name| name == "file") {
            let bytes = field
                .bytes()
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            let seed_uuid = create_seed(state.db.db(), &bytes, webhost_auth.session_id)
                .await
                .map_err(|e| {
                    error!("Error importing seed: {}", e);
                    StatusCode::INTERNAL_SERVER_ERROR
                })?;

            return Ok(Json(PostSeedResponse {
                seed_uuid: seed_uuid.to_string(),
            }));
        }
    }

    Err(StatusCode::BAD_REQUEST)
}

#[derive(Deserialize, ToSchema)]
struct SeedPath {
    seed: String,
}

#[endpoint(
    method = "GET",
    path = "/api/seed/{seed}",
    description = "Get information about an uploaded seed"
)]
async fn get_seed(
    state: State<RouterState>,
    Path(SeedPath { seed }): Path<SeedPath>,
) -> Result<Json<GetSeedResponse>, StatusCode> {
    let seed = Uuid::parse_str(&seed).map_err(|_| StatusCode::NOT_FOUND)?;
    let seed_details = state
        .db
        .seed(&seed)
        .get_seed()
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(Json(seed_details))
}

#[derive(Serialize)]
struct CreateRoomFromSeedResponse {
    room_id: String,
}

#[endpoint(
    method = "POST",
    path = "/api/seed/{seed}",
    description = "Get information about an uploaded seed"
)]
async fn create_room_from_seed(
    state: State<RouterState>,
    webhost_auth: Extension<WebhostAuthData>,
    Path(SeedPath { seed }): Path<SeedPath>,
) -> Result<Json<CreateRoomFromSeedResponse>, StatusCode> {
    let seed = Uuid::parse_str(&seed).map_err(|_| StatusCode::NOT_FOUND)?;
    let room_id = db::create_room(state.db.db(), &seed, webhost_auth.session_id)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok(Json(CreateRoomFromSeedResponse {
        room_id: to_words(&room_id),
    }))
}

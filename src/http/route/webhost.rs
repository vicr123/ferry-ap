pub mod gql_query;
pub mod gql_mutation;

use async_graphql::http::GraphiQLSource;
use async_graphql::{EmptyMutation, EmptySubscription, Object, Schema};
use async_graphql_axum::GraphQL;
use crate::http::route::RouterState;
use axum::extract::{Multipart, Path, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse};
use axum::routing::{get, post, post_service};
use axum::{Json, Router};
use axum_openapi3::utoipa::IntoParams;
use axum_openapi3::utoipa::openapi::{InfoBuilder, OpenApiBuilder};
use axum_openapi3::{AddRoute, build_openapi, endpoint};
use ferry_ap::db;
use ferry_ap::db::{create_seed};
use serde::{Deserialize, Serialize};
use tracing::error;
use utoipa::ToSchema;
use uuid::Uuid;
use ferry_ap::db::seed::GetSeedResponse;
use ferry_ap::word_list::to_words;
use crate::http::route::webhost::gql_mutation::WebhostMutation;
use crate::http::route::webhost::gql_query::WebhostQuery;

pub fn create_webhost_router() -> Router<RouterState> {
    let gql_schema = Schema::build(WebhostQuery, WebhostMutation, EmptySubscription).finish();

    Router::<RouterState>::new()
        .route("/", get(|| async { "ferry" }))
        .route("/api/graphql", get(graphiql).post_service(GraphQL::new(gql_schema)))
        .add(openapi())
        .add(post_seed())
        .add(get_seed())
        .add(create_room_from_seed())
}

async fn graphiql() -> impl IntoResponse {
    Html(GraphiQLSource::build().endpoint("/api/graphql").finish())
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
            let seed_uuid = create_seed(state.db.db(), &bytes).await.map_err(|e| {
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
    let seed_details = state.db.seed(&seed).get_seed()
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
    Path(SeedPath { seed }): Path<SeedPath>,
) -> Result<Json<CreateRoomFromSeedResponse>, StatusCode> {
    let seed = Uuid::parse_str(&seed).map_err(|_| StatusCode::NOT_FOUND)?;
    let room_id = db::create_room(state.db.db(), &seed)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok(Json(CreateRoomFromSeedResponse {
        room_id: to_words(&room_id),
    }))
}

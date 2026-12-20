use axum::extract::{Multipart, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Json, Router};
use axum::routing::{get, post};
use serde::Serialize;
use tracing::error;
use uuid::Uuid;
use ferry_ap::db::create_seed;
use crate::http::route::RouterState;

pub fn create_webhost_router() -> Router<RouterState> {
    Router::<RouterState>::new().route("/", get(|| async { "ferry" })).route("/api/seed", post(post_seed)).route("/api/seed/{uuid}", get(get_seed))
}

#[derive(Serialize)]
struct PostSeedResponse {
    seed_uuid: String,
}

async fn post_seed(state: State<RouterState>, mut multipart: Multipart) -> Result<Json<PostSeedResponse>, StatusCode> {
    while let Some(field) = multipart.next_field().await.map_err(|_| StatusCode::BAD_REQUEST)? {
        if field.name().is_some_and(|name| name == "file") {
            let bytes = field.bytes().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            let seed_uuid = create_seed(state.db.clone(), &bytes).await.map_err(|e| {
                error!("Error importing seed: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;

            return Ok(Json(PostSeedResponse {
                seed_uuid: seed_uuid.to_string(),
            }))
        }
    }

    Err(StatusCode::BAD_REQUEST)
}

async fn get_seed(state: State<RouterState>) -> Result<(), StatusCode> {
    Err(StatusCode::NOT_FOUND)
}
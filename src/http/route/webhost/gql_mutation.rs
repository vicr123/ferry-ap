use crate::http::route::RouterState;
use crate::http::route::webhost::{CreateRoomFromSeedResponse, WebhostAuthData};
use async_graphql::{Context, Object, SimpleObject, Upload};
use axum::Json;
use axum::http::StatusCode;
use ferry_ap::db;
use ferry_ap::db::create_seed;
use ferry_ap::word_list::to_words;
use std::io::Read;
use uuid::Uuid;

pub struct WebhostMutation;

#[derive(SimpleObject)]
pub struct ImportSeedResponse {
    pub seed: String,
}

#[derive(SimpleObject)]
pub struct SpawnRoomResponse {
    pub room_id: String,
}

#[Object]
impl WebhostMutation {
    async fn import_seed(
        &self,
        ctx: &Context<'_>,
        seed_file: Upload,
    ) -> async_graphql::Result<ImportSeedResponse> {
        let state = ctx.data::<RouterState>()?;
        let webhost_auth = ctx.data::<WebhostAuthData>()?;
        let seed_file = seed_file.value(ctx)?;

        let mut bytes = Vec::new();
        seed_file.into_read().read_to_end(&mut bytes)?;

        let seed_uuid = create_seed(state.db.db(), &bytes, webhost_auth.session_id).await?;

        Ok(ImportSeedResponse {
            seed: seed_uuid.into(),
        })
    }

    async fn spawn_room(
        &self,
        ctx: &Context<'_>,
        seed: String,
    ) -> async_graphql::Result<SpawnRoomResponse> {
        let state = ctx.data::<RouterState>()?;
        let webhost_auth = ctx.data::<WebhostAuthData>()?;
        let uuid = Uuid::parse_str(&seed)?;

        let room_id = db::create_room(state.db.db(), &uuid, webhost_auth.session_id).await?;

        Ok(SpawnRoomResponse {
            room_id: to_words(&room_id),
        })
    }
}

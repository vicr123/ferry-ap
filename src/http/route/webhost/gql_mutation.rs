use crate::http::route::RouterState;
use crate::http::route::webhost::gql_query::Room;
use crate::http::route::webhost::{JwtClaims, WebhostAuthData};
use crate::jwt_manager::JwtManager;
use async_graphql::{Context, Enum, Object, SimpleObject, Upload};
use ferry_ap::db;
use ferry_ap::db::create_seed;
use ferry_ap::word_list::{from_words, to_words};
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

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum RoomPassword {
    Password,
    AdminPassword,
}

#[derive(SimpleObject)]
pub struct OperationResult {
    ok: bool,
}

impl OperationResult {
    pub fn success() -> Self {
        OperationResult { ok: true }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum CollectReleaseOperation {
    Collect,
    Release,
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

    async fn change_room_password(
        &self,
        ctx: &Context<'_>,
        room_id: String,
        password_type: RoomPassword,
        password: Option<String>,
        modification_token: String,
    ) -> async_graphql::Result<OperationResult> {
        let state = ctx.data::<RouterState>()?;
        let room_id = from_words(&room_id)?;

        verify_modification_token(ctx, &room_id, &modification_token)?;

        let room_db = state.db.room(&room_id);
        match password_type {
            RoomPassword::Password => {
                room_db
                    .update_room_password(password.as_ref().map(|s| s.as_str()))
                    .await?;

                let room_controller = state.create_room_controller(&room_id).await;
                room_controller.disconnect_players().await;
            }
            RoomPassword::AdminPassword => {
                room_db
                    .update_room_admin_password(password.as_ref().map(|s| s.as_str()))
                    .await?;
            }
        }

        Ok(OperationResult::success())
    }

    async fn check_locations(
        &self,
        ctx: &Context<'_>,
        room_id: String,
        player: i64,
        locations: Vec<i64>,
        modification_token: String,
    ) -> async_graphql::Result<OperationResult> {
        let state = ctx.data::<RouterState>()?;
        let room_id = from_words(&room_id)?;

        verify_modification_token(ctx, &room_id, &modification_token)?;

        let room_controller = state.create_room_controller(&room_id).await;
        room_controller.check_locations(player, &locations).await?;

        Ok(OperationResult::success())
    }

    async fn collect_release_locations(
        &self,
        ctx: &Context<'_>,
        room_id: String,
        player: i64,
        operation: CollectReleaseOperation,
        modification_token: String,
    ) -> async_graphql::Result<OperationResult> {
        let state = ctx.data::<RouterState>()?;
        let room_id = from_words(&room_id)?;

        verify_modification_token(ctx, &room_id, &modification_token)?;

        let room_controller = state.create_room_controller(&room_id).await;
        match operation {
            CollectReleaseOperation::Collect => {
                room_controller.collect_game(player).await?;
            }
            CollectReleaseOperation::Release => {
                room_controller.release_game(player).await?;
            }
        }

        Ok(OperationResult::success())
    }

    async fn disconnect_players(&self, ctx: &Context<'_>, room_id: String, modification_token: String) -> async_graphql::Result<OperationResult> {
        let state = ctx.data::<RouterState>()?;
        let room_id = from_words(&room_id)?;

        verify_modification_token(ctx, &room_id, &modification_token)?;

        let room_controller = state.create_room_controller(&room_id).await;
        room_controller.disconnect_players().await;

        Ok(OperationResult::success())
    }
}

fn verify_modification_token(
    ctx: &Context,
    room_id: &[u8],
    modification_token: &str,
) -> async_graphql::Result<()> {
    let state = ctx.data::<RouterState>()?;
    let jwt = ctx.data::<JwtManager>()?;

    let jwt_claims = jwt.verify::<JwtClaims>(&modification_token)?;
    if jwt_claims.custom.room_id != room_id {
        Err(async_graphql::Error::new("Invalid modification token"))
    } else {
        Ok(())
    }
}

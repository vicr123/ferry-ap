use crate::http::route::RouterState;
use crate::http::route::webhost::{JwtClaims, WebhostAuthData, auth};
use crate::jwt_manager::JwtManager;
use async_graphql::{Context, Error, ErrorExtensions, Object, SimpleObject};
use axum::http::StatusCode;
use clap::builder::Str;
use ferry_ap::util::check_password;
use ferry_ap::word_list::{from_words, to_words};
use jwt_simple::claims::Claims;
use jwt_simple::prelude::{Duration, JWTClaims};
use uuid::Uuid;

pub struct WebhostQuery;

#[derive(SimpleObject, Clone)]
pub struct Seed {
    id: String,
    games: Vec<Game>,
}

#[derive(SimpleObject, Clone)]
pub struct Game {
    name: String,
    datapackage: String,
}

#[derive(SimpleObject, Clone)]
pub struct Room {
    id: String,
    seed: String,
    connection_url: String,
    is_creator: bool,
    is_admin: bool,
    has_password: bool,
    has_admin_password: bool,
    players: Vec<Player>,
    games: Vec<Game>,
}

#[derive(SimpleObject, Clone)]
pub struct Player {
    name: String,
    number: i64,
    game: Game,
    checked_locations: Vec<i64>,
    missing_locations: Vec<i64>,
}

pub enum RoomAdministrationTokenError {
    Unauthorized,
    AdminPasswordRequired,
    AdminPasswordIncorrect,
}

impl ErrorExtensions for RoomAdministrationTokenError {
    fn extend(&self) -> Error {
        Error::new(match self {
            RoomAdministrationTokenError::Unauthorized => "Unauthorized",
            RoomAdministrationTokenError::AdminPasswordRequired => "Admin password required",
            RoomAdministrationTokenError::AdminPasswordIncorrect => "Admin password incorrect",
        })
        .extend_with(|_, e| match self {
            RoomAdministrationTokenError::Unauthorized => e.set("code", "UNAUTHORIZED"),
            RoomAdministrationTokenError::AdminPasswordRequired => {
                e.set("code", "ADMIN_PASSWORD_REQUIRED")
            }
            RoomAdministrationTokenError::AdminPasswordIncorrect => {
                e.set("code", "ADMIN_PASSWORD_INCORRECT")
            }
        })
    }
}

#[Object]
impl WebhostQuery {
    async fn user_seeds(&self, ctx: &Context<'_>) -> async_graphql::Result<Vec<Seed>> {
        let state = ctx.data::<RouterState>()?;
        let auth = ctx.data::<WebhostAuthData>()?;
        let seeds = state.db.clone().user_seeds(&auth.session_id).await?;

        Ok(seeds
            .iter()
            .map(|seed| Seed {
                id: seed.seed.clone(),
                games: Vec::new(),
            })
            .collect())
    }

    async fn seed(&self, ctx: &Context<'_>, seed: String) -> async_graphql::Result<Seed> {
        let state = ctx.data::<RouterState>()?;
        let uuid = Uuid::parse_str(&seed)?;

        let lookahead = ctx.look_ahead();
        let need_games = lookahead.field("games").exists();

        let db_seed = state.db.seed(&uuid);
        let seed = db_seed.clone().get_seed().await?;
        let games = if need_games {
            let games = db_seed.get_seed_games().await?;

            games
                .iter()
                .map(|(game_name, _)| Game {
                    name: game_name.clone(),
                    datapackage: "".into(),
                })
                .collect()
        } else {
            Vec::new()
        };

        Ok(Seed {
            id: seed.seed,
            games,
        })
    }

    async fn room(&self, ctx: &Context<'_>, room: String) -> async_graphql::Result<Room> {
        let state = ctx.data::<RouterState>()?;
        let auth = ctx.data::<WebhostAuthData>()?;
        let config = ctx.data::<crate::config::Config>()?;
        let room_id = from_words(&room)?;

        let lookahead = ctx.look_ahead();
        let need_players = lookahead.field("players").exists();
        let need_games =
            lookahead.field("games").exists() || lookahead.field("players").field("games").exists();
        let need_locations = lookahead
            .field("players")
            .field("checkedLocations")
            .exists()
            || lookahead
                .field("players")
                .field("missingLocations")
                .exists();

        let connection_url = config
            .hosts
            .rooms
            .first()
            .map(|r| r.replace("{room}", &room))
            .unwrap_or_else(|| room.clone());

        let db_room = state.db.room(&room_id);
        let room = db_room.clone().get_room().await?;

        let games = if need_games {
            let datapackages = db_room.clone().room_datapackage().await?;
            datapackages
                .iter()
                .map(|(game, datapackage)| Game {
                    name: game.clone(),
                    datapackage: serde_json::to_string(datapackage).unwrap(),
                })
                .collect()
        } else {
            Vec::new()
        };

        let locations = if need_locations {
            db_room.clone().all_locations().await?
        } else {
            Vec::new()
        };

        let players = if need_players {
            let players = db_room.room_players().await?;
            players
                .iter()
                .map(|player| {
                    let all_locations = locations
                        .iter()
                        .filter(|l| l.sender_number == player.number)
                        .collect::<Vec<_>>();
                    Player {
                        name: player.name.clone(),
                        number: player.number,
                        game: games
                            .iter()
                            .find(|g| g.name == player.game)
                            .unwrap()
                            .clone(),
                        missing_locations: all_locations
                            .iter()
                            .filter_map(|l| {
                                if l.checked_at.is_none() {
                                    Some(l.sender_location)
                                } else {
                                    None
                                }
                            })
                            .collect(),
                        checked_locations: all_locations
                            .iter()
                            .filter_map(|l| {
                                if l.checked_at.is_some() {
                                    Some(l.sender_location)
                                } else {
                                    None
                                }
                            })
                            .collect(),
                    }
                })
                .collect()
        } else {
            Vec::new()
        };

        Ok(Room {
            id: to_words(&room_id),
            seed: room.seed.to_string(),
            connection_url,
            is_creator: room.creator == auth.session_id,
            is_admin: room.admins.contains(&auth.session_id),
            has_password: room.password.is_some(),
            has_admin_password: room.server_password.is_some(),
            players,
            games,
        })
    }

    async fn room_administration_token(
        &self,
        ctx: &Context<'_>,
        room: String,
        admin_password: Option<String>,
    ) -> async_graphql::Result<String> {
        let state = ctx.data::<RouterState>()?;
        let auth = ctx.data::<WebhostAuthData>()?;
        let jwt = ctx.data::<JwtManager>()?;
        let room_id = from_words(&room)?;

        let db_room = state.db.room(&room_id);
        let room = db_room.clone().get_room().await?;

        if room.creator != auth.session_id && !room.admins.contains(&auth.session_id) {
            let Some(db_admin_password) = room.server_password else {
                return Err(RoomAdministrationTokenError::Unauthorized.extend());
            };

            let Some(admin_password) = admin_password else {
                return Err(RoomAdministrationTokenError::AdminPasswordRequired.extend());
            };

            if !check_password(Some(&admin_password), Some(&db_admin_password))? {
                return Err(RoomAdministrationTokenError::AdminPasswordIncorrect.extend());
            }
        }

        let claims = Claims::with_custom_claims(JwtClaims { room_id }, Duration::from_hours(1));
        Ok(jwt.sign(claims)?)
    }
}

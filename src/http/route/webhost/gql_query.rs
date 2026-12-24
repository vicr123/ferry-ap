use crate::http::route::RouterState;
use async_graphql::{Context, Object, SimpleObject};
use axum::http::StatusCode;
use clap::builder::Str;
use ferry_ap::word_list::{from_words, to_words};
use uuid::Uuid;
use crate::http::route::webhost::{auth, WebhostAuthData};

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
    players: Vec<Player>,
    games: Vec<Game>,
}

#[derive(SimpleObject, Clone)]
pub struct Player {
    name: String,
    game: Game,
}

#[Object]
impl WebhostQuery {
    async fn user_seeds(&self, ctx: &Context<'_>) -> async_graphql::Result<Vec<Seed>> {
        let state = ctx.data::<RouterState>()?;
        let auth = ctx.data::<WebhostAuthData>()?;
        let seeds = state.db.clone().user_seeds(&auth.session_id).await?;
        
        Ok(seeds.iter().map(|seed| Seed {
            id: seed.seed.clone(),
            games: Vec::new(),
        }).collect())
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
        let room_id = from_words(&room)?;

        let lookahead = ctx.look_ahead();
        let need_players = lookahead.field("players").exists();
        let need_games =
            lookahead.field("games").exists() || lookahead.field("players").field("games").exists();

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

        let players = if need_players {
            let players = db_room.room_players().await?;
            players
                .iter()
                .map(|player| Player {
                    name: player.name.clone(),
                    game: games
                        .iter()
                        .find(|g| g.name == player.game)
                        .unwrap()
                        .clone(),
                })
                .collect()
        } else {
            Vec::new()
        };

        Ok(Room {
            id: to_words(&room_id),
            players,
            games,
        })
    }
}

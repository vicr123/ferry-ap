use std::collections::HashMap;
use serde::Serialize;
use sqlx::{Pool, Postgres, Row};
use uuid::Uuid;
use crate::multiworld_parsing::{ReleaseCollectMode, RemainingMode};

#[derive(Clone)]
pub struct SeedWrapper {
    db: Pool<Postgres>,
    uuid: Uuid
}

impl SeedWrapper {
    pub fn new(db: Pool<Postgres>, uuid: Uuid) -> Self {
        Self { db, uuid }
    }

    pub async fn get_seed(self) -> anyhow::Result<GetSeedResponse> {
        let row = sqlx::query("SELECT id, creation, seed_name, password, server_password, release_mode, collect_mode, remaining_mode, hint_cost, location_check_points, disable_item_cheat, generator_version_major, generator_version_minor, generator_version_build, COUNT(*) AS player_count FROM seeds.seeds NATURAL JOIN seeds.players WHERE seeds.id = $1 GROUP BY seeds.id")
            .bind(&self.uuid)
            .fetch_one(&self.db)
            .await?;

        Ok(GetSeedResponse {
            seed: self.uuid.to_string(),
            creation_time: row.try_get("creation")?,
            seed_name: row.try_get("seed_name")?,
            password: row.try_get::<Option<String>, _>("password")?.is_some(),
            server_password: row
                .try_get::<Option<String>, _>("server_password")?
                .is_some(),
            release_mode: row.try_get("release_mode")?,
            collect_mode: row.try_get("collect_mode")?,
            remaining_mode: row.try_get("remaining_mode")?,
            hint_cost: row.try_get("hint_cost")?,
            location_check_points: row.try_get("location_check_points")?,
            disable_item_cheat: row.try_get("disable_item_cheat")?,
            generator_version: (
                row.try_get("generator_version_major")?,
                row.try_get("generator_version_minor")?,
                row.try_get("generator_version_build")?,
            ),
            player_count: row.try_get("player_count")?,
        })
    }


    pub async fn get_seed_games(self) -> anyhow::Result<HashMap<String, String>> {
        let rows = sqlx::query("SELECT game, datapackage_checksum FROM seeds.games WHERE seed = $1")
            .bind(&self.uuid)
            .fetch_all(&self.db)
            .await?;

        rows.iter()
            .map(|row| Ok((row.try_get("game")?, row.try_get("datapackage_checksum")?)))
            .collect()
    }
}


#[derive(Serialize)]
pub struct GetSeedResponse {
    pub seed: String,
    pub creation_time: chrono::DateTime<chrono::Utc>,
    pub seed_name: String,
    pub password: bool,
    pub server_password: bool,
    pub release_mode: ReleaseCollectMode,
    pub collect_mode: ReleaseCollectMode,
    pub remaining_mode: RemainingMode,
    pub hint_cost: i64,
    pub location_check_points: i64,
    pub disable_item_cheat: bool,
    pub generator_version: (i64, i64, i64),
    pub player_count: i64,
}

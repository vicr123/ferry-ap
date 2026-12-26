pub mod room;
pub mod seed;

use crate::db::room::RoomWrapper;
use crate::db::seed::{GetSeedResponse, SeedWrapper};
use crate::multiworld_parsing::Multiworld;
use crate::util::hash_password;
use async_trait::async_trait;
use chrono::Local;
use runzip::{ReadAt, ZipExtractor};
use serde_pickle::HashableValue;
use sqlx::{Pool, Postgres, Row};
use std::str::FromStr;
use uuid::Uuid;

struct SeedFile<'a>(&'a [u8]);

#[async_trait]
impl ReadAt for SeedFile<'_> {
    async fn read_at(&self, offset: u64, buf: &mut [u8]) -> anyhow::Result<usize> {
        let chunk = &self.0[offset as usize..][..buf.len()];
        buf.copy_from_slice(chunk);
        Ok(chunk.len())
    }

    fn size(&self) -> u64 {
        self.0.len() as u64
    }
}

pub async fn create_seed(
    db: Pool<Postgres>,
    seed_file: &[u8],
    creator: Uuid,
) -> anyhow::Result<Uuid> {
    let extractor = ZipExtractor::new(SeedFile(seed_file).into());
    let entries = extractor.list_files().await?;

    let archipelago_file = entries
        .iter()
        .find(|entry| entry.file_name.ends_with(".archipelago"))
        .ok_or(anyhow::anyhow!("No archipelago file found"))?;
    let archipelago_file = extractor.extract_to_memory(archipelago_file).await?;

    let multiworld = Multiworld::new_from_archipelago_file(&archipelago_file)?;

    let uuid = Uuid::new_v4();
    let mut transaction = db.begin().await?;
    sqlx::query("INSERT INTO seeds.seeds(id, creator, seed_name, password, server_password, release_mode, collect_mode, remaining_mode, countdown_mode, hint_cost, location_check_points, disable_item_cheat, generator_version_major, generator_version_minor, generator_version_build) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)")
        .bind(uuid)
        .bind(creator)
        .bind(multiworld.seed_name)
        .bind(hash_password(multiworld.server_options.password.as_deref())?)
        .bind(hash_password(multiworld.server_options.server_password.as_deref())?)
        .bind(multiworld.server_options.release_mode)
        .bind(multiworld.server_options.collect_mode)
        .bind(multiworld.server_options.remaining_mode)
        .bind(multiworld.server_options.countdown_mode)
        .bind(multiworld.server_options.hint_cost)
        .bind(multiworld.server_options.location_check_points)
        .bind(multiworld.server_options.disable_item_cheat)
        .bind(multiworld.version.0)
        .bind(multiworld.version.1)
        .bind(multiworld.version.2)
        .execute(&mut *transaction)
        .await?;

    {
        let games_length = multiworld.datapackage.len();
        let mut games = Vec::with_capacity(games_length);
        let mut checksum = Vec::with_capacity(games_length);
        let mut datapackage_data = Vec::with_capacity(games_length);

        for (game, datapackage) in &multiworld.datapackage {
            games.push(game.clone());
            checksum.push(datapackage.checksum.clone());
            datapackage_data.push(serde_json::to_string(datapackage)?);
        }

        sqlx::query("INSERT INTO seeds.datapackages(game, checksum, opaque_data) SELECT * FROM UNNEST($1::text[], $2::text[], $3::bytea[]) ON CONFLICT DO NOTHING")
            .bind(&games)
            .bind(&checksum)
            .bind(&datapackage_data)
            .execute(&mut *transaction).await?;

        sqlx::query("INSERT INTO seeds.games(seed, game, datapackage_checksum) SELECT $1, * FROM UNNEST($2::text[], $3::text[]) ON CONFLICT DO NOTHING")
            .bind(&uuid)
            .bind(&games)
            .bind(&checksum)
            .execute(&mut *transaction).await?;
    }

    {
        let players_length = multiworld.slot_info.len();
        let mut player_number = Vec::with_capacity(players_length);
        let mut player_name = Vec::with_capacity(players_length);
        let mut player_game = Vec::with_capacity(players_length);
        let mut player_slot_data = Vec::with_capacity(players_length);

        for (number, slot_info) in multiworld.slot_info {
            player_number.push(number);
            player_name.push(slot_info.player_name);
            player_game.push(slot_info.game.clone());

            let slot_data = multiworld.slot_data.get(&number).unwrap();

            // let result = serde_pickle::from_value::<serde_json::Value>(slot_data.clone())?;
            let result = build_json_from_pickle(slot_data.clone())?;
            player_slot_data.push(serde_json::to_string(&result)?);
        }

        sqlx::query("INSERT INTO seeds.players(seed, number, name, game, slot_data) SELECT $1, * FROM UNNEST($2::bigint[], $3::text[], $4::text[], $5::bytea[])")
            .bind(&uuid)
            .bind(&player_number)
            .bind(&player_name)
            .bind(&player_game)
            .bind(&player_slot_data)
            .execute(&mut *transaction).await?;
    }

    {
        let mut player_number = Vec::new();
        let mut start_items = Vec::new();
        for (player, items) in multiworld.precollected_items {
            for item in items {
                player_number.push(player);
                start_items.push(item);
            }
        }

        let mut now = Local::now();
        let mut time = Vec::new();
        for _ in &start_items {
            time.push(now);
            now -= chrono::Duration::microseconds(1);
        }

        sqlx::query("INSERT INTO seeds.player_extra_inventory(seed, player_number, item, time) SELECT $1, * FROM UNNEST($2::bigint[], $3::bigint[], $4::timestamptz[])")
            .bind(&uuid)
            .bind(&player_number)
            .bind(&start_items)
            .bind(&time)
            .execute(&mut *transaction).await?;
    }

    {
        let mut sender_number = Vec::new();
        let mut sender_location = Vec::new();
        let mut receiver_number = Vec::new();
        let mut receiver_location = Vec::new();
        let mut item_flags = Vec::new();

        for (sender, locations_map) in multiworld.locations {
            for (location, location_data) in locations_map {
                sender_number.push(sender);
                sender_location.push(location);
                receiver_number.push(location_data.receiving_player);
                receiver_location.push(location_data.item);
                item_flags.push(location_data.item_flags);
            }
        }

        sqlx::query("INSERT INTO seeds.player_location_checks(seed, sender_number, sender_location, receiver_number, receiver_item, item_flags) SELECT $1, * FROM UNNEST($2::bigint[], $3::bigint[], $4::bigint[], $5::bigint[], $6::bigint[])")
            .bind(uuid)
            .bind(&sender_number)
            .bind(&sender_location)
            .bind(&receiver_number)
            .bind(&receiver_location)
            .bind(&item_flags)
            .execute(&mut *transaction).await?;
    }

    transaction.commit().await?;

    Ok(uuid)
}

pub async fn create_room(
    db: Pool<Postgres>,
    seed: &Uuid,
    creator: Uuid,
) -> anyhow::Result<Vec<u8>> {
    let mut transaction = db.begin().await?;

    let row = sqlx::query("
        INSERT INTO rooms.rooms(seed, creator, password, server_password, release_mode, collect_mode, remaining_mode, countdown_mode, hint_cost, location_check_points, disable_item_cheat)
        SELECT $1, $2, password, server_password, release_mode, collect_mode, remaining_mode, countdown_mode, hint_cost, location_check_points, disable_item_cheat
            FROM seeds.seeds
            WHERE seeds.id = $1
            RETURNING id
    ")
        .bind(&seed)
        .bind(&creator)
        .fetch_one(&mut *transaction)
        .await?;

    let id = row.try_get("id")?;

    sqlx::query("INSERT INTO rooms.admins(room, administrator) VALUES ($1, $2)")
        .bind(&id)
        .bind(&creator)
        .execute(&mut *transaction)
        .await?;

    sqlx::query(
        "
        INSERT INTO rooms.players(room, seed, player_number, ready, goal_reached)
        SELECT $1, $2, players.number, false, false
            FROM seeds.players
            WHERE players.seed = $2
    ",
    )
    .bind(&id)
    .bind(&seed)
    .execute(&mut *transaction)
    .await?;

    transaction.commit().await?;

    Ok(id)
}

#[derive(Clone)]
pub struct DbWrapper {
    db: Pool<Postgres>,
}

impl DbWrapper {
    pub fn new(db: Pool<Postgres>) -> Self {
        Self { db }
    }

    pub fn seed(&self, seed: &Uuid) -> SeedWrapper {
        SeedWrapper::new(self.db.clone(), seed.clone())
    }

    pub fn room(&self, room: &[u8]) -> RoomWrapper {
        RoomWrapper::new(self.db.clone(), room.to_vec().into_boxed_slice())
    }

    pub fn db(&self) -> Pool<Postgres> {
        self.db.clone()
    }

    pub async fn user_seeds(self, creator: &Uuid) -> anyhow::Result<Vec<GetSeedResponse>> {
        let result = sqlx::query("
                SELECT id, creation, seed_name, password, server_password, release_mode, collect_mode, remaining_mode, hint_cost, location_check_points, disable_item_cheat, generator_version_major, generator_version_minor, generator_version_build, COUNT(*) AS player_count
                FROM seeds.seeds NATURAL JOIN seeds.players
                WHERE seeds.creator = $1
                GROUP BY seeds.id")
            .bind(creator)
            .fetch_all(&self.db)
            .await?;

        result
            .iter()
            .map(|row| {
                Ok(GetSeedResponse {
                    seed: row.try_get::<Uuid, _>("id")?.to_string(),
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
            })
            .collect()
    }
}

fn build_json_from_pickle(value: serde_pickle::Value) -> anyhow::Result<serde_json::Value> {
    Ok(match value {
        serde_pickle::Value::None => serde_json::Value::Null,
        serde_pickle::Value::Bool(value) => serde_json::Value::Bool(value),
        serde_pickle::Value::I64(value) => {
            serde_json::Value::Number(serde_json::Number::from(value))
        }
        serde_pickle::Value::Int(value) => {
            serde_json::Value::Number(serde_json::Number::from_str(&value.to_string()).unwrap())
        }
        serde_pickle::Value::F64(value) => {
            serde_json::Value::Number(serde_json::Number::from_f64(value).unwrap())
        }
        serde_pickle::Value::Bytes(value) => {
            return Err(anyhow::anyhow!("Unable to serialize bytes as JSON"));
        }
        serde_pickle::Value::String(value) => serde_json::Value::String(value),
        serde_pickle::Value::List(value) | serde_pickle::Value::Tuple(value) => {
            serde_json::Value::Array(
                value
                    .into_iter()
                    .map(|x| Ok::<_, anyhow::Error>(build_json_from_pickle(x)?))
                    .collect::<anyhow::Result<Vec<serde_json::Value>>>()?,
            )
        }
        serde_pickle::Value::Set(value) => {
            return Err(anyhow::anyhow!("Unable to serialize sets as JSON"));
        }
        serde_pickle::Value::FrozenSet(value) => {
            return Err(anyhow::anyhow!("Unable to serialize frozen sets as JSON"));
        }
        serde_pickle::Value::Dict(value) => serde_json::Value::Object(
            value
                .into_iter()
                .map(|(k, v)| {
                    Ok((
                        match k {
                            HashableValue::None => {
                                return Err(anyhow::anyhow!(
                                    "Unable to serialize None as JSON Key"
                                ));
                            }
                            HashableValue::Bool(value) => value.to_string(),
                            HashableValue::I64(value) => value.to_string(),
                            HashableValue::Int(value) => value.to_string(),
                            HashableValue::F64(value) => value.to_string(),
                            HashableValue::Bytes(value) => {
                                return Err(anyhow::anyhow!(
                                    "Unable to serialize Bytes as JSON Key"
                                ));
                            }
                            HashableValue::String(value) => value.to_string(),
                            HashableValue::Tuple(value) => {
                                return Err(anyhow::anyhow!(
                                    "Unable to serialize Tuple as JSON Key"
                                ));
                            }
                            HashableValue::FrozenSet(value) => {
                                return Err(anyhow::anyhow!(
                                    "Unable to serialize FrozenSet as JSON Key"
                                ));
                            }
                        },
                        build_json_from_pickle(v)?,
                    ))
                })
                .collect::<anyhow::Result<serde_json::Map<String, serde_json::Value>>>()?,
        ),
    })
}

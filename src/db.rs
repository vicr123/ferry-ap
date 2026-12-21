use crate::multiworld_parsing::{Multiworld, ReleaseCollectMode, RemainingMode};
use crate::util::hash_password;
use async_trait::async_trait;
use axum::body::Bytes;
use chrono::{Local, Utc};
use runzip::{ReadAt, ZipExtractor};
use serde::Serialize;
use serde_json::{Value, from_value};
use sqlx::{Executor, Pool, Postgres, QueryBuilder, Row, Statement};
use std::arch::x86_64::__m128;
use std::collections::HashMap;
use tracing::info;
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

pub async fn create_seed(db: Pool<Postgres>, seed_file: &[u8]) -> anyhow::Result<Uuid> {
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
    sqlx::query("INSERT INTO seeds.seeds(id, seed_name, password, server_password, release_mode, collect_mode, remaining_mode, countdown_mode, hint_cost, location_check_points, disable_item_cheat, generator_version_major, generator_version_minor, generator_version_build) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)")
        .bind(uuid)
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
            let result = serde_pickle::from_value::<serde_json::Value>(slot_data.clone())?;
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

#[derive(Serialize)]
pub struct GetSeedResponse {
    seed: String,
    creation_time: chrono::DateTime<chrono::Utc>,
    seed_name: String,
    password: bool,
    server_password: bool,
    release_mode: ReleaseCollectMode,
    collect_mode: ReleaseCollectMode,
    remaining_mode: RemainingMode,
    hint_cost: i64,
    location_check_points: i64,
    disable_item_cheat: bool,
    generator_version: (i64, i64, i64),
    player_count: i64,
}

pub async fn get_seed(db: Pool<Postgres>, seed: &Uuid) -> anyhow::Result<GetSeedResponse> {
    let row = sqlx::query("SELECT id, creation, seed_name, password, server_password, release_mode, collect_mode, remaining_mode, hint_cost, location_check_points, disable_item_cheat, generator_version_major, generator_version_minor, generator_version_build, COUNT(*) AS player_count FROM seeds.seeds NATURAL JOIN seeds.players WHERE seeds.id = $1 GROUP BY seeds.id")
        .bind(&seed)
        .fetch_one(&db)
        .await?;

    Ok(GetSeedResponse {
        seed: seed.to_string(),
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

pub async fn get_seed_games(
    db: Pool<Postgres>,
    seed: &Uuid,
) -> anyhow::Result<HashMap<String, String>> {
    let rows = sqlx::query("SELECT game, datapackage_checksum FROM seeds.games WHERE seed = $1")
        .bind(&seed)
        .fetch_all(&db)
        .await?;

    rows.iter()
        .map(|row| Ok((row.try_get("game")?, row.try_get("datapackage_checksum")?)))
        .collect()
}

pub async fn create_room(db: Pool<Postgres>, seed: &Uuid) -> anyhow::Result<Vec<u8>> {
    let mut transaction = db.begin().await?;

    let row = sqlx::query("
        INSERT INTO rooms.rooms(seed, password, server_password, release_mode, collect_mode, remaining_mode, countdown_mode, hint_cost, location_check_points, disable_item_cheat)
        SELECT $1, password, server_password, release_mode, collect_mode, remaining_mode, countdown_mode, hint_cost, location_check_points, disable_item_cheat
            FROM seeds.seeds
            WHERE seeds.id = $1
            RETURNING id
    ")
        .bind(&seed)
        .fetch_one(&mut *transaction)
        .await?;

    let id = row.try_get("id")?;

    sqlx::query("
        INSERT INTO rooms.players(room, seed, player_number, ready, goal_reached)
        SELECT $1, $2, players.number, false, false
            FROM seeds.players
            WHERE players.seed = $2
    ")
        .bind(&id)
        .bind(&seed)
        .execute(&mut *transaction)
        .await?;

    transaction.commit().await?;

    Ok(id)
}

pub struct GetRoomResponse {
    pub seed: Uuid,
    pub seed_name: String,
    pub password: Option<String>,
    pub server_password: Option<String>,
    pub release_mode: ReleaseCollectMode,
    pub collect_mode: ReleaseCollectMode,
    pub remaining_mode: RemainingMode,
    pub hint_cost: i64,
    pub location_check_points: i64,
    pub disable_item_cheat: bool,
    pub generator_version: (i64, i64, i64),

    pub games: HashMap<String, String>,
}

pub async fn get_room(db: Pool<Postgres>, room: &[u8]) -> anyhow::Result<GetRoomResponse> {
    let row = sqlx::query("SELECT seeds.id AS seed, seed_name, rooms.password, rooms.server_password, rooms.release_mode, rooms.collect_mode, rooms.remaining_mode, rooms.hint_cost, rooms.location_check_points, rooms.disable_item_cheat, generator_version_major, generator_version_minor, generator_version_build FROM rooms.rooms JOIN seeds.seeds on seeds.id = rooms.seed WHERE rooms.id = $1")
        .bind(&room)
        .fetch_one(&db)
        .await?;

    let seed = row.try_get("seed")?;
    let games = get_seed_games(db.clone(), &seed).await?;

    Ok(GetRoomResponse {
        seed,
        seed_name: row.try_get("seed_name")?,
        password: row.try_get("password")?,
        server_password: row.try_get("server_password")?,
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

        games,
    })
}

pub struct RoomPlayers {
    pub number: i64,
    pub name: String,
    pub game: String,
    pub slot_data: Value,
}

pub async fn room_players(db: Pool<Postgres>, room: &[u8]) -> anyhow::Result<Vec<RoomPlayers>> {
    let players = sqlx::query("SELECT players.number, players.name, players.game, players.slot_data FROM rooms.rooms JOIN seeds.seeds ON rooms.seed = seeds.id NATURAL JOIN seeds.players WHERE rooms.rooms.id = $1")
        .bind(room)
        .fetch_all(&db)
        .await?;

    players
        .into_iter()
        .map(|row| {
            Ok(RoomPlayers {
                number: row.try_get("number")?,
                name: row.try_get("name")?,
                game: row.try_get("game")?,
                slot_data: serde_json::from_slice(row.try_get("slot_data")?)?,
            })
        })
        .collect()
}

pub async fn room_datapackage(
    db: Pool<Postgres>,
    room: &[u8],
) -> anyhow::Result<HashMap<String, Value>> {
    let datapackages = sqlx::query("SELECT room_id, game, datapackage_checksum, datapackage_data FROM rooms.datapackages WHERE datapackages.room_id = $1")
        .bind(room)
        .fetch_all(&db)
        .await?;

    datapackages
        .into_iter()
        .map(|row| {
            Ok((
                row.try_get("game")?,
                serde_json::from_slice(row.try_get("datapackage_data")?)?,
            ))
        })
        .collect()
}

pub struct ReadDatastorage {
    pub value: Value,
    pub last_editor: i64,
}

pub async fn room_read_datastorage(
    db: Pool<Postgres>,
    room: &[u8],
    key: &str,
) -> anyhow::Result<ReadDatastorage> {
    match sqlx::query(
        "SELECT value, last_editor FROM rooms.datastorage WHERE room = $1 AND key = $2",
    )
        .bind(room)
        .bind(key)
        .fetch_one(&db)
        .await
    {
        Ok(result) => Ok(ReadDatastorage {
            value: serde_json::from_slice(result.try_get("value")?)?,
            last_editor: result.try_get("last_editor")?,
        }),
        Err(sqlx::Error::RowNotFound) => Ok(ReadDatastorage {
            value: Value::Null,
            last_editor: 0,
        }),
        Err(e) => Err(e.into()),
    }
}

pub async fn room_write_datastorage(
    db: Pool<Postgres>,
    room: &[u8],
    key: &str,
    default_value: Value,
    updater: impl FnOnce(Value) -> anyhow::Result<Value>,
    editor: i64,
) -> anyhow::Result<()> {
    sqlx::query("INSERT INTO rooms.datastorage (room, key, value, last_editor) VALUES ($1, $2, $3, 0) ON CONFLICT DO NOTHING")
        .bind(room)
        .bind(key)
        .bind(serde_json::to_vec(&default_value)?)
        .execute(&db)
        .await?;

    let mut transaction = db.begin().await?;

    let original_value = match sqlx::query(
        "SELECT * FROM rooms.datastorage WHERE room = $1 AND key = $2 FOR UPDATE",
    )
        .bind(room)
        .bind(key)
        .fetch_one(&mut *transaction)
        .await
    {
        Ok(result) => serde_json::from_slice(result.try_get("value")?)?,
        Err(sqlx::Error::RowNotFound) => Value::Null,
        Err(e) => return Err(e.into()),
    };

    let new_value = updater(original_value)?;

    sqlx::query("INSERT INTO rooms.datastorage (room, key, value, last_editor) VALUES ($1, $2, $3, $4) ON CONFLICT (room, key) DO UPDATE SET value = $3, last_editor = $4")
        .bind(room)
        .bind(key)
        .bind(&serde_json::to_vec(&new_value)?)
        .bind(editor)
        .execute(&mut *transaction)
        .await?;

    transaction.commit().await?;

    Ok(())
}

pub struct LocationScouts {
    pub location: i64,
    pub receiver: i64,
    pub receiver_item: i64,
    pub item_flags: i64,
}

pub async fn room_location_scouts(
    db: Pool<Postgres>,
    room: &[u8],
    slot: i64,
    locations: Vec<i64>,
) -> anyhow::Result<Vec<LocationScouts>> {
    let scout = sqlx::query("SELECT sender_location, receiver_number, receiver_item, item_flags FROM rooms.rooms JOIN seeds.player_location_checks ON rooms.seed = player_location_checks.seed WHERE rooms.id = $1 AND player_location_checks.sender_number = $2 AND player_location_checks.sender_location = ANY($3)")
        .bind(room)
        .bind(slot)
        .bind(locations)
        .fetch_all(&db)
        .await?;

    scout
        .iter()
        .map(|row| {
            Ok(LocationScouts {
                location: row.try_get("sender_location")?,
                receiver: row.try_get("receiver_number")?,
                receiver_item: row.try_get("receiver_item")?,
                item_flags: row.try_get("item_flags")?,
            })
        })
        .collect()
}

pub struct CheckResult {
    pub index: i64,
    pub sender_number: i64,
    pub sender_location: i64,
    pub receiver_number: i64,
    pub receiver_item: i64,
    pub item_flags: i64,
}

pub async fn check_locations(
    db: Pool<Postgres>,
    room: &[u8],
    slot: i64,
    locations: Vec<i64>,
) -> anyhow::Result<Vec<CheckResult>> {
    let result = sqlx::query("
        INSERT INTO rooms.location_checks(room, seed, sender_number, sender_location, time)
            SELECT $1, (SELECT rooms.seed FROM rooms.rooms WHERE rooms.id = $1), $2, *, now() FROM UNNEST($3::BIGINT[])
            ON CONFLICT DO NOTHING
            RETURNING sender_number, sender_location
    ")
        .bind(room)
        .bind(slot)
        .bind(locations)
        .fetch_all(&db)
        .await?;

    let sender_numbers: Vec<i64> = result.iter().map(|row| row.get("sender_number")).collect();
    let sender_locations: Vec<i64> = result.iter().map(|row| row.get("sender_location")).collect();

    let result = sqlx::query("
            SELECT player_inventory.index, locations.sender_number, locations.sender_location, locations.receiver_number, locations.receiver_item, locations.item_flags
            FROM rooms.locations
                JOIN (SELECT * FROM UNNEST($1::BIGINT[], $2::BIGINT[])) AS modified_rows(sender_number, sender_location)
                    ON modified_rows.sender_number = locations.sender_number
                    AND modified_rows.sender_location = locations.sender_location
                JOIN rooms.player_inventory
                    ON locations.room_id = player_inventory.room
                        AND locations.receiver_number = player_inventory.player_number
                        AND locations.receiver_item = player_inventory.item
            WHERE rooms.locations.room_id = $3
            ORDER BY player_inventory.index
        ")
        .bind(sender_numbers)
        .bind(sender_locations)
        .bind(room)
        .fetch_all(&db)
        .await?;

    result
        .iter()
        .map(|row| {
            Ok(CheckResult {
                index: row.try_get("index")?,
                sender_number: row.try_get("sender_number")?,
                sender_location: row.try_get("sender_location")?,
                receiver_number: row.try_get("receiver_number")?,
                receiver_item: row.try_get("receiver_item")?,
                item_flags: row.try_get("item_flags")?,
            })
        })
        .collect()
}

pub struct LocationsResult {
    pub sender_location: i64,
    pub checked_at: Option<chrono::DateTime<Utc>>,
}

pub async fn locations(db: Pool<Postgres>, room: &[u8], slot: i64) -> anyhow::Result<Vec<LocationsResult>> {
    let result = sqlx::query("SELECT sender_location, receiver_number, receiver_item, time FROM rooms.locations WHERE room_id = $1 AND sender_number = $2")
        .bind(room)
        .bind(slot)
        .fetch_all(&db)
        .await?;

    result.iter().map(|row| {
        Ok(LocationsResult {
            sender_location: row.try_get("sender_location")?,
            checked_at: row.try_get("time")?,
        })
    }).collect()
}

pub async fn inventory(db: Pool<Postgres>, room: &[u8], slot: i64) -> anyhow::Result<Vec<CheckResult>> {
    let result = sqlx::query("SELECT player_inventory.index, player_inventory.sender_number, player_inventory.sender_location, player_inventory.player_number, player_inventory.item, player_inventory.item_flags FROM rooms.player_inventory WHERE player_inventory.room = $1 AND player_inventory.player_number = $2")
        .bind(room)
        .bind(slot)
        .fetch_all(&db)
        .await?;

    result.iter().map(|row| {
        Ok(CheckResult {
            index: row.try_get("index")?,
            sender_number: row.try_get("sender_number")?,
            sender_location: row.try_get("sender_location")?,
            receiver_number: row.try_get("player_number")?,
            receiver_item: row.try_get("item")?,
            item_flags: row.try_get("item_flags")?,
        })
    }).collect()
}
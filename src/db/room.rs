use crate::db::DbWrapper;
use crate::multiworld_parsing::{DataPackage, ReleaseCollectMode, RemainingMode};
use chrono::Utc;
use serde_json::Value;
use sqlx::{Pool, Postgres, Row};
use std::collections::HashMap;
use uuid::Uuid;
use crate::util::hash_password;

#[derive(Clone)]
pub struct RoomWrapper {
    db: Pool<Postgres>,
    id: Box<[u8]>,
}

impl RoomWrapper {
    pub fn new(db: Pool<Postgres>, id: Box<[u8]>) -> Self {
        Self { db, id }
    }

    pub async fn get_room(self) -> anyhow::Result<GetRoomResponse> {
        let row = sqlx::query("SELECT seeds.id AS seed, seed_name, rooms.creator, rooms.password, rooms.server_password, rooms.release_mode, rooms.collect_mode, rooms.remaining_mode, rooms.hint_cost, rooms.location_check_points, rooms.disable_item_cheat, generator_version_major, generator_version_minor, generator_version_build FROM rooms.rooms JOIN seeds.seeds on seeds.id = rooms.seed WHERE rooms.id = $1")
            .bind(&self.id)
            .fetch_one(&self.db)
            .await?;

        let seed = row.try_get("seed")?;

        let admins = sqlx::query("SELECT administrator FROM rooms.admins WHERE room = $1")
            .bind(&self.id)
            .fetch_all(&self.db)
            .await?;

        let games = DbWrapper::new(self.db.clone())
            .seed(&seed)
            .get_seed_games()
            .await?;

        Ok(GetRoomResponse {
            seed,
            seed_name: row.try_get("seed_name")?,
            creator: row.try_get("creator")?,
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

            admins: admins
                .into_iter()
                .map(|row| row.try_get("administrator"))
                .collect::<Result<Vec<_>, _>>()?,
            games,
        })
    }

    pub async fn room_players(self) -> anyhow::Result<Vec<RoomPlayers>> {
        let players = sqlx::query("
            SELECT seeds.players.number, seeds.players.name, seeds.players.game, seeds.players.slot_data, rooms.players.ready, rooms.players.goal_reached
                FROM rooms.rooms
                    JOIN seeds.seeds ON rooms.seed = seeds.id
                    JOIN seeds.players ON seeds.players.seed = seeds.id
                    JOIN rooms.players ON
                        seeds.players.number = rooms.players.player_number AND
                        rooms.rooms.id = rooms.players.room
                WHERE rooms.rooms.id = $1")
            .bind(self.id)
            .fetch_all(&self.db)
            .await?;

        players
            .into_iter()
            .map(|row| {
                Ok(RoomPlayers {
                    number: row.try_get("number")?,
                    name: row.try_get("name")?,
                    game: row.try_get("game")?,
                    slot_data: serde_json::from_slice(row.try_get("slot_data")?)?,
                    ready: row.try_get("ready")?,
                    goal_reached: row.try_get("goal_reached")?,
                })
            })
            .collect()
    }

    pub async fn room_datapackage(self) -> anyhow::Result<HashMap<String, DataPackage>> {
        let datapackages = sqlx::query("SELECT room_id, game, datapackage_checksum, datapackage_data FROM rooms.datapackages WHERE datapackages.room_id = $1")
            .bind(self.id)
            .fetch_all(&self.db)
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

    pub async fn room_read_datastorage(self, key: &str) -> anyhow::Result<ReadDatastorage> {
        match sqlx::query(
            "SELECT value, last_editor FROM rooms.datastorage WHERE room = $1 AND key = $2",
        )
        .bind(self.id)
        .bind(key)
        .fetch_one(&self.db)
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
        self,
        key: &str,
        default_value: Value,
        updater: impl FnOnce(Value) -> anyhow::Result<Value>,
        editor: i64,
    ) -> anyhow::Result<()> {
        sqlx::query("INSERT INTO rooms.datastorage (room, key, value, last_editor) VALUES ($1, $2, $3, 0) ON CONFLICT DO NOTHING")
            .bind(&self.id)
            .bind(key)
            .bind(serde_json::to_vec(&default_value)?)
            .execute(&self.db)
            .await?;

        let mut transaction = self.db.begin().await?;

        let original_value = match sqlx::query(
            "SELECT * FROM rooms.datastorage WHERE room = $1 AND key = $2 FOR UPDATE",
        )
        .bind(&self.id)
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
            .bind(&self.id)
            .bind(key)
            .bind(&serde_json::to_vec(&new_value)?)
            .bind(editor)
            .execute(&mut *transaction)
            .await?;

        transaction.commit().await?;

        Ok(())
    }

    pub async fn room_location_scouts(
        self,
        slot: i64,
        locations: Vec<i64>,
    ) -> anyhow::Result<Vec<LocationScouts>> {
        let scout = sqlx::query("SELECT sender_location, receiver_number, receiver_item, item_flags FROM rooms.rooms JOIN seeds.player_location_checks ON rooms.seed = player_location_checks.seed WHERE rooms.id = $1 AND player_location_checks.sender_number = $2 AND player_location_checks.sender_location = ANY($3)")
            .bind(self.id)
            .bind(slot)
            .bind(locations)
            .fetch_all(&self.db)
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

    pub async fn check_locations(
        self,
        slot: i64,
        locations: &[i64],
    ) -> anyhow::Result<Vec<CheckResult>> {
        let result = sqlx::query("
        INSERT INTO rooms.location_checks(room, seed, sender_number, sender_location, time)
            SELECT $1, (SELECT rooms.seed FROM rooms.rooms WHERE rooms.id = $1), $2, *, now() FROM UNNEST($3::BIGINT[])
            ON CONFLICT DO NOTHING
            RETURNING sender_number, sender_location
    ")
            .bind(&self.id)
            .bind(slot)
            .bind(locations)
            .fetch_all(&self.db)
            .await?;

        let sender_numbers: Vec<i64> = result.iter().map(|row| row.get("sender_number")).collect();
        let sender_locations: Vec<i64> = result
            .iter()
            .map(|row| row.get("sender_location"))
            .collect();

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
            .bind(&self.id)
            .fetch_all(&self.db)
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

    pub async fn all_locations(self) -> anyhow::Result<Vec<LocationsResult>> {
        let result = sqlx::query("SELECT sender_number, sender_location, receiver_number, receiver_item, time FROM rooms.locations WHERE room_id = $1")
            .bind(&self.id)
            .fetch_all(&self.db)
            .await?;

        result
            .iter()
            .map(|row| {
                Ok(LocationsResult {
                    sender_number: row.try_get("sender_number")?,
                    sender_location: row.try_get("sender_location")?,
                    checked_at: row.try_get("time")?,
                })
            })
            .collect()
    }

    pub async fn locations(self, slot: i64) -> anyhow::Result<Vec<LocationsResult>> {
        let result = sqlx::query("SELECT sender_number, sender_location, receiver_number, receiver_item, time FROM rooms.locations WHERE room_id = $1 AND sender_number = $2")
            .bind(&self.id)
            .bind(slot)
            .fetch_all(&self.db)
            .await?;

        result
            .iter()
            .map(|row| {
                Ok(LocationsResult {
                    sender_number: row.try_get("sender_number")?,
                    sender_location: row.try_get("sender_location")?,
                    checked_at: row.try_get("time")?,
                })
            })
            .collect()
    }

    pub async fn locations_sent_to(self, slot: i64) -> anyhow::Result<Vec<LocationsResult>> {
        let result = sqlx::query("SELECT sender_number, sender_location, receiver_number, receiver_item, time FROM rooms.locations WHERE room_id = $1 AND receiver_number = $2")
            .bind(&self.id)
            .bind(slot)
            .fetch_all(&self.db)
            .await?;

        result
            .iter()
            .map(|row| {
                Ok(LocationsResult {
                    sender_number: row.try_get("sender_number")?,
                    sender_location: row.try_get("sender_location")?,
                    checked_at: row.try_get("time")?,
                })
            })
            .collect()
    }

    pub async fn inventory(self, slot: i64) -> anyhow::Result<Vec<CheckResult>> {
        let result = sqlx::query("SELECT player_inventory.index, player_inventory.sender_number, player_inventory.sender_location, player_inventory.player_number, player_inventory.item, player_inventory.item_flags FROM rooms.player_inventory WHERE player_inventory.room = $1 AND player_inventory.player_number = $2")
            .bind(&self.id)
            .bind(slot)
            .fetch_all(&self.db)
            .await?;

        result
            .iter()
            .map(|row| {
                Ok(CheckResult {
                    index: row.try_get("index")?,
                    sender_number: row.try_get("sender_number")?,
                    sender_location: row.try_get("sender_location")?,
                    receiver_number: row.try_get("player_number")?,
                    receiver_item: row.try_get("item")?,
                    item_flags: row.try_get("item_flags")?,
                })
            })
            .collect()
    }

    pub async fn update_room_password(self, password: Option<&str>) -> anyhow::Result<()> {
        sqlx::query("UPDATE rooms.rooms SET password = $1 WHERE id = $2")
            .bind(hash_password(password)?)
            .bind(&self.id)
            .execute(&self.db)
            .await?;

        Ok(())
    }

    pub async fn update_room_admin_password(self, password: Option<&str>) -> anyhow::Result<()> {
        sqlx::query("UPDATE rooms.rooms SET server_password = $1 WHERE id = $2")
            .bind(hash_password(password)?)
            .bind(&self.id)
            .execute(&self.db)
            .await?;

        Ok(())
    }

    pub async fn set_ready(self, player: i64, ready: bool) -> anyhow::Result<()> {
        sqlx::query("UPDATE rooms.players SET ready = $1 WHERE room = $2 AND player_number = $3")
            .bind(ready)
            .bind(&self.id)
            .bind(player)
            .execute(&self.db)
            .await?;

        Ok(())
    }

    pub async fn set_goaled(self, player: i64) -> anyhow::Result<()> {
        sqlx::query("UPDATE rooms.players SET goal_reached = True WHERE room = $1 AND player_number = $2")
            .bind(&self.id)
            .bind(player)
            .execute(&self.db)
            .await?;

        Ok(())
    }
}

pub struct GetRoomResponse {
    pub seed: Uuid,
    pub seed_name: String,
    pub creator: Uuid,
    pub password: Option<String>,
    pub server_password: Option<String>,
    pub release_mode: ReleaseCollectMode,
    pub collect_mode: ReleaseCollectMode,
    pub remaining_mode: RemainingMode,
    pub hint_cost: i64,
    pub location_check_points: i64,
    pub disable_item_cheat: bool,
    pub generator_version: (i64, i64, i64),

    pub admins: Vec<Uuid>,
    pub games: HashMap<String, String>,
}

pub struct RoomPlayers {
    pub number: i64,
    pub name: String,
    pub game: String,
    pub slot_data: Value,
    pub ready: bool,
    pub goal_reached: bool,
}

pub struct ReadDatastorage {
    pub value: Value,
    pub last_editor: i64,
}

pub struct LocationScouts {
    pub location: i64,
    pub receiver: i64,
    pub receiver_item: i64,
    pub item_flags: i64,
}

pub struct CheckResult {
    pub index: i64,
    pub sender_number: i64,
    pub sender_location: i64,
    pub receiver_number: i64,
    pub receiver_item: i64,
    pub item_flags: i64,
}

pub struct LocationsResult {
    pub sender_number: i64,
    pub sender_location: i64,
    pub checked_at: Option<chrono::DateTime<Utc>>,
}

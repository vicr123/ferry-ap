use crate::http::route::RouterState;
use crate::room_broker::{BrokerMessage, RoomBroker};
use crate::room_controller::RoomController;
use async_broadcast::RecvError;
use axum::Router;
use axum::extract::ws::{Message, WebSocket};
use axum::extract::{State, WebSocketUpgrade};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use bigdecimal::num_traits::real::Real;
use bigdecimal::{BigDecimal, RoundingMode, ToPrimitive};
use ferry_ap::ap_network::client_server::{
    ClientServerPacket, DataStorageOperation, DataStorageOperationOpcode,
};
use ferry_ap::ap_network::print_json::{JsonMessagePart, PrintJsonPacket};
use ferry_ap::ap_network::server_client::{
    ConnectedPacket, ConnectionRefusalReason, ConnectionRefusedPacket, DataPackagePacket,
    DataPackagePacketData, LocationInfoPacket, NetworkItem, NetworkPlayer, NetworkSlot,
    ReceivedItemsPacket, RetrievedPacket, RoomInfoPacket, RoomUpdatePacket, ServerClientPacket,
    SetReplyPacket,
};
use ferry_ap::ap_network::{BounceOperator, ClientStatus, NetworkVersion, Permissions};
use ferry_ap::db;
use ferry_ap::db::DbWrapper;
use ferry_ap::db::room::RoomWrapper;
use ferry_ap::multiworld_parsing::SlotType;
use ferry_ap::util::check_password;
use ferry_ap::word_list::from_words;
use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use itertools::Itertools;
use serde_json::{Number, Value};
use sqlx::{Pool, Postgres};
use std::collections::{HashMap, HashSet};
use std::ops::{BitAnd, BitOr, BitXor, Deref, DerefMut, Rem, Shl, Shr};
use std::str::FromStr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::sync::broadcast::Sender;
use tokio_util::bytes::Bytes;
use tokio_util::sync::CancellationToken;
use tracing::{error, info, warn};

#[derive(Clone)]
pub struct WsRouteState {
    pub(crate) room: String,
    pub(crate) router: RouterState,
}

pub fn create_room_router() -> Router<WsRouteState> {
    Router::new().route("/", get(ws_handler))
}

struct ArchipelagoIncomingWs {
    rx: SplitStream<WebSocket>,
    pending_messages: Vec<ClientServerPacket>,
}

impl ArchipelagoIncomingWs {
    pub fn new(rx: SplitStream<WebSocket>) -> Self {
        Self {
            rx,
            pending_messages: Vec::new(),
        }
    }

    pub async fn next(&mut self) -> Option<ClientServerPacket> {
        if !self.pending_messages.is_empty() {
            return Some(self.pending_messages.remove(0));
        }

        loop {
            let Some(message) = self.rx.next().await else {
                return None;
            };

            let Ok(message) = message else {
                return None;
            };

            let message = match message {
                Message::Text(text) => Bytes::from(text),
                Message::Binary(binary) => binary,
                Message::Ping(_) | Message::Pong(_) => {
                    continue;
                }
                Message::Close(_) => {
                    return None;
                }
            };

            self.pending_messages = match serde_json::from_slice(&message) {
                Ok(packet) => packet,
                Err(e) => {
                    error!("Failed to deserialize incoming message: {}", e);
                    error!("Incoming message was: {:?}", message);
                    return None;
                }
            };

            return Some(self.pending_messages.remove(0));
        }
    }
}

#[derive(Clone)]
struct ArchipelagoOutgoingWs {
    tx: tokio::sync::mpsc::Sender<ServerClientPacket>,
}

impl ArchipelagoOutgoingWs {
    pub fn new(mut inner: SplitSink<WebSocket, Message>) -> Self {
        let (tx, mut rx) = tokio::sync::mpsc::channel(4);

        tokio::spawn(async move {
            let mut packets = Vec::new();
            loop {
                let x = rx.recv_many(&mut packets, 8).await;
                if x == 0 {
                    break;
                }

                let Ok(message) = serde_json::to_string(&packets) else {
                    continue;
                };

                packets.clear();

                inner.send(Message::text(message)).await.ok();
            }
        });

        Self { tx }
    }

    pub async fn send(&self, message: impl Into<ServerClientPacket>) -> Option<()> {
        self.tx.send(message.into()).await.ok()
    }
}

enum WsState {
    Connected,
    Authenticated {
        team_number: i64,
        slot_number: i64,
        game: String,
        items_handling: u8,
        tags: Vec<String>,
        subscribed_datastorage_keys: HashSet<String>,
    },
}

pub async fn ws_handler(
    state: State<WsRouteState>,
    ws: WebSocketUpgrade,
) -> Result<impl IntoResponse, StatusCode> {
    let room_id = from_words(&state.room).map_err(|_| StatusCode::NOT_FOUND)?;

    let db_room = state.router.db.room(&room_id);
    let room_players = db_room.clone().room_players().await.map_err(|e| {
        error!("Tried to get room players for room {}: {e:?}", state.room);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    if room_players.is_empty() {
        return Err(StatusCode::NOT_FOUND);
    }

    let room = db_room.clone().get_room().await.map_err(|e| {
        error!("Tried to get room for room {}: {e:?}", state.room);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let cancellation_token = CancellationToken::new();

    let mut rx = state.router.room_broker.rx_room(&room_id).await;
    let room_controller = state
        .router
        .room_broker
        .create_room_controller(state.router.db.clone(), &room_id)
        .await;
    Ok(ws.on_upgrade(async move |socket| {
        let (ws_tx, ws_rx) = socket.split();
        let ws_tx = ArchipelagoOutgoingWs::new(ws_tx);
        let mut ws_rx = ArchipelagoIncomingWs::new(ws_rx);

        if ws_tx
            .send(RoomInfoPacket {
                version: NetworkVersion::new(0, 6, 8),
                generator_version: NetworkVersion::new(
                    room.generator_version.0,
                    room.generator_version.1,
                    room.generator_version.2,
                ),
                tags: vec!["ferry".into()],
                password: room.password.is_some(),
                permissions: Permissions {
                    collect: room.collect_mode,
                    release: room.release_mode,
                    remaining: room.remaining_mode,
                },
                hint_cost: room.hint_cost,
                location_check_points: room.location_check_points,
                games: room_players
                    .iter()
                    .map(|player| player.game.clone())
                    .unique()
                    .collect(),
                seed_name: room.seed_name,
                datapackage_checksums: room.games,
                time: chrono::Utc::now().timestamp() as f64,
            })
            .await
            .is_none()
        {
            return;
        }

        let room_state = Arc::new(RwLock::new(WsState::Connected));

        tokio::spawn({
            let cancellation_token = cancellation_token.clone();
            let db = state.router.db.clone();
            let ws_tx = ws_tx.clone();
            let state = room_state.clone();
            async move {
                while let Some(Ok(message)) =
                    cancellation_token.run_until_cancelled(rx.recv()).await
                {
                    let state = state.read().await;
                    match message {
                        BrokerMessage::DataStorageChanged {
                            key,
                            value,
                            old_value,
                            slot,
                        } => {
                            if let WsState::Authenticated {
                                subscribed_datastorage_keys,
                                ..
                            } = &*state
                            {
                                if subscribed_datastorage_keys.contains(&key) {
                                    ws_tx
                                        .send(SetReplyPacket {
                                            key,
                                            slot,
                                            value,
                                            original_value: old_value,
                                            extra: Value::Null,
                                        })
                                        .await;
                                }
                            }
                        }
                        BrokerMessage::ItemReceived {
                            index,
                            receiving_player,
                            receiving_item,
                            sending_location,
                            sending_player,
                            flags,
                        } => {
                            if let WsState::Authenticated { slot_number, .. } = *state {
                                if receiving_player == slot_number {
                                    // TODO: Respect items_handling
                                    ws_tx
                                        .send(ReceivedItemsPacket {
                                            index,
                                            items: vec![NetworkItem {
                                                flags,
                                                location: sending_location,
                                                player: sending_player,
                                                item: receiving_item,
                                            }],
                                        })
                                        .await;
                                }
                            }
                        }
                        BrokerMessage::LocationChecked {
                            sending_player,
                            sending_location,
                        } => {
                            if let WsState::Authenticated { slot_number, .. } = *state {
                                if sending_player == slot_number {
                                    ws_tx
                                        .send(RoomUpdatePacket {
                                            players: None,
                                            checked_locations: Some(vec![sending_location]),
                                        })
                                        .await;
                                }
                            }
                        }
                        BrokerMessage::Bounce { bounce_packet } => {
                            if let WsState::Authenticated {
                                team_number,
                                slot_number,
                                game,
                                tags,
                                ..
                            } = &*state
                            {
                                let team_matching = bounce_packet
                                    .teams
                                    .as_ref()
                                    .is_none_or(|teams| teams.contains(&team_number));
                                let slot_matching = bounce_packet
                                    .slots
                                    .as_ref()
                                    .is_none_or(|slots| slots.contains(&slot_number));
                                let game_matching = bounce_packet
                                    .games
                                    .as_ref()
                                    .is_none_or(|games| games.contains(&game));
                                let tag_matching = bounce_packet
                                    .tags
                                    .as_ref()
                                    .is_none_or(|tags| tags.iter().any(|tag| tags.contains(tag)));

                                let bounce = match bounce_packet.operator {
                                    Some(BounceOperator::Or) => {
                                        team_matching
                                            || slot_matching
                                            || game_matching
                                            || tag_matching
                                    }
                                    Some(BounceOperator::And) => {
                                        team_matching
                                            && slot_matching
                                            && game_matching
                                            && tag_matching
                                    }
                                    Some(BounceOperator::Legacy) | None => {
                                        team_matching
                                            && (game_matching || slot_matching || tag_matching)
                                    }
                                };

                                if bounce {
                                    ws_tx.send(bounce_packet).await;
                                }
                            }
                        }
                        BrokerMessage::Chat { message_packet } => {
                            ws_tx.send(message_packet).await;
                        }
                        BrokerMessage::Disconnect => {
                            cancellation_token.cancel();
                            return;
                        }
                    }
                }
            }
        });

        tokio::spawn({
            let cancellation_token = cancellation_token.clone();
            let ws_tx = ws_tx.clone();
            let state = room_state.clone();
            async move {
                while let Some(Some(message)) =
                    cancellation_token.run_until_cancelled(ws_rx.next()).await
                {
                    if let Err(e) = process_packet(
                        message,
                        &room_id,
                        room_controller.clone(),
                        &state,
                        ws_tx.clone(),
                    )
                    .await
                    {
                        error!("Error processing packet from ws handler: {e}");
                        continue;
                    }
                }

                cancellation_token.cancel();

                let state = state.read().await;
                if let WsState::Authenticated {
                    slot_number,
                    game,
                    tags,
                    ..
                } = &*state
                {
                    let _ = room_controller
                        .tx(BrokerMessage::Chat {
                            message_packet: PrintJsonPacket::part(*slot_number, tags, game),
                        })
                        .await;
                }
            }
        });
    }))
}

async fn process_packet(
    packet: ClientServerPacket,
    room_id: &[u8],
    controller: RoomController,
    state: &Arc<RwLock<WsState>>,
    tx: ArchipelagoOutgoingWs,
) -> anyhow::Result<()> {
    let db_room = controller.db().room(&room_id);
    let mut state = state.write().await;
    match packet {
        ClientServerPacket::Connect(connect_packet) => {
            if let WsState::Connected = *state {
                let room = db_room.clone().get_room().await?;
                if !check_password(connect_packet.password.as_deref(), room.password.as_deref())? {
                    tx.send(ConnectionRefusedPacket {
                        errors: vec![ConnectionRefusalReason::InvalidPassword],
                    })
                    .await;

                    return Ok(());
                }

                let room_players = db_room.clone().room_players().await?;

                let Some(player) = room_players
                    .iter()
                    .find(|player| player.name == connect_packet.name)
                else {
                    tx.send(ConnectionRefusedPacket {
                        errors: vec![ConnectionRefusalReason::InvalidSlot],
                    })
                    .await;

                    return Ok(());
                };

                let game_required = connect_packet
                    .tags
                    .iter()
                    .all(|tag| !matches!(tag.as_str(), "HintGame" | "Tracker" | "TextOnly"));
                if game_required && connect_packet.game != player.game {
                    tx.send(ConnectionRefusedPacket {
                        errors: vec![ConnectionRefusalReason::InvalidGame],
                    })
                    .await;

                    return Ok(());
                }

                let locations = db_room.clone().locations(player.number).await?;

                *state = WsState::Authenticated {
                    team_number: 0,
                    slot_number: player.number,
                    game: player.game.clone(),
                    items_handling: connect_packet.items_handling,
                    tags: connect_packet.tags.clone(),
                    subscribed_datastorage_keys: HashSet::new(),
                };

                tx.send(ConnectedPacket {
                    team: 0,
                    slot: player.number,
                    players: room_players
                        .iter()
                        .map(|player| NetworkPlayer {
                            team: 0,
                            slot: player.number,
                            alias: player.name.clone(),
                            name: player.name.clone(),
                        })
                        .collect(),
                    missing_locations: locations
                        .iter()
                        .filter_map(|location| {
                            if location.checked_at.is_none() {
                                Some(location.sender_location.clone())
                            } else {
                                None
                            }
                        })
                        .collect(),
                    checked_locations: locations
                        .iter()
                        .filter_map(|location| {
                            if location.checked_at.is_some() {
                                Some(location.sender_location.clone())
                            } else {
                                None
                            }
                        })
                        .collect(),
                    slot_data: if connect_packet.slot_data.unwrap_or(true) {
                        player.slot_data.clone()
                    } else {
                        Value::Null
                    },
                    slot_info: room_players
                        .iter()
                        .map(|player| {
                            (
                                player.number,
                                NetworkSlot {
                                    name: player.name.clone(),
                                    game: player.game.clone(),
                                    r#type: SlotType::Player, // TODO
                                },
                            )
                        })
                        .collect(),
                    hint_points: 0,
                })
                .await;

                let _ = controller
                    .tx(BrokerMessage::Chat {
                        message_packet: PrintJsonPacket::join(
                            player.number,
                            &connect_packet.tags,
                            &player.game,
                        ),
                    })
                    .await;

                for tutorial_packet in PrintJsonPacket::tutorial(player.number) {
                    tx.send(tutorial_packet).await;
                }

                sync_all_items(db_room.clone(), player.number, tx.clone()).await?;
            }
        }
        ClientServerPacket::ConnectUpdate(connect_update_packet) => {
            if let WsState::Authenticated {
                tags,
                items_handling,
                slot_number,
                game,
                ..
            } = &mut *state
            {
                if let Some(update_tags) = connect_update_packet.tags.clone() {
                    let _ = controller
                        .tx(BrokerMessage::Chat {
                            message_packet: PrintJsonPacket::tags_changed(
                                *slot_number,
                                tags,
                                &update_tags,
                                game,
                            ),
                        })
                        .await;

                    *tags = update_tags;
                }
                if let Some(update_item_handling) = connect_update_packet.items_handling {
                    *items_handling = update_item_handling;
                }
            }
        }
        ClientServerPacket::Sync => {
            if let WsState::Authenticated { slot_number, .. } = *state {
                sync_all_items(db_room.clone(), slot_number, tx.clone()).await?;
            }
        }
        ClientServerPacket::Get(get_packet) => {
            let mut map = HashMap::new();

            for key in &get_packet.keys {
                info!("Get key: {key}");
                let (value, _) =
                    get_datastorage_value(db_room.clone(), controller.clone(), key).await?;
                map.insert(key.clone(), value);
            }

            tx.send(RetrievedPacket {
                keys: map,
                extra: get_packet.extra,
            })
            .await;
        }
        ClientServerPacket::SetNotify(set_notify_packet) => {
            if let WsState::Authenticated {
                subscribed_datastorage_keys,
                ..
            } = &mut *state
            {
                subscribed_datastorage_keys.extend(set_notify_packet.keys.iter().cloned());

                for key in set_notify_packet.keys {
                    let (value, slot) =
                        get_datastorage_value(db_room.clone(), controller.clone(), &key).await?;
                    tx.send(SetReplyPacket {
                        key,
                        slot,
                        value: value.clone(),
                        original_value: value,
                        extra: Value::Null,
                    })
                    .await;
                }
            }
        }
        ClientServerPacket::GetDataPackage(get_data_package_packet) => {
            if get_data_package_packet.games.is_empty() {
                return Ok(());
            }

            let mut datapackages = db_room.room_datapackage().await?;
            datapackages.retain(|game, _| get_data_package_packet.games.contains(game));
            tx.send(DataPackagePacket {
                data: DataPackagePacketData {
                    games: datapackages,
                },
            })
            .await;
            return Ok(());
        }
        ClientServerPacket::Set(set_packet) => {
            if let WsState::Authenticated { slot_number, .. } = *state {
                let mut old_value = Value::Null;
                let mut new_value = Value::Null;
                db_room
                    .room_write_datastorage(
                        &set_packet.key,
                        set_packet.default.clone(),
                        |mut value| {
                            old_value = value.clone();
                            for operation in set_packet.operations {
                                value = mutate_datastorage_value(
                                    value,
                                    operation,
                                    set_packet.default.clone(),
                                )?;
                            }
                            new_value = value.clone();
                            Ok(value)
                        },
                        slot_number,
                    )
                    .await?;

                if set_packet.want_reply {
                    tx.send(SetReplyPacket {
                        key: set_packet.key.clone(),
                        slot: slot_number,
                        value: new_value.clone(),
                        original_value: old_value.clone(),
                        extra: set_packet.extra,
                    })
                    .await;
                }

                controller
                    .tx(BrokerMessage::DataStorageChanged {
                        key: set_packet.key,
                        value: new_value,
                        old_value,
                        slot: slot_number,
                    })
                    .await?;
            }
        }
        ClientServerPacket::LocationScouts(location_scouts_packet) => {
            if let WsState::Authenticated { slot_number, .. } = *state {
                let scouts = db_room
                    .room_location_scouts(slot_number, location_scouts_packet.locations)
                    .await?;

                tx.send(LocationInfoPacket {
                    locations: scouts
                        .iter()
                        .map(|scout| NetworkItem {
                            player: scout.receiver,
                            item: scout.receiver_item,
                            flags: scout.item_flags,
                            location: scout.location,
                        })
                        .collect(),
                })
                .await;
            }
        }
        ClientServerPacket::LocationChecks(location_checks_packet) => {
            if let WsState::Authenticated { slot_number, .. } = *state {
                controller
                    .check_locations(slot_number, &location_checks_packet.locations)
                    .await?;
            }
        }
        ClientServerPacket::Bounce(bounce_packet) => {
            if let WsState::Authenticated { .. } = *state {
                controller.bounce(bounce_packet).await;
            }
        }
        ClientServerPacket::CreateHints(create_hints_packet) => {
            warn!(
                "Received CreateHintsPacket but it is not implemented yet: {:?}",
                create_hints_packet
            )
        }
        ClientServerPacket::UpdateHint(update_hint_packet) => {
            warn!(
                "Received UpdateHintPacket but it is not implemented yet: {:?}",
                update_hint_packet
            )
        }
        ClientServerPacket::StatusUpdate(status_update_packet) => {
            if let WsState::Authenticated { slot_number, .. } = *state {
                match status_update_packet.status {
                    ClientStatus::Unknown | ClientStatus::Connected => {
                        // Unready the client
                        controller.set_player_ready(slot_number, false).await?;
                    }
                    ClientStatus::Ready => {
                        // Ready the client
                        controller.set_player_ready(slot_number, true).await?;
                    }
                    ClientStatus::Playing => {
                        // Noop?
                    }
                    ClientStatus::Goal => {
                        // Goal the client
                        controller.goal_slot(slot_number).await?;
                    }
                }
            }
        }
        ClientServerPacket::Say(say_packet) => {
            if let WsState::Authenticated { slot_number, .. } = *state {
                controller
                    .process_chat_message(&say_packet.text, slot_number)
                    .await;
            }
        }
    }

    Ok(())
}

async fn get_datastorage_value(
    db: RoomWrapper,
    controller: RoomController,
    key: &str,
) -> anyhow::Result<(Value, i64)> {
    let value;
    if key.starts_with("_read_") {
        let inner_key = &key[6..];
        let parts = inner_key.split("_").collect::<Vec<_>>();
        if inner_key.starts_with("hints_") {
            return Ok((Value::Array(Vec::new()), 0));
        } else if inner_key.starts_with("slot_data_") {
            value = if let Ok(slot) = parts[2].parse::<i64>() {
                let room_players = db.clone().room_players().await?;
                if let Some(player) = room_players
                    .into_iter()
                    .find(|player| player.number == slot)
                {
                    player.slot_data
                } else {
                    serde_json::to_value(&HashMap::<String, ()>::new()).unwrap()
                }
            } else {
                serde_json::to_value(&HashMap::<String, ()>::new()).unwrap()
            }
        } else if inner_key.starts_with("item_name_groups_") {
            value = if let Some(game) = parts.get(3..) {
                let game = game.join("_");
                let datapackages = db.clone().room_datapackage().await?;
                if let Some(datapackage) = datapackages.get(&game) {
                    if let Some(datapackage) = datapackage.as_object() {
                        if let Some(item_name_groups) = datapackage.get("item_name_groups") {
                            item_name_groups.clone()
                        } else {
                            serde_json::to_value(&HashMap::<String, ()>::new()).unwrap()
                        }
                    } else {
                        serde_json::to_value(&HashMap::<String, ()>::new()).unwrap()
                    }
                } else {
                    serde_json::to_value(&HashMap::<String, ()>::new()).unwrap()
                }
            } else {
                serde_json::to_value(&HashMap::<String, ()>::new()).unwrap()
            }
        } else if inner_key.starts_with("location_name_groups_") {
            value = if let Some(game) = parts.get(3..) {
                let game = game.join("_");
                let datapackages = db.clone().room_datapackage().await?;
                if let Some(datapackage) = datapackages.get(&game) {
                    if let Some(datapackage) = datapackage.as_object() {
                        if let Some(item_name_groups) = datapackage.get("location_name_groups") {
                            item_name_groups.clone()
                        } else {
                            serde_json::to_value(&HashMap::<String, ()>::new()).unwrap()
                        }
                    } else {
                        serde_json::to_value(&HashMap::<String, ()>::new()).unwrap()
                    }
                } else {
                    serde_json::to_value(&HashMap::<String, ()>::new()).unwrap()
                }
            } else {
                serde_json::to_value(&HashMap::<String, ()>::new()).unwrap()
            }
        } else if inner_key.starts_with("client_status_") {
            value = if let Some(team) = parts.get(2)
                && let Ok(_team) = team.parse::<i64>()
                && let Some(player) = parts.get(3)
                && let Ok(player) = player.parse::<i64>()
            {
                serde_json::to_value(controller.calculate_client_status(player).await?)?
            } else {
                serde_json::to_value(&0).unwrap()
            }
        } else if inner_key.starts_with("race_mode_") {
            value = serde_json::to_value(&0).unwrap();
        } else {
            value = serde_json::to_value(&None::<()>).unwrap();
        }

        Ok((value, 0))
    } else {
        let datastorage_contents = db.room_read_datastorage(&key).await?;
        Ok((datastorage_contents.value, datastorage_contents.last_editor))
    }
}

fn mutate_datastorage_value(
    mut old_value: Value,
    operation: DataStorageOperation,
    default: Value,
) -> anyhow::Result<Value> {
    Ok(match operation.operation {
        DataStorageOperationOpcode::Replace => operation.value,
        DataStorageOperationOpcode::Default => default,
        DataStorageOperationOpcode::Add => {
            if let Some(old_value_vec) = old_value.as_array_mut()
                && let Some(new_value) = operation.value.as_array()
            {
                old_value_vec.extend(new_value.iter().cloned());
                old_value
            } else if let Some(old_value) = old_value.as_number()
                && let Some(new_value) = operation.value.as_number()
            {
                let old_dec = BigDecimal::from_str(old_value.as_str())?;
                let new_dec = BigDecimal::from_str(new_value.as_str())?;
                let new_value = old_dec + new_dec;
                Value::Number(Number::from_str(new_value.to_plain_string().as_str())?)
            } else {
                old_value
            }
        }
        DataStorageOperationOpcode::Mul => {
            if let Some(old_value) = old_value.as_number()
                && let Some(new_value) = operation.value.as_number()
            {
                let old_dec = BigDecimal::from_str(old_value.as_str())?;
                let new_dec = BigDecimal::from_str(new_value.as_str())?;
                let new_value = old_dec * new_dec;
                Value::Number(Number::from_str(new_value.to_plain_string().as_str())?)
            } else {
                old_value
            }
        }
        DataStorageOperationOpcode::Pow => {
            if let Some(old_value) = old_value.as_number()
                && let Some(new_value) = operation.value.as_i64()
            {
                let old_dec = BigDecimal::from_str(old_value.as_str())?;
                let new_value = old_dec.powi(new_value);
                Value::Number(Number::from_str(new_value.to_plain_string().as_str())?)
            } else {
                old_value
            }
        }
        DataStorageOperationOpcode::Mod => {
            if let Some(old_value) = old_value.as_number()
                && let Some(new_value) = operation.value.as_number()
            {
                let old_dec = BigDecimal::from_str(old_value.as_str())?;
                let new_dec = BigDecimal::from_str(new_value.as_str())?;
                let new_value = old_dec.rem(new_dec);
                Value::Number(Number::from_str(new_value.to_plain_string().as_str())?)
            } else {
                old_value
            }
        }
        DataStorageOperationOpcode::Floor => {
            if let Some(old_value) = old_value.as_number() {
                let old_dec = BigDecimal::from_str(old_value.as_str())?;
                let new_value = old_dec.with_scale_round(0, RoundingMode::Floor);
                Value::Number(Number::from_str(new_value.to_plain_string().as_str())?)
            } else {
                old_value
            }
        }
        DataStorageOperationOpcode::Ceil => {
            if let Some(old_value) = old_value.as_number() {
                let old_dec = BigDecimal::from_str(old_value.as_str())?;
                let new_value = old_dec.with_scale_round(0, RoundingMode::Ceiling);
                Value::Number(Number::from_str(new_value.to_plain_string().as_str())?)
            } else {
                old_value
            }
        }
        DataStorageOperationOpcode::Max => {
            if let Some(old_value) = old_value.as_number()
                && let Some(new_value) = operation.value.as_number()
            {
                let old_dec = BigDecimal::from_str(old_value.as_str())?;
                let new_dec = BigDecimal::from_str(new_value.as_str())?;
                let new_value = old_dec.max(new_dec);
                Value::Number(Number::from_str(new_value.to_plain_string().as_str())?)
            } else {
                old_value
            }
        }
        DataStorageOperationOpcode::Min => {
            if let Some(old_value) = old_value.as_number()
                && let Some(new_value) = operation.value.as_number()
            {
                let old_dec = BigDecimal::from_str(old_value.as_str())?;
                let new_dec = BigDecimal::from_str(new_value.as_str())?;
                let new_value = old_dec.min(new_dec);
                Value::Number(Number::from_str(new_value.to_plain_string().as_str())?)
            } else {
                old_value
            }
        }
        DataStorageOperationOpcode::And => {
            if let Some(old_value) = old_value.as_u64()
                && let Some(new_value) = operation.value.as_u64()
            {
                let new_value = old_value.bitand(new_value);
                Value::Number(new_value.into())
            } else {
                old_value
            }
        }
        DataStorageOperationOpcode::Or => {
            if let Some(old_value) = old_value.as_u64()
                && let Some(new_value) = operation.value.as_u64()
            {
                let new_value = old_value.bitor(new_value);
                Value::Number(new_value.into())
            } else {
                old_value
            }
        }
        DataStorageOperationOpcode::Xor => {
            if let Some(old_value) = old_value.as_u64()
                && let Some(new_value) = operation.value.as_u64()
            {
                let new_value = old_value.bitxor(new_value);
                Value::Number(new_value.into())
            } else {
                old_value
            }
        }
        DataStorageOperationOpcode::LeftShift => {
            if let Some(old_value) = old_value.as_u64()
                && let Some(new_value) = operation.value.as_u64()
            {
                let new_value = old_value.shl(new_value);
                Value::Number(new_value.into())
            } else {
                old_value
            }
        }
        DataStorageOperationOpcode::RightShift => {
            if let Some(old_value) = old_value.as_u64()
                && let Some(new_value) = operation.value.as_u64()
            {
                let new_value = old_value.shr(new_value);
                Value::Number(new_value.into())
            } else {
                old_value
            }
        }
        DataStorageOperationOpcode::Remove => {
            if let Some(old_value_vec) = old_value.as_array_mut() {
                if let Some((index_to_remove, _)) = old_value_vec
                    .iter()
                    .find_position(|x| x == &&operation.value)
                {
                    old_value_vec.remove(index_to_remove);
                }
                old_value
            } else {
                old_value
            }
        }
        DataStorageOperationOpcode::Pop => {
            if let Some(old_value_vec) = old_value.as_array_mut()
                && let Some(idx) = operation.value.as_u64()
            {
                if old_value_vec.len() > idx as usize {
                    old_value_vec.remove(idx as usize);
                }
                old_value
            } else if let Some(old_value_map) = old_value.as_object_mut()
                && let Some(map_key) = operation.value.as_str()
            {
                old_value_map.retain(|k, _| k != map_key);
                old_value
            } else {
                old_value
            }
        }
        DataStorageOperationOpcode::Update => {
            if let Some(old_value_vec) = old_value.as_array_mut()
                && let Some(new_value) = operation.value.as_array()
            {
                let extend = new_value
                    .iter()
                    .filter(|v| !old_value_vec.contains(v))
                    .cloned()
                    .collect::<Vec<_>>();
                old_value_vec.extend(extend);
                old_value
            } else if let Some(old_value_map) = old_value.as_object_mut()
                && let Some(new_value) = operation.value.as_object()
            {
                old_value_map.extend(new_value.clone());
                old_value
            } else {
                old_value
            }
        }
    })
}

async fn sync_all_items(
    db: RoomWrapper,
    player_number: i64,
    tx: ArchipelagoOutgoingWs,
) -> anyhow::Result<()> {
    let inventory = db.inventory(player_number).await?;

    // TODO: Respect items_handling
    tx.send(ReceivedItemsPacket {
        index: 0,
        items: inventory
            .iter()
            .map(|item| NetworkItem {
                flags: item.item_flags,
                location: item.sender_location,
                player: item.sender_number,
                item: item.receiver_item,
            })
            .collect(),
    })
    .await;

    Ok(())
}

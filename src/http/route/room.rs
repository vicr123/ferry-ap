use crate::http::route::RouterState;
use axum::Router;
use axum::extract::ws::{Message, WebSocket};
use axum::extract::{State, WebSocketUpgrade};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use ferry_ap::ap_network::client_server::ClientServerPacket;
use ferry_ap::ap_network::server_client::{ConnectedPacket, ConnectionRefusalReason, ConnectionRefusedPacket, DataPackagePacket, DataPackagePacketData, NetworkPlayer, NetworkSlot, RetrievedPacket, RoomInfoPacket, ServerClientPacket};
use ferry_ap::ap_network::{NetworkVersion, Permissions};
use ferry_ap::db;
use ferry_ap::multiworld_parsing::SlotType;
use ferry_ap::util::check_password;
use ferry_ap::word_list::from_words;
use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use itertools::Itertools;
use sqlx::{Pool, Postgres};
use std::collections::HashMap;
use tokio_util::sync::CancellationToken;
use tracing::{error, info};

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

        let Some(message) = self.rx.next().await else {
            return None;
        };

        let Ok(message) = message else {
            return None;
        };

        let Ok(message) = message.into_text() else {
            return None;
        };

        self.pending_messages = match serde_json::from_slice(message.as_bytes()) {
            Ok(packet) => packet,
            Err(e) => {
                error!("Failed to deserialize incoming message: {}", e);
                error!("Incoming message was: {}", message);
                return None;
            }
        };

        Some(self.pending_messages.remove(0))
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
        items_handling: u8,
        tags: Vec<String>,
    },
}

pub async fn ws_handler(
    state: State<WsRouteState>,
    ws: WebSocketUpgrade,
) -> Result<impl IntoResponse, StatusCode> {
    let room_id = from_words(&state.room).map_err(|_| StatusCode::NOT_FOUND)?;
    let room_players = db::room_players(state.router.db.clone(), &room_id)
        .await
        .map_err(|e| {
            error!("Tried to get room players for room {}: {e:?}", state.room);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    if room_players.is_empty() {
        return Err(StatusCode::NOT_FOUND);
    }

    let room = db::get_room(state.router.db.clone(), &room_id)
        .await
        .map_err(|e| {
            error!("Tried to get room for room {}: {e:?}", state.room);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let cancellation_token = CancellationToken::new();

    let (tx, rx) = state.router.room_broker.tx_rx_room(&room_id).await;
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

        tokio::spawn({
            let cancellation_token = cancellation_token.clone();
            let db = state.router.db.clone();
            let ws_tx = ws_tx.clone();
            async move {
                let mut state = WsState::Connected;

                while let Some(message) = ws_rx.next().await {
                    if cancellation_token.is_cancelled() {
                        break;
                    }

                    if let Err(e) =
                        process_packet(message, &room_id, db.clone(), &mut state, ws_tx.clone())
                            .await
                    {
                        error!("Error processing packet from ws handler: {e}");
                        break;
                    }
                }

                cancellation_token.cancel();
            }
        });
    }))
}

async fn process_packet(
    packet: ClientServerPacket,
    room_id: &[u8],
    db: Pool<Postgres>,
    state: &mut WsState,
    tx: ArchipelagoOutgoingWs,
) -> anyhow::Result<()> {
    match &packet {
        ClientServerPacket::Connect(connect_packet) => {
            if let WsState::Connected = state {
                let room = db::get_room(db.clone(), &room_id).await?;
                if !check_password(connect_packet.password.as_deref(), room.password.as_deref())? {
                    tx.send(ConnectionRefusedPacket {
                        errors: vec![ConnectionRefusalReason::InvalidPassword],
                    })
                    .await;

                    return Ok(());
                }

                let room_players = db::room_players(db.clone(), &room_id).await?;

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

                *state = WsState::Authenticated {
                    items_handling: connect_packet.items_handling,
                    tags: connect_packet.tags.clone(),
                };

                tx.send(ConnectedPacket {
                    team: 0,
                    slot: player.number,
                    players: room_players
                        .iter()
                        .map(|player| NetworkPlayer {
                            team: 0,
                            slot: player.number,
                            alias: Default::default(),
                            name: player.name.clone(),
                        })
                        .collect(),
                    missing_locations: vec![],
                    checked_locations: vec![],
                    slot_data: HashMap::new(),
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
            }
        }
        ClientServerPacket::ConnectUpdate => {}
        ClientServerPacket::Get(get_packet) => {
            let mut map = HashMap::new();

            for key in &get_packet.keys {
                info!("Get key: {key}");
                let value;
                if key.starts_with("_read_") {
                    let inner_key = &key[6..];
                    let parts = inner_key.split("_");
                    if inner_key.starts_with("hints_") {
                        value = serde_json::to_value(&Vec::<()>::new()).unwrap();
                    } else if inner_key.starts_with("slot_data_") {
                        value = serde_json::to_value(&HashMap::<String, ()>::new()).unwrap();
                    } else if inner_key.starts_with("item_name_groups_") {
                        value = serde_json::to_value(&HashMap::<String, ()>::new()).unwrap();
                    } else if inner_key.starts_with("location_name_groups_") {
                        value = serde_json::to_value(&HashMap::<String, ()>::new()).unwrap();
                    } else if inner_key.starts_with("client_status_") {
                        value = serde_json::to_value(&0).unwrap();
                    } else if inner_key.starts_with("race_mode_") {
                        value = serde_json::to_value(&0).unwrap();
                    } else {
                        value = serde_json::to_value(&None::<()>).unwrap();
                    }
                } else {
                    value = serde_json::to_value(&None::<()>).unwrap();
                }
                map.insert(key.clone(), value);
            }

            tx.send(RetrievedPacket { keys: map }).await;
        }
        ClientServerPacket::SetNotify(set_notify_packet) => {}
        ClientServerPacket::GetDataPackage(get_data_package_packet) => {
            if get_data_package_packet.games.is_empty() {
                return Ok(());
            }

            let mut datapackages = db::room_datapackage(db, room_id).await?;
            datapackages.retain(|game, _| get_data_package_packet.games.contains(game));
            tx.send(DataPackagePacket {
                data: DataPackagePacketData {
                    games: datapackages
                }
            }).await;
            return Ok(())
        }
    }

    Ok(())
}

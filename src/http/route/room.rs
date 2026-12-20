use crate::http::route::RouterState;
use axum::Router;
use axum::extract::ws::{Message, WebSocket};
use axum::extract::{State, WebSocketUpgrade};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use ferry_ap::ap_network::{
    ClientServerPacket, NetworkVersion, Permissions, RoomInfoPacket, ServerClientPacket,
};
use ferry_ap::db;
use ferry_ap::word_list::from_words;
use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use itertools::Itertools;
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
    pending_messages: Vec<ClientServerPacket>
}

impl ArchipelagoIncomingWs {
    pub fn new(rx: SplitStream<WebSocket>) -> Self {
        Self {
            rx,
            pending_messages: Vec::new()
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
                return None;
            },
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
                password: room.password,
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
            async move {
                while let Some(message) = ws_rx.next().await {
                    if cancellation_token.is_cancelled() {
                        break;
                    }

                    info!("Received message: {:?}", message);
                }

                cancellation_token.cancel();
            }
        });
    }))
}

use ferry_ap::ap_network::BouncePacket;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use async_broadcast::{broadcast, Receiver, Sender, SendError};
use tokio::io::AsyncWriteExt;
use tokio::sync::RwLock;
use ferry_ap::ap_network::server_client::PrintJsonPacket;
use ferry_ap::db::DbWrapper;
use crate::room_controller::RoomController;

// TODO: Keep weak references to these so the room shuts down once no one else is listening
#[derive(Default)]
pub struct RoomBroker {
    rooms: Arc<RwLock<HashMap<Vec<u8>, (Sender<BrokerMessage>, Receiver<BrokerMessage>)>>>,
}

#[derive(Clone)]
pub enum BrokerMessage {
    DataStorageChanged {
        key: String,
        value: Value,
        old_value: Value,
        slot: i64
    },
    LocationChecked {
        sending_player: i64,
        sending_location: i64
    },
    ItemReceived {
        index: i64,
        sending_player: i64,
        sending_location: i64,
        receiving_player: i64,
        receiving_item: i64,
        flags: i64
    },
    Bounce {
        bounce_packet: BouncePacket
    },
    Chat {
        message_packet: PrintJsonPacket
    },
    Disconnect
}

impl RoomBroker {
    pub fn new() -> Self {
        Self::default()
    }

    async fn create_broadcast_for_room(&self, room_id: &[u8]) -> Sender<BrokerMessage> {
        let (tx, rx) = broadcast(2048);
        self.rooms
            .write()
            .await
            .insert(room_id.to_vec(), (tx.clone(), rx));
        tx
    }

    pub async fn rx_room(&self, room_id: &[u8]) -> Receiver<BrokerMessage> {
        let rooms = self.rooms.read().await;
        if let Some((tx, _)) = rooms.get(room_id) {
            tx.new_receiver()
        } else {
            drop(rooms);
            let tx = self.create_broadcast_for_room(room_id).await;
            tx.new_receiver()
        }
    }

    pub async fn tx_room(&self, room_id: &[u8]) -> Sender<BrokerMessage> {
        let rooms = self.rooms.read().await;
        if let Some((tx, _)) = rooms.get(room_id) {
            tx.clone()
        } else {
            drop(rooms);
            let tx = self.create_broadcast_for_room(room_id).await;
            tx
        }
    }

    pub async fn tx_rx_room(
        &self,
        room_id: &[u8],
    ) -> (Sender<BrokerMessage>, Receiver<BrokerMessage>) {
        let rooms = self.rooms.read().await;
        if let Some((tx, _)) = rooms.get(room_id) {
            (tx.clone(), tx.new_receiver())
        } else {
            drop(rooms);
            let tx = self.create_broadcast_for_room(room_id).await;
            let rx = tx.new_receiver();
            (tx, rx)
        }
    }

    pub async fn tx_room_oneshot(
        &self,
        room_id: &[u8],
        message: BrokerMessage,
    ) -> Result<(), SendError<BrokerMessage>> {
        let rooms = self.rooms.read().await;
        if let Some((tx, _)) = rooms.get(room_id) {
            tx.broadcast(message).await?;
        }
        Ok(())
    }

    pub async fn create_room_controller(&self, db: DbWrapper, room_id: &[u8]) -> RoomController {
        let tx_room = self.tx_room(room_id).await;
        RoomController::new(room_id, db.clone(), tx_room)
    }
}

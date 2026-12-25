use crate::room_broker::BrokerMessage;
use ferry_ap::ap_network::BouncePacket;
use ferry_ap::db::DbWrapper;
use tokio::sync::broadcast::Sender;
use tokio::sync::broadcast::error::SendError;

#[derive(Clone)]
pub struct RoomController {
    room: Box<[u8]>,
    db: DbWrapper,
    tx: Sender<BrokerMessage>,
}

impl RoomController {
    pub fn new(room: &[u8], db: DbWrapper, tx: Sender<BrokerMessage>) -> Self {
        Self {
            room: room.to_vec().into_boxed_slice(),
            db,
            tx,
        }
    }

    pub fn db(&self) -> DbWrapper {
        self.db.clone()
    }

    pub async fn tx(&self, message: BrokerMessage) -> Result<(), SendError<BrokerMessage>> {
        self.tx.send(message)?;

        Ok(())
    }

    pub async fn check_locations(&self, slot: i64, locations: &[i64]) -> anyhow::Result<()> {
        let db_room = self.db.room(&self.room);

        let results = db_room.check_locations(slot, locations).await?;

        for result in results {
            let _ = self.tx.send(BrokerMessage::ItemReceived {
                index: result.index,
                sending_player: result.sender_number,
                sending_location: result.sender_location,
                receiving_player: result.receiver_number,
                receiving_item: result.receiver_item,
                flags: result.item_flags,
            });
            let _ = self.tx.send(BrokerMessage::LocationChecked {
                sending_player: result.sender_number,
                sending_location: result.sender_location,
            });
        }

        Ok(())
    }

    pub async fn bounce(&self, bounce_packet: BouncePacket) {
        let _ = self.tx.send(BrokerMessage::Bounce { bounce_packet });
    }
}

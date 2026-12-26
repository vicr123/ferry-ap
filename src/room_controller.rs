use crate::room_broker::BrokerMessage;
use async_broadcast::{SendError, Sender};
use ferry_ap::ap_network::print_json::{JsonMessagePart, PrintJsonPacket};
use ferry_ap::ap_network::server_client::NetworkItem;
use ferry_ap::ap_network::{BouncePacket, ClientStatus};
use ferry_ap::db::DbWrapper;
use ferry_ap::multiworld_parsing::ReleaseCollectMode;
use std::collections::HashMap;
use tracing::log;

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
        self.tx.broadcast(message).await?;

        Ok(())
    }

    pub async fn check_locations(&self, slot: i64, locations: &[i64]) -> anyhow::Result<()> {
        let db_room = self.db.room(&self.room);

        let results = db_room.check_locations(slot, locations).await?;

        for result in results {
            if let Err(e) = self
                .tx
                .broadcast(BrokerMessage::ItemReceived {
                    index: result.index,
                    sending_player: result.sender_number,
                    sending_location: result.sender_location,
                    receiving_player: result.receiver_number,
                    receiving_item: result.receiver_item,
                    flags: result.item_flags,
                })
                .await
            {
                log::error!("Failed to send item received message: {}", e);
            }
            if let Err(e) = self
                .tx
                .broadcast(BrokerMessage::LocationChecked {
                    sending_player: result.sender_number,
                    sending_location: result.sender_location,
                })
                .await
            {
                log::error!("Failed to send location checked message: {}", e);
            }
            if let Err(e) = self
                .tx
                .broadcast(BrokerMessage::Chat {
                    message_packet: PrintJsonPacket::item_send(
                        result.sender_number,
                        result.sender_location,
                        result.receiver_number,
                        result.receiver_item,
                        result.item_flags,
                    ),
                })
                .await
            {
                log::error!("Failed to send item received chat message: {}", e);
            }
        }

        Ok(())
    }

    pub async fn release_game(&self, slot: i64) -> anyhow::Result<()> {
        let db_room = self.db.room(&self.room);
        let locations = db_room.clone().locations(slot).await?;
        let missing_locations = locations
            .iter()
            .filter_map(|location| {
                if location.checked_at.is_none() {
                    Some(location.sender_location)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();

        self.check_locations(slot, &missing_locations).await?;


        self.tx
            .broadcast(BrokerMessage::Chat {
                message_packet: PrintJsonPacket::release(slot),
            })
            .await?;

        Ok(())
    }

    pub async fn collect_game(&self, slot: i64) -> anyhow::Result<()> {
        let db_room = self.db.room(&self.room);
        let locations = db_room.clone().locations_sent_to(slot).await?;
        let missing_locations = locations
            .iter()
            .filter(|location| location.checked_at.is_none())
            .fold(HashMap::new(), |mut map, location| {
                let vec = map.entry(location.sender_number).or_insert(Vec::new());
                vec.push(location.sender_location);
                map
            });

        for (slot, missing_locations) in missing_locations {
            self.check_locations(slot, &missing_locations).await?
        }

        self.tx
            .broadcast(BrokerMessage::Chat {
                message_packet: PrintJsonPacket::collect(slot),
            })
            .await?;

        Ok(())
    }

    pub async fn bounce(&self, bounce_packet: BouncePacket) {
        let _ = self
            .tx
            .broadcast(BrokerMessage::Bounce { bounce_packet })
            .await;
    }

    pub async fn process_chat_message(&self, message: &str, slot: i64) {
        if let Err(e) = self
            .tx
            .broadcast(BrokerMessage::Chat {
                message_packet: PrintJsonPacket::chat_message(slot, 0, message),
            })
            .await
        {
            log::error!("Failed to send chat message: {}", e);
        }
    }

    pub async fn disconnect_players(&self) {
        let _ = self.tx.broadcast(BrokerMessage::Disconnect).await;
    }

    pub async fn set_player_ready(&self, slot: i64, ready: bool) -> anyhow::Result<()> {
        let old_status = self.calculate_client_status(slot).await?;
        self.db.room(&self.room).set_ready(slot, ready).await?;
        let new_status = self.calculate_client_status(slot).await?;

        self.tx
            .broadcast(BrokerMessage::DataStorageChanged {
                slot: 0,
                key: format!("client_status_0_{slot}"),
                value: serde_json::to_value(new_status)?,
                old_value: serde_json::to_value(old_status)?,
            })
            .await?;

        Ok(())
    }

    pub async fn goal_slot(&self, slot: i64) -> anyhow::Result<()> {
        let old_status = self.calculate_client_status(slot).await?;
        let db_room = self.db.room(&self.room);
        db_room.clone().set_goaled(slot).await?;

        self.tx
            .broadcast(BrokerMessage::DataStorageChanged {
                slot: 0,
                key: format!("client_status_0_{slot}"),
                value: serde_json::to_value(ClientStatus::Goal)?,
                old_value: serde_json::to_value(old_status)?,
            })
            .await?;

        let room = db_room.get_room().await?;
        if room.release_mode == ReleaseCollectMode::Goal {
            self.release_game(slot).await?;
        }
        if room.collect_mode == ReleaseCollectMode::Goal {
            self.collect_game(slot).await?;
        }

        self.tx
            .broadcast(BrokerMessage::Chat {
                message_packet: PrintJsonPacket::goal(slot),
            })
            .await?;

        Ok(())
    }

    pub async fn calculate_client_status(&self, slot: i64) -> anyhow::Result<ClientStatus> {
        let db_room = self.db.room(&self.room);
        let player = db_room
            .room_players()
            .await?
            .into_iter()
            .find(|player| player.number == slot)
            .ok_or(anyhow::anyhow!("Player not found"))?;

        if player.goal_reached {
            Ok(ClientStatus::Goal)
        } else if player.ready {
            Ok(ClientStatus::Ready)
        } else {
            // TODO: Is the client connected?
            Ok(ClientStatus::Unknown)
        }
    }
}

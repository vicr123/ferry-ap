use crate::room_broker::BrokerMessage;
use async_broadcast::{SendError, Sender};
use ferry_ap::ap_network::BouncePacket;
use ferry_ap::ap_network::server_client::{JsonMessagePart, NetworkItem, PrintJsonPacket};
use ferry_ap::db::DbWrapper;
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
                    message_packet: PrintJsonPacket::ItemSend {
                        receiving: result.sender_number,
                        item: NetworkItem {
                            item: result.receiver_item,
                            flags: result.item_flags,
                            player: result.sender_number,
                            location: result.sender_location,
                        },
                        data: if result.sender_number == result.receiver_number {
                            vec![
                                JsonMessagePart::player_id(result.sender_number),
                                JsonMessagePart::text(" found their own "),
                                JsonMessagePart::item_id(
                                    result.receiver_item,
                                    result.item_flags,
                                    result.receiver_number,
                                ),
                                JsonMessagePart::text(" (at "),
                                JsonMessagePart::location_id(
                                    result.sender_location,
                                    result.sender_number,
                                ),
                                JsonMessagePart::text(")"),
                            ]
                        } else {vec![
                            JsonMessagePart::player_id(result.sender_number),
                            JsonMessagePart::text(" sent "),
                            JsonMessagePart::item_id(
                                result.receiver_item,
                                result.item_flags,
                                result.receiver_number,
                            ),
                            JsonMessagePart::text(" to "),
                            JsonMessagePart::player_id(result.receiver_number),
                            JsonMessagePart::text(" (found at "),
                            JsonMessagePart::location_id(
                                result.sender_location,
                                result.sender_number,
                            ),
                            JsonMessagePart::text(")"),
                        ]},
                    },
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

        self.check_locations(slot, &missing_locations).await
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

        Ok(())
    }

    pub async fn bounce(&self, bounce_packet: BouncePacket) {
        let _ = self
            .tx
            .broadcast(BrokerMessage::Bounce { bounce_packet })
            .await;
    }

    pub async fn process_chat_message(&self, message: &str, player: i64) {
        if let Err(e) = self
            .tx
            .broadcast(BrokerMessage::Chat {
                message_packet: PrintJsonPacket::Chat {
                    message: message.to_string(),
                    slot: player,
                    team: 0,
                    data: vec![
                        JsonMessagePart::player_id(player),
                        JsonMessagePart::text(": "),
                        JsonMessagePart::text(message),
                    ],
                },
            })
            .await
        {
            log::error!("Failed to send chat message: {}", e);
        }
    }
    
    pub async fn disconnect_players(&self) {
        let _ = self
            .tx
            .broadcast(BrokerMessage::Disconnect)
            .await;
    }
}

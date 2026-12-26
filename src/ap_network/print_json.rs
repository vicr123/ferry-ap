use crate::ap_network::server_client::NetworkItem;
use jwt_simple::prelude::Serialize;

#[derive(Debug, Serialize, Clone)]
#[serde(tag = "type", rename_all = "PascalCase")]
pub enum PrintJsonPacket {
    ItemSend {
        data: Vec<JsonMessagePart>,
        item: NetworkItem,
        receiving: i64, // Destination player's ID
    },
    ItemCheat {
        data: Vec<JsonMessagePart>,
        item: NetworkItem,
        team: i64,
        receiving: i64, // Destination player's ID
    },
    // Hint // TODO
    Join {
        data: Vec<JsonMessagePart>,
        team: i64,
        slot: i64,
        tags: Vec<String>,
    },
    Part {
        data: Vec<JsonMessagePart>,
        team: i64,
        slot: i64,
    },
    Chat {
        data: Vec<JsonMessagePart>,
        team: i64,
        slot: i64,
        message: String,
    },
    ServerChat {
        data: Vec<JsonMessagePart>,
        message: String,
    },
    Tutorial {
        data: Vec<JsonMessagePart>,
    },
    TagsChanged {
        data: Vec<JsonMessagePart>,
        team: i64,
        slot: i64,
        tags: Vec<String>,
    },
    CommandResult {
        data: Vec<JsonMessagePart>,
    },
    AdminCommandResult {
        data: Vec<JsonMessagePart>,
    },
    Goal {
        data: Vec<JsonMessagePart>,
        team: i64,
        slot: i64,
    },
    Release {
        data: Vec<JsonMessagePart>,
        team: i64,
        slot: i64,
    },
    Collect {
        data: Vec<JsonMessagePart>,
        team: i64,
        slot: i64,
    },
    Countdown {
        data: Vec<JsonMessagePart>,
        countdown: i64,
    },
}

impl PrintJsonPacket {
    pub fn chat_message(player: i64, team: i64, message: &str) -> Self {
        PrintJsonPacket::Chat {
            message: message.to_string(),
            slot: player,
            team: 0,
            data: vec![
                JsonMessagePart::text("["),
                JsonMessagePart::player_id(player),
                JsonMessagePart::text("]: "),
                JsonMessagePart::text(message),
            ],
        }
    }

    pub fn item_send(
        sender_number: i64,
        sender_location: i64,
        receiver_number: i64,
        receiver_item: i64,
        item_flags: i64,
    ) -> Self {
        PrintJsonPacket::ItemSend {
            receiving: sender_number,
            item: NetworkItem {
                item: receiver_item,
                flags: item_flags,
                player: sender_number,
                location: sender_location,
            },
            data: if sender_number == receiver_number {
                vec![
                    JsonMessagePart::text("[Server]: "),
                    JsonMessagePart::player_id(sender_number),
                    JsonMessagePart::text(" found their own "),
                    JsonMessagePart::item_id(receiver_item, item_flags, receiver_number),
                    JsonMessagePart::text(" (at "),
                    JsonMessagePart::location_id(sender_location, sender_number),
                    JsonMessagePart::text(")"),
                ]
            } else {
                vec![
                    JsonMessagePart::text("[Server]: "),
                    JsonMessagePart::player_id(sender_number),
                    JsonMessagePart::text(" sent "),
                    JsonMessagePart::item_id(receiver_item, item_flags, receiver_number),
                    JsonMessagePart::text(" to "),
                    JsonMessagePart::player_id(receiver_number),
                    JsonMessagePart::text(" (found at "),
                    JsonMessagePart::location_id(sender_location, sender_number),
                    JsonMessagePart::text(")"),
                ]
            },
        }
    }

    pub fn join(player: i64, tags: &[String], game: &str) -> Self {
        PrintJsonPacket::Join {
            slot: player,
            team: 0,
            tags: tags.to_vec(),
            data: vec![
                JsonMessagePart::text("[Server]: "),
                JsonMessagePart::player_id(player),
                JsonMessagePart::text(&format!(
                    " joined (playing {}, with tags [{}])",
                    game,
                    tags.join(", ")
                )),
            ],
        }
    }

    pub fn part(player: i64, tags: &[String], game: &str) -> Self {
        PrintJsonPacket::Part {
            slot: player,
            team: 0,
            data: vec![
                JsonMessagePart::text("[Server]: "),
                JsonMessagePart::player_id(player),
                JsonMessagePart::text(&format!(
                    " (playing {game}) left (had tags [{}])",
                    tags.join(", ")
                )),
            ],
        }
    }

    pub fn tags_changed(player: i64, old_tags: &[String], new_tags: &[String], game: &str) -> Self {
        PrintJsonPacket::TagsChanged {
            slot: player,
            team: 0,
            data: vec![
                JsonMessagePart::text("[Server]: "),
                JsonMessagePart::player_id(player),
                JsonMessagePart::text(&format!(
                    " (playing {game}) updated their tags from [{}] to [{}]",
                    old_tags.join(", "),
                    new_tags.join(", "),
                )),
            ],
            tags: new_tags.to_vec(),
        }
    }

    pub fn release(player: i64) -> Self {
        PrintJsonPacket::Release {
            slot: player,
            team: 0,
            data: vec![
                JsonMessagePart::text("[Server]: "),
                JsonMessagePart::player_id(player),
                JsonMessagePart::text(" released their remaining items."),
            ],
        }
    }

    pub fn collect(player: i64) -> Self {
        PrintJsonPacket::Collect {
            slot: player,
            team: 0,
            data: vec![
                JsonMessagePart::text("[Server]: "),
                JsonMessagePart::player_id(player),
                JsonMessagePart::text(" collected all their items."),
            ],
        }
    }

    pub fn goal(player: i64) -> Self {
        PrintJsonPacket::Goal {
            slot: player,
            team: 0,
            data: vec![
                JsonMessagePart::text("[Server]: "),
                JsonMessagePart::player_id(player),
                JsonMessagePart::text(" achieved their goal condition."),
            ],
        }
    }

    pub fn tutorial(player: i64) -> Vec<Self> {
        vec![
            PrintJsonPacket::Tutorial {
                data: vec![
                    JsonMessagePart::text("You have logged in successfully as "),
                    JsonMessagePart::player_id(player),
                    JsonMessagePart::text("."),
                ],
            },
            PrintJsonPacket::Tutorial {
                data: vec![JsonMessagePart::text(
                    "Get started with server commands by issuing the !help command.",
                )],
            },
            PrintJsonPacket::Tutorial {
                data: vec![JsonMessagePart::text(
                    "If your client supports it, you may also be able to run local commands - you can use the /help command for more information on these.",
                )],
            },
        ]
    }
}

#[derive(Debug, Serialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum JsonMessagePart {
    Text {
        text: String,
    },
    PlayerId {
        text: String,
    },
    PlayerName {
        text: String,
    },
    ItemId {
        text: String,
        flags: i64,
        player: i64,
    },
    ItemName {
        text: String,
        flags: i64,
        player: i64,
    },
    LocationId {
        text: String,
        player: i64,
    },
    LocationName {
        text: String,
        player: i64,
    },
    EntranceName {
        text: String,
    },
    // HintStatus // TODO
    Color {
        text: String,
        color: JsonMessageColor,
    },
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "snake_case")]
pub enum JsonMessageColor {
    Bold,
    Underline,
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BlackBg,
    RedBg,
    GreenBg,
    YellowBg,
    BlueBg,
    MagentaBg,
    CyanBg,
    WhiteBg,
}

impl JsonMessagePart {
    pub fn text(text: &str) -> Self {
        JsonMessagePart::Text {
            text: text.to_string(),
        }
    }

    pub fn player_id(player_id: i64) -> Self {
        JsonMessagePart::PlayerId {
            text: player_id.to_string(),
        }
    }

    pub fn player_name(player_id: i64) -> Self {
        JsonMessagePart::PlayerName {
            text: player_id.to_string(),
        }
    }

    pub fn item_id(item_id: i64, flags: i64, player: i64) -> Self {
        JsonMessagePart::ItemId {
            text: item_id.to_string(),
            flags,
            player,
        }
    }

    pub fn item_name(item_name: &str, flags: i64, player: i64) -> Self {
        JsonMessagePart::ItemName {
            text: item_name.to_string(),
            flags,
            player,
        }
    }

    pub fn location_id(location_id: i64, player: i64) -> Self {
        JsonMessagePart::LocationId {
            text: location_id.to_string(),
            player,
        }
    }

    pub fn location_name(location_name: &str, player: i64) -> Self {
        JsonMessagePart::LocationName {
            text: location_name.to_string(),
            player,
        }
    }

    pub fn entrance_name(entrance_name: &str) -> Self {
        JsonMessagePart::EntranceName {
            text: entrance_name.to_string(),
        }
    }

    pub fn color(text: &str, color: JsonMessageColor) -> Self {
        JsonMessagePart::Color {
            text: text.to_string(),
            color,
        }
    }
}

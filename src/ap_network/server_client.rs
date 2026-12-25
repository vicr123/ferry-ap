use crate::ap_network::{BouncePacket, NetworkVersion, Permissions};
use crate::multiworld_parsing::SlotType;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Serialize)]
#[serde(tag = "cmd", rename_all = "PascalCase")]
pub enum ServerClientPacket {
    RoomInfo(RoomInfoPacket),
    ConnectionRefused(ConnectionRefusedPacket),
    Connected(ConnectedPacket),
    Retrieved(RetrievedPacket),
    DataPackage(DataPackagePacket),
    SetReply(SetReplyPacket),
    LocationInfo(LocationInfoPacket),
    ReceivedItems(ReceivedItemsPacket),
    RoomUpdate(RoomUpdatePacket),
    Bounced(BouncePacket),

    #[serde(rename = "PrintJSON")]
    PrintJson(PrintJsonPacket),
}

#[derive(Debug, Serialize)]
pub struct RoomInfoPacket {
    pub version: NetworkVersion,
    pub generator_version: NetworkVersion,
    pub tags: Vec<String>,
    pub password: bool,
    pub permissions: Permissions,
    pub hint_cost: i64,
    pub location_check_points: i64,
    pub games: Vec<String>,
    pub datapackage_checksums: HashMap<String, String>,
    pub seed_name: String,
    pub time: f64,
}

impl Into<ServerClientPacket> for RoomInfoPacket {
    fn into(self) -> ServerClientPacket {
        ServerClientPacket::RoomInfo(self)
    }
}

#[derive(Debug, Serialize)]
pub struct ConnectionRefusedPacket {
    pub errors: Vec<ConnectionRefusalReason>,
}

impl Into<ServerClientPacket> for ConnectionRefusedPacket {
    fn into(self) -> ServerClientPacket {
        ServerClientPacket::ConnectionRefused(self)
    }
}

#[derive(Debug, Serialize)]
pub struct ConnectedPacket {
    pub team: i64,
    pub slot: i64,
    pub players: Vec<NetworkPlayer>,
    pub missing_locations: Vec<i64>,
    pub checked_locations: Vec<i64>,
    pub slot_data: Value,
    pub slot_info: HashMap<i64, NetworkSlot>,
    pub hint_points: i64,
}

impl Into<ServerClientPacket> for ConnectedPacket {
    fn into(self) -> ServerClientPacket {
        ServerClientPacket::Connected(self)
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "PascalCase")]
pub enum ConnectionRefusalReason {
    InvalidSlot,
    InvalidGame,
    IncompatibleVersion,
    InvalidPassword,
    InvalidItemsHandling,
}

#[derive(Debug, Serialize, Clone)]
#[serde(into = "NetworkSlotProxy")]
pub struct NetworkSlot {
    pub name: String,
    pub game: String,
    pub r#type: SlotType,
}

#[derive(Serialize)]
struct NetworkSlotProxy {
    pub name: String,
    pub game: String,
    pub r#type: i64,
    pub group_members: Vec<i64>,
    pub class: String,
}

impl From<NetworkSlot> for NetworkSlotProxy {
    fn from(value: NetworkSlot) -> Self {
        NetworkSlotProxy {
            name: value.name,
            game: value.game,
            r#type: match value.r#type {
                SlotType::Spectator => 0,
                SlotType::Player => 1,
                SlotType::Group { .. } => 2,
            },
            group_members: match value.r#type {
                SlotType::Group { group_members } => group_members.to_vec(),
                _ => vec![],
            },
            class: "NetworkSlot".into(),
        }
    }
}

#[derive(Debug, Serialize, Clone)]
#[serde(into = "NetworkPlayerProxy")]
pub struct NetworkPlayer {
    pub team: i64,
    pub slot: i64,
    pub alias: String,
    pub name: String,
}

#[derive(Serialize)]
struct NetworkPlayerProxy {
    pub team: i64,
    pub slot: i64,
    pub alias: String,
    pub name: String,
    pub class: String,
}

impl From<NetworkPlayer> for NetworkPlayerProxy {
    fn from(value: NetworkPlayer) -> Self {
        Self {
            team: value.team,
            slot: value.slot,
            alias: value.alias,
            name: value.name,
            class: "NetworkPlayer".into(),
        }
    }
}

#[derive(Debug, Serialize, Clone)]
#[serde(into = "NetworkItemProxy")]
pub struct NetworkItem {
    pub item: i64,
    pub location: i64,
    pub player: i64,
    pub flags: i64
}

#[derive(Serialize)]
pub struct NetworkItemProxy {
    item: i64,
    location: i64,
    player: i64,
    flags: i64,
    class: String
}

impl From<NetworkItem> for NetworkItemProxy {
    fn from(value: NetworkItem) -> Self {
        Self {
            item: value.item,
            location: value.location,
            player: value.player,
            flags: value.flags,
            class: "NetworkItem".into(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct RetrievedPacket {
    pub keys: HashMap<String, Value>,

    #[serde(flatten)]
    pub extra: Value,
}

impl From<RetrievedPacket> for ServerClientPacket {
    fn from(value: RetrievedPacket) -> Self {
        ServerClientPacket::Retrieved(value)
    }
}

#[derive(Debug, Serialize)]
pub struct DataPackagePacket {
    pub data: DataPackagePacketData
}

#[derive(Debug, Serialize)]
pub struct DataPackagePacketData {
    pub games: HashMap<String, Value>
}

impl From<DataPackagePacket> for ServerClientPacket {
    fn from(value: DataPackagePacket) -> Self {
        ServerClientPacket::DataPackage(value)
    }
}

#[derive(Debug, Serialize)]
pub struct SetReplyPacket {
    pub key: String,
    pub value: Value,
    pub original_value: Value,
    pub slot: i64,

    #[serde(flatten)]
    pub extra: Value,
}

impl From<SetReplyPacket> for ServerClientPacket {
    fn from(value: SetReplyPacket) -> Self {
        ServerClientPacket::SetReply(value)
    }
}

#[derive(Debug, Serialize)]
pub struct LocationInfoPacket {
    pub locations: Vec<NetworkItem>
}

impl From<LocationInfoPacket> for ServerClientPacket {
    fn from(value: LocationInfoPacket) -> Self {
        ServerClientPacket::LocationInfo(value)
    }
}

#[derive(Debug, Serialize)]
pub struct ReceivedItemsPacket {
    pub index: i64,
    pub items: Vec<NetworkItem>
}

impl From<ReceivedItemsPacket> for ServerClientPacket {
    fn from(value: ReceivedItemsPacket) -> Self {
        ServerClientPacket::ReceivedItems(value)
    }
}

#[derive(Debug, Serialize)]
pub struct RoomUpdatePacket {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub players: Option<Vec<NetworkPlayer>>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checked_locations: Option<Vec<i64>>
}

impl From<RoomUpdatePacket> for ServerClientPacket {
    fn from(value: RoomUpdatePacket) -> Self {
        ServerClientPacket::RoomUpdate(value)
    }
}

impl From<BouncePacket> for ServerClientPacket {
    fn from(value: BouncePacket) -> Self {
        ServerClientPacket::Bounced(value)
    }
}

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
        tags: Vec<String>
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
        message: String
    },
    ServerChat {
        data: Vec<JsonMessagePart>,
        message: String
    },
    Tutorial {
        data: Vec<JsonMessagePart>,
    },
    TagsChanged {
        data: Vec<JsonMessagePart>,
        team: i64,
        slot: i64,
        tags: Vec<String>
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
        countdown: i64
    }
}

#[derive(Debug, Serialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum JsonMessagePart {
    Text {
        text: String
    },
    PlayerId {
        text: String
    },
    PlayerName {
        text: String
    },
    ItemId {
        text: String,
        flags: i64,
        player: i64,
    },
    ItemName {
        text: String,
        flags: i64,
        player: i64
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
        text: String
    },
    // HintStatus // TODO
    Color {
        text: String,
        color: JsonMessageColor
    }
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
        JsonMessagePart::Text { text: text.to_string() }
    }

    pub fn player_id(player_id: i64) -> Self {
        JsonMessagePart::PlayerId { text: player_id.to_string() }
    }

    pub fn player_name(player_id: i64) -> Self {
        JsonMessagePart::PlayerName { text: player_id.to_string() }
    }

    pub fn item_id(item_id: i64, flags: i64, player: i64) -> Self {
        JsonMessagePart::ItemId { text: item_id.to_string(), flags, player }
    }

    pub fn item_name(item_name: &str, flags: i64, player: i64) -> Self {
        JsonMessagePart::ItemName { text: item_name.to_string(), flags, player }
    }

    pub fn location_id(location_id: i64, player: i64) -> Self {
        JsonMessagePart::LocationId { text: location_id.to_string(), player }
    }

    pub fn location_name(location_name: &str, player: i64) -> Self {
        JsonMessagePart::LocationName { text: location_name.to_string(), player }
    }

    pub fn entrance_name(entrance_name: &str) -> Self {
        JsonMessagePart::EntranceName { text: entrance_name.to_string() }
    }

    pub fn color(text: &str, color: JsonMessageColor) -> Self {
        JsonMessagePart::Color { text: text.to_string(), color }
    }
}

impl From<PrintJsonPacket> for ServerClientPacket {
    fn from(value: PrintJsonPacket) -> Self {
        ServerClientPacket::PrintJson(value)
    }
}
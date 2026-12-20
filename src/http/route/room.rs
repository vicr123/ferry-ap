use crate::http::route::RouterState;
use axum::Router;
use axum::extract::{State, WebSocketUpgrade};
use axum::response::IntoResponse;
use axum::routing::get;

#[derive(Clone)]
pub struct WsRouteState {
    pub(crate) room: String,
    pub(crate) router: RouterState,
}

pub fn create_room_router() -> Router<WsRouteState> {
    Router::new().route("/", get(ws_handler))
}

pub async fn ws_handler(state: State<WsRouteState>, ws: WebSocketUpgrade) -> impl IntoResponse {
    // TODO: Check if the room exists

    ws.on_upgrade(async move |socket| {

    })
}

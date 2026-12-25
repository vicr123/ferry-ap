pub mod room;
pub mod webhost;

use std::sync::Arc;
use crate::http::route::room::{WsRouteState, create_room_router};
use crate::http::route::webhost::create_webhost_router;
use axum::Router;
use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{any, get};
use axum_extra::TypedHeader;
use axum_extra::headers::Host;
use regex::Regex;
use tower::ServiceExt;
use ferry_ap::db::DbWrapper;
use crate::room_broker::RoomBroker;
use crate::room_controller::RoomController;

#[derive(Clone)]
pub struct RouterState {
    pub db: DbWrapper,
    pub room_broker: Arc<RoomBroker>,
}

impl RouterState {
    pub async fn create_room_controller(&self, room_id: &[u8]) -> RoomController {
        self.room_broker.create_room_controller(self.db.clone(), room_id).await
    }
}

pub fn setup_routes(config: &crate::config::Config) -> Router<RouterState> {
    let hosts = config.hosts.clone();

    let webhost_routes = create_webhost_router(config);
    let ws_routes = create_room_router();

    Router::new().fallback(any(
        |host: Option<TypedHeader<Host>>, state: State<RouterState>, request: Request<Body>| async move {
            let Some(host) = host else {
                // Bad Gateway?
                return Err(StatusCode::BAD_GATEWAY);
            };

            if hosts.webhost.iter().any(|h| h == host.hostname()) {
                return Ok(webhost_routes.with_state(state.0).oneshot(request).await.into_response());
            }

            if let Some(room) = hosts.rooms.iter().find_map(|h| {
                let regex = Regex::new(&h.replace("{room}", "(?<room>.+)")).ok()?;
                regex
                    .captures(host.hostname())
                    .and_then(|captures| captures.name("room"))
                    .map(|capture| capture.as_str().to_string())
            }) {
                return Ok(ws_routes
                    .with_state(WsRouteState {
                        room,
                        router: state.0,
                    })
                    .oneshot(request)
                    .await
                    .into_response());
            }

            Err(StatusCode::BAD_GATEWAY)
        },
    ))
}

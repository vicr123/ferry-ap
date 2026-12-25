pub mod route;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use sqlx::{Pool, Postgres};
use tokio::net::{TcpListener, UnixListener};
use tracing::{error, info};
use ferry_ap::db::DbWrapper;
use crate::Args;
use crate::config::Listen;
use crate::http::route::{setup_routes, RouterState};

pub async fn start_web_server(config: &crate::config::Config, db: Pool<Postgres>) {
    let mut handles = Vec::new();
    
    let router_state = RouterState {
        db: DbWrapper::new(db),
        room_broker: Default::default()
    };
    let app = setup_routes(config).with_state(router_state);

    for listener in &config.listen {
        match listener {
            Listen::Port {
                port,
                ..
            } => {
                let Ok(listener) = TcpListener::bind(format!("0.0.0.0:{port}")).await else {
                    error!("Failed to bind to port {port}");
                    return;
                };

                let app = app.clone();

                handles.push(tokio::task::spawn(async move {
                    if let Err(e) = axum::serve(listener, app).await {
                        error!("Failed to start server: {}", e);
                    }
                }));
                info!("Listening on TCP port {port}");
            }
            Listen::UnixSocket {
                socket_path,
                mode,
                ..
            } => {
                let Ok(unix_listener) = UnixListener::bind(socket_path) else {
                    error!("Failed to bind to unix socket: {}", socket_path);
                    continue;
                };

                if let Some(mode) = mode {
                    if let Err(e) = fs::set_permissions(socket_path, fs::Permissions::from_mode(*mode)) {
                        error!("Failed to set permissions on unix socket: {}", e);
                        continue;
                    }
                }

                let app = app.clone();

                handles.push(tokio::task::spawn(async move {
                    if let Err(e) = axum::serve(unix_listener, app).await {
                        error!("Failed to start server: {}", e);
                    }
                }));
                info!("Listening on {socket_path}");
            }
        }
    }

    for handle in handles {
        let _ = handle.await;
    }
}
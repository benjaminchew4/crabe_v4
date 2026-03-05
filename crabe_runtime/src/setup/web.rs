use crate::config::web::WebConfig;
use crate::setup::SetupError;
use crate::task::TaskQueue;
use crabe_framework::data::world::WorldSnapshot;
use crabe_web::AquariumServer;
use flume::Receiver;
use std::net::{IpAddr, SocketAddr};

async fn build_server(
    cfg: &WebConfig,
    rx: Receiver<WorldSnapshot>,
) -> Result<AquariumServer, SetupError> {
    let addr = SocketAddr::new(IpAddr::V4(cfg.server.ip), cfg.server.port);
    let tcp = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(SetupError::Web)?;
    let server = AquariumServer::new(tcp, rx);
    Ok(server)
}

pub async fn setup(
    cfg: &WebConfig,
    rx: Receiver<WorldSnapshot>,
    tasks: &mut TaskQueue,
) -> Result<(), SetupError> {
    let server = build_server(cfg, rx).await?;
    Ok(tasks.register(server))
}

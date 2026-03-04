use crabe_framework::data::world::WorldSnapshot;
use futures_util::{SinkExt, StreamExt};
use salvo::Router;
use salvo::prelude::*;
use salvo::websocket::{Message, WebSocket};
use salvo::{Server, conn::quinn::QuinnAcceptor};
use serde::Serialize;
use tokio::select;
use tokio::sync::broadcast::Sender;
use tokio::sync::{broadcast, mpsc};

#[derive(Serialize)]
pub enum ViewerMessage {
    Snapshot(WorldSnapshot),
}

pub struct ClientState {
    pub vis_rx: broadcast::Receiver<WorldSnapshot>,
}

struct AquariumServer {
    broadcast_tx: Sender<WorldSnapshot>,
}

async fn handle_socket(ws: WebSocket, mut rx: broadcast::Receiver<WorldSnapshot>) {
    let (mut user_ws_tx, mut user_ws_rx) = ws.split();
    tokio::task::spawn(fut);
    let fut = async move {
        while let Some(result) = user_ws_rx.next().await {
            let msg = match result {
                Ok(msg) => msg,
                Err(e) => {
                    eprintln!("websocket error({e})");
                    break;
                }
            };
            //i(my_id, msg).await;
        }

        //user_disconnected(my_id).await;
    };

    let send_snapshot = async move {
        let snapshot = rx.recv().await.expect("Channel closed");
        let msg = serde_json::to_string(&snapshot).expect("Failed to serialize snapshot");
        user_ws_tx.send(msg.into())
    };

    tokio::task::spawn(select! {
        _ = fut,
        _ = send_snasphot,
    });
}

#[handler]
async fn user_connected(&self, req: &mut Request, res: &mut Response) -> Result<(), StatusError> {
    WebSocketUpgrade::new()
        .upgrade(req, res, handle_socket)
        .await
}

impl AquariumServer {
    pub async fn start() {
        let router = Router::new()
            .with_state()
            .push(Router::with_path("ws").goal(user_connected));
        let acceptor = TcpListener::new("0.0.0.0:8698").bind().await;
        Server::new(acceptor).serve(router).await;
    }
}

use crabe_framework::data::world::WorldSnapshot;
use crabe_framework::runnable::{AsyncRunnable, CancellationToken, ThreadError};
use flume::Receiver;
use futures_util::{SinkExt, StreamExt};
use salvo::Router;
use salvo::conn::Acceptor;
use salvo::conn::tcp::TcpAcceptor;
use salvo::prelude::*;
use salvo::websocket::{Message, WebSocket};
use salvo::{Server, conn::quinn::QuinnAcceptor};
use serde::Serialize;
use std::time::Duration;
use tokio::select;
use tokio::sync::broadcast::Sender;
use tokio::sync::{broadcast, mpsc};
const SHUTDOWN_TIMEOUT: Duration = Duration::from_millis(200);
const BROADCAST_CAPACITY: usize = 100;
#[derive(Serialize)]
pub enum ViewerMessage {
    Snapshot(WorldSnapshot),
}

#[derive(Clone)]
pub struct AppState {
    pub broadcast_tx: broadcast::Sender<WorldSnapshot>,
}

impl AppState {
    pub fn new(tx: broadcast::Sender<WorldSnapshot>) -> Self {
        Self { broadcast_tx: tx }
    }
}
async fn handle_socket(ws: WebSocket, mut rx: broadcast::Receiver<WorldSnapshot>) {
    let (mut user_ws_tx, mut user_ws_rx) = ws.split();
    let fut = async move {
        loop {
            select! {
                // Receiving messages from the websocket
                msg = user_ws_rx.next() => {
                    match msg {
                        Some(Ok(msg)) => {
                            // Handle the incoming message
                            // i(my_id, msg).await;
                        }
                        Some(Err(e)) => {
                            eprintln!("websocket error({e})");
                            break;
                        }

                        _ => {}
                    }
                }

                // Receiving snapshots to send
                snapshot = rx.recv() => {
                    match snapshot {
                        Ok(snapshot) => {
                            let msg = serde_json::to_string(&snapshot)
                                .expect("Failed to serialize snapshot");
                            if let Err(e) = user_ws_tx.send(Message::text(msg)).await {
                                eprintln!("Error sending message: {e}");
                                break;
                            }
                        }
                        Err(_) => {
                            // Snapshot channel closed
                            break;
                        }
                    }
                }
            }
        }

        //user_disconnected(my_id).await;
    };
    tokio::task::spawn(fut);
}

#[handler]
async fn user_connected(
    &self,
    req: &mut Request,
    res: &mut Response,
    depot: &mut Depot,
) -> Result<(), StatusError> {
    let state = depot.obtain::<AppState>().expect("Client state undefined");
    let rx = state.broadcast_tx.subscribe();
    WebSocketUpgrade::new()
        .upgrade(req, res, move |ws| handle_socket(ws, rx))
        .await
}

pub struct AquariumServer {
    snapshot_rx: Receiver<WorldSnapshot>,
    broadcast_tx: broadcast::Sender<WorldSnapshot>,
    router: Router,
    acceptor: TcpAcceptor,
}

impl AquariumServer {
    pub fn new(listener: tokio::net::TcpListener, snapshot_rx: Receiver<WorldSnapshot>) -> Self {
        let acceptor = listener.try_into().expect("Error converting TCP Listener");
        let (broadcast_tx, _broadcast_rx) = broadcast::channel::<WorldSnapshot>(BROADCAST_CAPACITY);
        let state = AppState::new(broadcast_tx.clone());

        let router = Router::new()
            .hoop(affix_state::inject(state))
            .push(Router::with_path("ws").goal(user_connected));
        Self {
            broadcast_tx,
            snapshot_rx,
            router,
            acceptor,
        }
    }
}

impl AsyncRunnable for AquariumServer {
    fn run(
        self,
        cancel: CancellationToken,
    ) -> impl Future<Output = Result<(), ThreadError>> + Send {
        async move {
            let server = Server::new(self.acceptor);
            let rx = self.snapshot_rx.clone();
            let broadcast_tx = self.broadcast_tx.clone();
            tokio::spawn(async move {
                while let Ok(update) = rx.recv_async().await {
                    let _ = broadcast_tx.send(update);
                }
            });

            let handle = server.handle();
            select! {
                _ = server.serve(self.router) => {}
                _ = cancel.cancelled() => {
                    handle.stop_graceful(SHUTDOWN_TIMEOUT);
                }
            }
            Ok(())
        }
    }
}

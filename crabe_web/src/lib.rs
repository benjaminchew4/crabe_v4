use salvo::{Server, conn::quinn::QuinnAcceptor};

struct AquariumServer {}

impl AquariumServer {
    pub async fn start() {
        let cert = include_bytes!("../certs/cert.pem").to_vec();
        let key = include_bytes!("../certs/key.pem").to_vec();

        let router = Router::new().push(Router::with_path("world").goal(connect));

        let config = RustlsConfig::new(Keycert::new().cert(cert.as_slice()).key(key.as_slice()));

        let listener = TcpListener::new(("0.0.0.0", 8698)).rustls(config.clone());
        let acceptor = QuinnListener::new(config, ("0.0.0.0", 8698))
            .join(listener)
            .bind()
            .await;

        Server::new(acceptor).serve(router).await;
    }
}

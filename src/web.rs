use std::sync::Arc;

use anyhow::Result;
use salvo::prelude::*;

use crate::bridge::BridgeCore;
use crate::config::Config;
use crate::db::DatabaseManager;
use crate::matrix::MatrixAppservice;

pub struct WebServer {
    config: Arc<Config>,
    matrix_client: Arc<MatrixAppservice>,
    db_manager: Arc<DatabaseManager>,
    bridge: Arc<BridgeCore>,
}

impl WebServer {
    pub async fn new(
        config: Arc<Config>,
        matrix_client: Arc<MatrixAppservice>,
        db_manager: Arc<DatabaseManager>,
        bridge: Arc<BridgeCore>,
    ) -> Result<Self> {
        Ok(Self {
            config,
            matrix_client,
            db_manager,
            bridge,
        })
    }

    pub async fn start(&self) -> Result<()> {
        let router = Router::new()
            .push(Router::with_path("health").get(health))
            .push(Router::with_path("status").get(status));

        let addr = format!("{}:{}", self.config.bridge.bind_address, self.config.bridge.port);
        
        let acceptor = TcpListener::new(&addr).bind().await;
        Server::new(acceptor).serve(router).await;

        Ok(())
    }
}

#[handler]
async fn health() -> &'static str {
    "OK"
}

#[handler]
async fn status() -> &'static str {
    "Running"
}

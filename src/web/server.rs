use std::sync::Arc;

use anyhow::Result;
use salvo::prelude::*;
use tracing::info;

use crate::bridge::BridgeCore;
use crate::config::Config;
use crate::db::DatabaseManager;
use crate::matrix::MatrixAppservice;

use super::appservice::AppServiceHandler;
use super::health::HealthHandler;
use super::metrics::MetricsHandler;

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
        let health_handler = HealthHandler::new(self.bridge.clone());
        let metrics_handler = MetricsHandler::new();
        let appservice_handler = AppServiceHandler::new(self.bridge.clone());

        let router = Router::new()
            .push(
                Router::with_path("health")
                    .get(health_handler.health_check)
            )
            .push(
                Router::with_path("status")
                    .get(health_handler.status)
            )
            .push(
                Router::with_path("metrics")
                    .get(metrics_handler.metrics)
            )
            .push(
                Router::with_path("_matrix/app/v1")
                    .push(
                        Router::with_path("transactions/<txn_id>")
                            .put(appservice_handler.push_transaction)
                    )
                    .push(
                        Router::with_path("users/<user_id>")
                            .get(appservice_handler.query_user)
                    )
                    .push(
                        Router::with_path("rooms/<room_alias>")
                            .get(appservice_handler.query_room_alias)
                    )
            );

        let addr = format!("{}:{}", self.config.bridge.bind_address, self.config.bridge.port);
        info!("Starting web server on {}", addr);
        
        let acceptor = TcpListener::new(&addr).bind().await;
        Server::new(acceptor).serve(router).await;

        Ok(())
    }
}

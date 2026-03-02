use std::sync::Arc;

use anyhow::Result;

use crate::bridge::BridgeCore;
use crate::config::Config;

pub struct MatrixAppservice {
    config: Arc<Config>,
}

impl MatrixAppservice {
    pub async fn new(config: Arc<Config>) -> Result<Self> {
        Ok(Self { config })
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub async fn set_processor(&self, processor: Arc<MatrixEventProcessor>) {}
}

pub struct MatrixEventHandlerImpl {
    matrix_client: Arc<MatrixAppservice>,
    bridge: Option<Arc<BridgeCore>>,
}

impl MatrixEventHandlerImpl {
    pub fn new(matrix_client: Arc<MatrixAppservice>) -> Self {
        Self {
            matrix_client,
            bridge: None,
        }
    }

    pub fn set_bridge(&mut self, bridge: Arc<BridgeCore>) {
        self.bridge = Some(bridge);
    }
}

pub struct MatrixEventProcessor {
    age_limit_ms: u64,
}

impl MatrixEventProcessor {
    pub fn with_age_limit(handler: Arc<MatrixEventHandlerImpl>, age_limit_ms: u64) -> Self {
        Self { age_limit_ms }
    }
}

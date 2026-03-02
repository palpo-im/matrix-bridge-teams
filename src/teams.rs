use std::sync::Arc;
use tokio::sync::RwLock;

use anyhow::Result;

use crate::bridge::BridgeCore;
use crate::config::Config;

pub struct TeamsClient {
    config: Arc<Config>,
    bridge: Arc<RwLock<Option<Arc<BridgeCore>>>>,
}

impl TeamsClient {
    pub async fn new(config: Arc<Config>) -> Result<Self> {
        Ok(Self {
            config,
            bridge: Arc::new(RwLock::new(None)),
        })
    }

    pub async fn set_bridge(&self, bridge: Arc<BridgeCore>) {
        let mut b = self.bridge.write().await;
        *b = Some(bridge);
    }

    pub async fn stop(&self) -> Result<()> {
        Ok(())
    }
}

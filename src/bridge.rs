use std::sync::Arc;

use anyhow::Result;

use crate::db::DatabaseManager;
use crate::matrix::MatrixAppservice;
use crate::teams::TeamsClient;

pub struct BridgeCore {
    matrix_client: Arc<MatrixAppservice>,
    teams_client: Arc<TeamsClient>,
    db_manager: Arc<DatabaseManager>,
}

impl BridgeCore {
    pub fn new(
        matrix_client: Arc<MatrixAppservice>,
        teams_client: Arc<TeamsClient>,
        db_manager: Arc<DatabaseManager>,
    ) -> Self {
        Self {
            matrix_client,
            teams_client,
            db_manager,
        }
    }

    pub async fn start(&self) -> Result<()> {
        Ok(())
    }
}

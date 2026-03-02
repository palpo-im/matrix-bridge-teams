#[cfg(feature = "sqlite")]
pub mod sqlite {
    use anyhow::Result;
    use async_trait::async_trait;

    use crate::config::DatabaseConfig;
    use crate::db::{DatabaseBackendTrait, DatabaseError, MessageMapping, RoomMapping, UserMapping};

    pub struct SqliteBackend {
        // pool: diesel::r2d2::Pool<...>
    }

    impl SqliteBackend {
        pub async fn new(url: &str) -> Result<Self> {
            Ok(Self {})
        }
    }

    #[async_trait]
    impl DatabaseBackendTrait for SqliteBackend {
        async fn migrate(&self) -> Result<()> {
            Ok(())
        }

        async fn get_room_mapping(&self, channel_id: &str) -> Result<Option<RoomMapping>> {
            Ok(None)
        }

        async fn create_room_mapping(&self, mapping: &RoomMapping) -> Result<()> {
            Ok(())
        }

        async fn get_user_mapping(&self, teams_user_id: &str) -> Result<Option<UserMapping>> {
            Ok(None)
        }

        async fn create_user_mapping(&self, mapping: &UserMapping) -> Result<()> {
            Ok(())
        }

        async fn get_message_mapping(&self, teams_message_id: &str) -> Result<Option<MessageMapping>> {
            Ok(None)
        }

        async fn create_message_mapping(&self, mapping: &MessageMapping) -> Result<()> {
            Ok(())
        }
    }
}

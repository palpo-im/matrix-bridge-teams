use anyhow::Result;

pub struct AttachmentHandler;

impl AttachmentHandler {
    pub fn new() -> Self {
        Self
    }

    pub async fn download_teams_attachment(&self, url: &str) -> Result<Vec<u8>> {
        Ok(vec![])
    }

    pub async fn upload_to_matrix(&self, data: &[u8], content_type: &str) -> Result<String> {
        Ok(format!("mxc://localhost/{}", uuid::Uuid::new_v4()))
    }

    pub async fn download_matrix_media(&self, mxc_url: &str) -> Result<Vec<u8>> {
        Ok(vec![])
    }

    pub async fn upload_to_teams(&self, data: &[u8], filename: &str) -> Result<String> {
        Ok(format!("https://teams.microsoft.com/{}", uuid::Uuid::new_v4()))
    }
}

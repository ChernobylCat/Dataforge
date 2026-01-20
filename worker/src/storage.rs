use anyhow::Result;

#[derive(Debug, Clone)]
pub struct StorageClient;

impl StorageClient {
    pub async fn download(&self, key: &str) -> Result<Vec<u8>> {
        // Download from S3/MinIO
        Ok(vec![])
    }

    pub async fn upload(&self, key: &str, data: &[u8]) -> Result<()> {
        // Upload to S3/MinIO
        Ok(())
    }
}

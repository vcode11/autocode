use anyhow::Result;

#[async_trait::async_trait]
pub trait Provider: Sized {
    fn new_from_env() -> Result<Self>;
    async fn send_message(&self, message: &str) -> Result<String>;
}
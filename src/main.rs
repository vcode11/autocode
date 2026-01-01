use anyhow::Result;
use autocode::providers::{Provider, AnthropicProvider};

#[tokio::main]
async fn main() -> Result<()> {
    let anthropic_client = AnthropicProvider::new_from_env()?;

    let response = anthropic_client.send_message("Hello, world!").await?;
    println!("{}", response);

    Ok(())
}

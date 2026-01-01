use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};

use super::providers::Provider;

const ANTHROPIC_API_URL: &str = "https://api.anthropic.com/v1/messages";

#[derive(Serialize)]
struct Message {
    role: &'static str,
    content: String,
}

#[derive(Serialize)]
struct Request {
    model: &'static str,
    max_tokens: u32,
    messages: Vec<Message>,
}

#[derive(Deserialize)]
struct Response {
    content: Vec<ContentBlock>,
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum ContentBlock {
    #[serde(rename = "text")]
    Text { text: String },
}

pub struct AnthropicProvider {
    client: Client,
    api_key: String,
}

#[async_trait::async_trait]
impl Provider for AnthropicProvider {
    fn new_from_env() -> Result<Self> {
        let api_key = std::env::var("ANTHROPIC_API_KEY").context("Couldn't find the ANTHROPIC_API_KEY")?;
        Ok(Self {
            client: Client::new(),
            api_key,
        })
    }

    async fn send_message(&self, message: &str) -> Result<String> {
        let request = Request {
            model: "claude-sonnet-4-20250514",
            max_tokens: 1024,
            messages: vec![Message {
                role: "user",
                content: message.to_string(),
            }],
        };

        let res = self
            .client
            .post(ANTHROPIC_API_URL)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&request)
            .send()
            .await?;

        if !res.status().is_success() {
            let body = res.text().await?;
            anyhow::bail!("API error: {}", body);
        }

        let response = res.json::<Response>().await?;

        match response.content.first() {
            Some(ContentBlock::Text { text }) => Ok(text.trim().to_string()),
            None => anyhow::bail!("No text response received"),
        }
    }
}

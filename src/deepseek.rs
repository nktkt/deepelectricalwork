//! DeepSeek streaming chat client (OpenAI-compatible /chat/completions).

use anyhow::{anyhow, Context, Result};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::sync::mpsc;

const ENDPOINT: &str = "https://api.deepseek.com/chat/completions";

#[derive(Clone, Debug, Serialize)]
pub struct Msg {
    pub role: String,
    pub content: String,
}

impl Msg {
    pub fn system<S: Into<String>>(s: S) -> Self {
        Self { role: "system".into(), content: s.into() }
    }
    pub fn user<S: Into<String>>(s: S) -> Self {
        Self { role: "user".into(), content: s.into() }
    }
    pub fn assistant<S: Into<String>>(s: S) -> Self {
        Self { role: "assistant".into(), content: s.into() }
    }
}

#[derive(Debug)]
pub enum StreamEv {
    Token(String),
    Thinking,
    Done,
    Error(String),
}

#[derive(Clone)]
pub struct DeepSeek {
    http: reqwest::Client,
    api_key: String,
    pub model: String,
}

#[derive(Serialize)]
struct Req<'a> {
    model: &'a str,
    messages: &'a [Msg],
    stream: bool,
    temperature: f32,
}

#[derive(Deserialize)]
struct Frame {
    #[serde(default)]
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    #[serde(default)]
    delta: D,
}

#[derive(Default, Deserialize)]
struct D {
    #[serde(default)]
    content: Option<String>,
    #[serde(default)]
    reasoning_content: Option<String>,
}

impl DeepSeek {
    pub fn new(api_key: String, model: String) -> Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent("deepelectricalwork/0.1")
            .timeout(Duration::from_secs(600))
            .build()?;
        Ok(Self { http, api_key, model })
    }

    /// Spawn a background task that streams tokens into `tx`.
    pub fn spawn_stream(&self, msgs: Vec<Msg>, tx: mpsc::Sender<StreamEv>) {
        let me = self.clone();
        tokio::spawn(async move {
            match me.run(&msgs, &tx).await {
                Ok(()) => {
                    let _ = tx.send(StreamEv::Done).await;
                }
                Err(e) => {
                    let _ = tx.send(StreamEv::Error(format!("{e:#}"))).await;
                }
            }
        });
    }

    async fn run(&self, msgs: &[Msg], tx: &mpsc::Sender<StreamEv>) -> Result<()> {
        let req = Req { model: &self.model, messages: msgs, stream: true, temperature: 0.2 };
        let resp = self
            .http
            .post(ENDPOINT)
            .bearer_auth(&self.api_key)
            .json(&req)
            .send()
            .await
            .context("DeepSeek request")?;

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(anyhow!("DeepSeek HTTP {status}: {body}"));
        }

        let mut stream = resp.bytes_stream();
        let mut pending = String::new();

        while let Some(chunk) = stream.next().await {
            let bytes = chunk.context("read chunk")?;
            pending.push_str(&String::from_utf8_lossy(&bytes));

            while let Some(nl) = pending.find('\n') {
                let raw_line: String = pending.drain(..=nl).collect();
                let line = raw_line.trim_end_matches(['\n', '\r']).trim();
                if line.is_empty() || line.starts_with(':') {
                    continue;
                }
                let Some(payload) = line.strip_prefix("data:") else { continue };
                let payload = payload.trim();
                if payload == "[DONE]" {
                    return Ok(());
                }
                if let Ok(f) = serde_json::from_str::<Frame>(payload) {
                    if let Some(delta) = f.choices.into_iter().next().map(|c| c.delta) {
                        if let Some(token) = delta.content {
                            if !token.is_empty() && tx.send(StreamEv::Token(token)).await.is_err() {
                                return Ok(());
                            }
                        } else if delta
                            .reasoning_content
                            .as_deref()
                            .map(|s| !s.is_empty())
                            .unwrap_or(false)
                        {
                            // Reasoning tokens — only signal "still thinking"; don't dump them.
                            if tx.send(StreamEv::Thinking).await.is_err() {
                                return Ok(());
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

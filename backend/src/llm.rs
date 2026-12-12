use async_trait::async_trait;
use base64::Engine;
use serde_json::{json, Value};

use crate::enhance::CompletionClient;

pub struct OpenAiClient {
    pub http: reqwest::Client,
    pub api_key: String,
    pub base_url: String,
    pub model: String,
}

#[async_trait]
impl CompletionClient for OpenAiClient {
    async fn complete_json(&self, system: &str, user: &str) -> Result<String, String> {
        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));
        let response = self
            .http
            .post(url)
            .bearer_auth(&self.api_key)
            .json(&json!({
                "model": self.model,
                "temperature": 0.7,
                "messages": [
                    {"role": "system", "content": system},
                    {"role": "user", "content": user}
                ]
            }))
            .send()
            .await
            .map_err(|err| err.to_string())?;
        let status = response.status();
        let body = response.text().await.map_err(|err| err.to_string())?;
        if !status.is_success() {
            return Err(format!(
                "language model returned {status}: {}",
                clip(&body, 240)
            ));
        }
        let value: Value = serde_json::from_str(&body).map_err(|err| err.to_string())?;
        value["choices"][0]["message"]["content"]
            .as_str()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_string)
            .ok_or_else(|| "language model returned an empty completion".into())
    }
}

pub async fn generate_background(
    http: &reqwest::Client,
    api_key: &str,
    base_url: &str,
    model: &str,
    prompt: &str,
) -> Result<image::DynamicImage, String> {
    let url = format!("{}/images/generations", base_url.trim_end_matches('/'));
    let response = http
        .post(url)
        .bearer_auth(api_key)
        .json(&json!({
            "model": model,
            "prompt": prompt,
            "n": 1,
            "size": "1792x1024",
            "response_format": "b64_json"
        }))
        .send()
        .await
        .map_err(|err| err.to_string())?;
    let status = response.status();
    let body = response.text().await.map_err(|err| err.to_string())?;
    if !status.is_success() {
        return Err(format!(
            "image model returned {status}: {}",
            clip(&body, 240)
        ));
    }
    let value: Value = serde_json::from_str(&body).map_err(|err| err.to_string())?;
    let item = value
        .get("data")
        .and_then(|data| data.as_array())
        .and_then(|items| items.first())
        .ok_or_else(|| "image model returned no data".to_string())?;
    let bytes = if let Some(encoded) = item.get("b64_json").and_then(|v| v.as_str()) {
        base64::engine::general_purpose::STANDARD
            .decode(encoded.trim())
            .map_err(|err| err.to_string())?
    } else if let Some(image_url) = item.get("url").and_then(|v| v.as_str()) {
        let downloaded = http
            .get(image_url)
            .send()
            .await
            .map_err(|err| err.to_string())?;
        if !downloaded.status().is_success() {
            return Err(format!("image download returned {}", downloaded.status()));
        }
        downloaded
            .bytes()
            .await
            .map_err(|err| err.to_string())?
            .to_vec()
    } else {
        return Err("image model returned neither b64_json nor url".into());
    };
    image::load_from_memory(&bytes).map_err(|err| err.to_string())
}

pub fn image_prompt(title: &str, extra: Option<&str>) -> String {
    let extra = extra.unwrap_or("").trim();
    format!(
        "Editorial blog cover background with no text, no letters, no logo, and no watermark. \
Subject inspired by: {title}. {extra} \
High-end magazine photography or painterly color, 16:9, generous negative space on the left for typography."
    )
}

fn clip(value: &str, max: usize) -> String {
    value.chars().take(max).collect()
}

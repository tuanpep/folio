//! Social delivery extension point.
//!
//! The queue, retries, and admin API are platform-agnostic. Add X, LinkedIn,
//! or Threads by implementing [`SocialPublisher`] and registering it in
//! [`PublisherSet::from_config`]. Facebook is the built-in publisher.

mod facebook;

pub use facebook::FacebookPagePublisher;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use serde_json::Value;

use crate::config::AppConfig;

#[derive(Debug, Clone)]
pub struct PublishRequest {
    pub message: String,
    pub link: Option<String>,
    pub image_path: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct PublishOutcome {
    pub mode: PublishMode,
    pub external_id: Option<String>,
    pub payload: Value,
    pub response_body: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishMode {
    Live,
    DryRun,
}

impl PublishMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::DryRun => "dry_run",
        }
    }
}

#[derive(Debug)]
pub enum PublishError {
    Invalid {
        message: String,
        payload: Option<Value>,
    },
    Transient {
        message: String,
        payload: Option<Value>,
        response_body: Option<String>,
    },
}

impl std::fmt::Display for PublishError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid { message, .. } | Self::Transient { message, .. } => f.write_str(message),
        }
    }
}

impl std::error::Error for PublishError {}

impl PublishError {
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid {
            message: message.into(),
            payload: None,
        }
    }

    pub fn message(&self) -> &str {
        match self {
            Self::Invalid { message, .. } | Self::Transient { message, .. } => message,
        }
    }

    pub fn payload(&self) -> Option<&Value> {
        match self {
            Self::Invalid { payload, .. } => payload.as_ref(),
            Self::Transient { payload, .. } => payload.as_ref(),
        }
    }

    pub fn response_body(&self) -> Option<&str> {
        match self {
            Self::Transient { response_body, .. } => response_body.as_deref(),
            Self::Invalid { .. } => None,
        }
    }

    pub fn retryable(&self) -> bool {
        matches!(self, Self::Transient { .. })
    }
}

#[async_trait]
pub trait SocialPublisher: Send + Sync {
    fn platform(&self) -> &'static str;
    async fn publish(&self, request: PublishRequest) -> Result<PublishOutcome, PublishError>;
}

#[derive(Clone)]
pub struct PublisherSet {
    inner: Arc<HashMap<String, Arc<dyn SocialPublisher>>>,
}

impl PublisherSet {
    pub fn new(publishers: Vec<Arc<dyn SocialPublisher>>) -> Self {
        let mut inner = HashMap::new();
        for publisher in publishers {
            inner.insert(publisher.platform().to_string(), publisher);
        }
        Self {
            inner: Arc::new(inner),
        }
    }

    pub fn from_config(config: &AppConfig, http: reqwest::Client) -> Self {
        let facebook = Arc::new(FacebookPagePublisher::from_config(config, http));
        Self::new(vec![facebook])
    }

    pub fn get(&self, platform: &str) -> Option<Arc<dyn SocialPublisher>> {
        self.inner.get(platform).cloned()
    }
}

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize)]
pub struct Post {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub slug: String,
    pub body_markdown: String,
    pub excerpt: String,
    pub cover_image_url: Option<String>,
    pub tags: Vec<String>,
    pub status: String,
    pub theme: String,
    pub social_copy: Option<String>,
    pub published_at: Option<String>,
    pub scheduled_at: Option<String>,
    pub reading_time_minutes: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdminPost {
    #[serde(flatten)]
    pub post: Post,
    pub social: Option<SocialDelivery>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SocialDelivery {
    pub id: String,
    pub post_id: String,
    pub post_title: String,
    pub post_slug: String,
    pub platform: String,
    pub copy: String,
    pub image_url: Option<String>,
    pub canonical_url: Option<String>,
    pub status: String,
    pub external_post_id: Option<String>,
    pub scheduled_at: Option<String>,
    pub published_at: Option<String>,
    pub last_error: Option<String>,
    pub attempt_count: i64,
    pub next_attempt_at: Option<String>,
    pub payload: Option<Value>,
    pub created_at: String,
    pub updated_at: String,
    pub attempts: Vec<DeliveryAttempt>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeliveryAttempt {
    pub id: String,
    pub social_post_id: String,
    pub attempted_at: String,
    pub mode: String,
    pub success: bool,
    pub request_payload: Option<Value>,
    pub response_body: Option<String>,
    pub error: Option<String>,
    pub external_post_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreatePost {
    pub title: String,
    pub subtitle: Option<String>,
    pub body_markdown: String,
    pub tags: Option<Vec<String>>,
    pub theme: Option<String>,
    pub excerpt: Option<String>,
    pub cover_image_url: Option<String>,
    pub slug: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdatePost {
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub body_markdown: Option<String>,
    pub tags: Option<Vec<String>>,
    pub theme: Option<String>,
    pub excerpt: Option<String>,
    pub cover_image_url: Option<String>,
    pub social_copy: Option<String>,
    pub slug: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PublishBody {
    pub when: String,
    pub scheduled_at: Option<String>,
    pub social_copy: Option<String>,
    #[serde(default = "default_true")]
    pub publish_to_facebook: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
pub struct EnhanceBody {
    pub title: String,
    pub subtitle: Option<String>,
    pub body_markdown: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub canonical_url: String,
}

#[derive(Debug, Deserialize)]
pub struct CoverBody {
    pub title: String,
    pub subtitle: Option<String>,
    pub tag: Option<String>,
    pub theme: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AiImageBody {
    pub title: String,
    pub subtitle: Option<String>,
    pub tag: Option<String>,
    pub theme: Option<String>,
    pub prompt: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub ok: bool,
    pub facebook_mode: &'static str,
    pub ai_configured: bool,
    pub site_name: String,
    pub site_url: String,
}

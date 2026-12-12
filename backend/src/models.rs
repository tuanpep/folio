use serde::{Deserialize, Serialize};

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
    /// Kept so updates can write the legacy column back unchanged.
    #[serde(skip)]
    pub social_copy: Option<String>,
    pub published_at: Option<String>,
    pub scheduled_at: Option<String>,
    pub reading_time_minutes: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TagCount {
    pub name: String,
    pub count: i64,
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
    pub slug: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct BotCreatePost {
    pub title: String,
    pub slug: Option<String>,
    pub subtitle: Option<String>,
    pub excerpt: Option<String>,
    pub body_markdown: Option<String>,
    pub tags: Option<Vec<String>>,
    pub status: Option<String>,
    pub cover_image_url: Option<String>,
    #[serde(default)]
    pub auto_cover: bool,
    pub theme: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct BotUpdatePost {
    pub title: Option<String>,
    pub slug: Option<String>,
    pub subtitle: Option<String>,
    pub excerpt: Option<String>,
    pub body_markdown: Option<String>,
    pub tags: Option<Vec<String>>,
    pub status: Option<String>,
    pub cover_image_url: Option<String>,
    #[serde(default)]
    pub auto_cover: bool,
    pub theme: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CoverBody {
    pub title: String,
    pub subtitle: Option<String>,
    pub tag: Option<String>,
    pub tags: Option<Vec<String>>,
    pub theme: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct BotListQuery {
    pub status: Option<String>,
    pub tag: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub ok: bool,
    pub site_name: String,
    pub site_url: String,
}

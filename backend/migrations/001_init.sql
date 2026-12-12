CREATE TABLE posts (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    subtitle TEXT,
    slug TEXT NOT NULL UNIQUE,
    body_markdown TEXT NOT NULL,
    excerpt TEXT NOT NULL,
    cover_image_url TEXT,
    tags TEXT NOT NULL,
    status TEXT NOT NULL,
    theme TEXT NOT NULL,
    social_copy TEXT,
    published_at TEXT,
    scheduled_at TEXT,
    reading_time_minutes INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_posts_status_published ON posts (status, published_at);
CREATE INDEX idx_posts_updated ON posts (updated_at);

CREATE TABLE social_posts (
    id TEXT PRIMARY KEY,
    post_id TEXT NOT NULL REFERENCES posts (id) ON DELETE CASCADE,
    platform TEXT NOT NULL,
    copy TEXT NOT NULL,
    image_url TEXT,
    canonical_url TEXT,
    status TEXT NOT NULL,
    external_post_id TEXT,
    scheduled_at TEXT,
    published_at TEXT,
    last_error TEXT,
    attempt_count INTEGER NOT NULL DEFAULT 0,
    next_attempt_at TEXT,
    payload_json TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    UNIQUE (post_id, platform)
);

CREATE INDEX idx_social_due ON social_posts (status, scheduled_at, next_attempt_at);

CREATE TABLE delivery_attempts (
    id TEXT PRIMARY KEY,
    social_post_id TEXT NOT NULL REFERENCES social_posts (id) ON DELETE CASCADE,
    attempted_at TEXT NOT NULL,
    mode TEXT NOT NULL,
    success INTEGER NOT NULL,
    request_payload TEXT,
    response_body TEXT,
    error TEXT,
    external_post_id TEXT
);

CREATE INDEX idx_attempts_social ON delivery_attempts (social_post_id, attempted_at);

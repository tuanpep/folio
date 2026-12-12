use std::time::Duration;

use crate::clock::{iso, now_iso};
use crate::db::{self, DeliveryWrite};
use crate::error::AppError;
use crate::media;
use crate::models::SocialDelivery;
use crate::publisher::{PublishMode, PublishRequest};
use crate::state::AppState;
use chrono::{Duration as ChronoDuration, Utc};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TickStats {
    pub posts_published: u32,
    pub social_succeeded: u32,
    pub social_failed: u32,
    pub social_requeued: u32,
}

pub fn backoff_delay(attempt: u32, base: Duration, cap: Duration) -> Duration {
    let shift = attempt.saturating_sub(1).min(8);
    let millis = base.as_millis().saturating_mul(1u128 << shift);
    let capped = millis.min(cap.as_millis());
    Duration::from_millis(capped as u64)
}

pub async fn run(state: AppState) {
    loop {
        if let Err(err) = process_due(&state).await {
            tracing::error!(error = %err, "social worker tick failed");
        }
        tokio::time::sleep(state.config.worker_interval).await;
    }
}

pub async fn process_due(state: &AppState) -> Result<TickStats, AppError> {
    let cutoff = iso(Utc::now() - ChronoDuration::seconds(120));
    db::release_stuck(&state.db, &cutoff).await?;
    let now = now_iso();
    let posts_published = db::publish_due_posts(&state.db, &now).await?;
    let ids = db::due_social_ids(&state.db, &now).await?;
    let mut stats = TickStats {
        posts_published,
        ..TickStats::default()
    };
    for id in ids {
        match process_social_now(state, &id).await {
            Ok(delivery) => match delivery.status.as_str() {
                "published" | "dry_run" => stats.social_succeeded += 1,
                "queued" => stats.social_requeued += 1,
                "failed" => stats.social_failed += 1,
                _ => {}
            },
            Err(err) => {
                tracing::error!(social_id = %id, error = %err, "social delivery failed to record");
                stats.social_failed += 1;
            }
        }
    }
    Ok(stats)
}

pub async fn process_social_now(state: &AppState, id: &str) -> Result<SocialDelivery, AppError> {
    let now = now_iso();
    if !db::claim_social(&state.db, id, &now).await? {
        return db::get_social(&state.db, id)
            .await?
            .ok_or(AppError::NotFound);
    }
    let delivery = db::get_social(&state.db, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let publisher = state.publishers.get(&delivery.platform).ok_or_else(|| {
        AppError::internal(format!("no publisher registered for {}", delivery.platform))
    })?;

    let image_path = match delivery.image_url.as_deref() {
        Some(url) => Some(media::resolve_media_file(&state.config.media_dir, url)?),
        None => None,
    };
    let request = PublishRequest {
        message: delivery.copy.clone(),
        link: delivery.canonical_url.clone(),
        image_path,
    };

    match publisher.publish(request).await {
        Ok(outcome) => {
            let status = match outcome.mode {
                PublishMode::Live => "published",
                PublishMode::DryRun => "dry_run",
            };
            let payload = serde_json::to_string(&outcome.payload).ok();
            db::finish_attempt(
                &state.db,
                id,
                DeliveryWrite {
                    status: status.into(),
                    external_id: outcome.external_id,
                    payload_json: payload,
                    last_error: None,
                    next_attempt_at: None,
                    published_at: Some(now_iso()),
                    mode: outcome.mode.as_str().into(),
                    success: true,
                    response_body: outcome.response_body,
                },
            )
            .await?;
        }
        Err(err) => {
            let attempt_count = delivery.attempt_count + 1;
            let retry =
                err.retryable() && (attempt_count as u32) < state.config.worker_max_attempts;
            let next_attempt_at = if retry {
                let delay = backoff_delay(
                    attempt_count as u32,
                    state.config.worker_backoff_base,
                    state.config.worker_backoff_cap,
                );
                let delay =
                    ChronoDuration::from_std(delay).unwrap_or_else(|_| ChronoDuration::seconds(30));
                Some(iso(Utc::now() + delay))
            } else {
                None
            };
            let payload = err
                .payload()
                .and_then(|value| serde_json::to_string(value).ok());
            db::finish_attempt(
                &state.db,
                id,
                DeliveryWrite {
                    status: if retry { "queued" } else { "failed" }.into(),
                    external_id: None,
                    payload_json: payload,
                    last_error: Some(err.message().to_string()),
                    next_attempt_at,
                    published_at: None,
                    mode: "live".into(),
                    success: false,
                    response_body: err.response_body().map(str::to_string),
                },
            )
            .await?;
            tracing::warn!(social_id = %id, error = %err, retry, "social publish did not succeed");
        }
    }

    db::get_social(&state.db, id)
        .await?
        .ok_or(AppError::NotFound)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::config::AppConfig;
    use crate::cover::{render_cover_png, CoverOptions, CoverTheme};
    use crate::db::{self, NewPost, QueuedSocial};
    use crate::media;
    use crate::state::AppState;

    #[test]
    fn backoff_doubles_until_the_cap() {
        let base = Duration::from_secs(15);
        let cap = Duration::from_secs(40);
        assert_eq!(backoff_delay(1, base, cap), Duration::from_secs(15));
        assert_eq!(backoff_delay(2, base, cap), Duration::from_secs(30));
        assert_eq!(backoff_delay(3, base, cap), Duration::from_secs(40));
    }

    async fn posted_state(config: AppConfig) -> (AppState, String) {
        let state = AppState::new(config).await.unwrap();
        let png = render_cover_png(&CoverOptions {
            title: "Queued".into(),
            subtitle: None,
            tag: Some("Test".into()),
            theme: CoverTheme::Dusk,
            brand: "Folio".into(),
            background: None,
        })
        .unwrap();
        let cover = media::save_bytes(&state.config.media_dir, &png, "png")
            .await
            .unwrap();
        let post = db::insert_post(
            &state.db,
            NewPost {
                title: "Queued note".into(),
                subtitle: None,
                slug: None,
                body_markdown: "A short note about delivery.".into(),
                excerpt: None,
                cover_image_url: Some(cover.clone()),
                tags: vec!["Rust".into()],
                theme: "dusk".into(),
            },
        )
        .await
        .unwrap();
        db::mark_scheduled(&state.db, &post.id, "2000-01-01T00:00:00Z")
            .await
            .unwrap();
        db::queue_social(
            &state.db,
            QueuedSocial {
                post_id: post.id.clone(),
                copy: "A short note.\n\nKey takeaway: queue it.\n\nhttp://localhost:3000/posts/queued-note".into(),
                image_url: Some(cover),
                canonical_url: "http://localhost:3000/posts/queued-note".into(),
                scheduled_at: Some("2000-01-01T00:00:00Z".into()),
            },
        )
        .await
        .unwrap();
        (state, post.id)
    }

    #[tokio::test]
    async fn due_schedule_publishes_the_post_and_records_a_dry_run() {
        let dir = tempfile::tempdir().unwrap();
        let (state, post_id) = posted_state(AppConfig::test(dir.path())).await;
        let stats = process_due(&state).await.unwrap();
        assert_eq!(stats.posts_published, 1);
        assert_eq!(stats.social_succeeded, 1);
        let post = db::get_post(&state.db, &post_id).await.unwrap().unwrap();
        assert_eq!(post.status, "published");
        let social = db::social_for_post(&state.db, &post_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(social.status, "dry_run");
        assert!(social.payload.unwrap()["url"]
            .as_str()
            .unwrap()
            .contains("/v21.0/"));
        assert_eq!(social.attempts.len(), 1);
        assert!(social.attempts[0].success);
    }

    #[tokio::test]
    async fn unreachable_graph_fails_the_delivery_and_stores_the_error() {
        let dir = tempfile::tempdir().unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        let mut config = AppConfig::test(dir.path());
        config.facebook_page_id = Some("42".into());
        config.facebook_page_access_token = Some("token".into());
        config.facebook_graph_api_base = format!("http://127.0.0.1:{port}");
        config.worker_max_attempts = 1;
        config.http_timeout = Duration::from_secs(2);
        let (state, post_id) = posted_state(config).await;
        let stats = process_due(&state).await.unwrap();
        assert_eq!(stats.social_failed, 1);
        let social = db::social_for_post(&state.db, &post_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(social.status, "failed");
        assert!(social.last_error.unwrap().contains("Graph API"));
        assert_eq!(social.attempts.len(), 1);
        assert!(!social.attempts[0].success);
    }
}

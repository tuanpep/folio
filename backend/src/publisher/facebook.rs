//! Facebook Page publisher for the Meta Graph API.
//!
//! With `FACEBOOK_PAGE_ID` and `FACEBOOK_PAGE_ACCESS_TOKEN`, image posts go to
//! `POST /{version}/{page_id}/photos` and text or link posts go to
//! `POST /{version}/{page_id}/feed`.
//!
//! When either credential is missing, [`FacebookPagePublisher::publish`] does
//! not call the network. It validates the post and returns the exact request
//! that would have been sent, which the worker stores as `dry_run`.

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::config::AppConfig;
use crate::publisher::{
    PublishError, PublishMode, PublishOutcome, PublishRequest, SocialPublisher,
};

const DRY_RUN_REASON: &str = "FACEBOOK_PAGE_ID or FACEBOOK_PAGE_ACCESS_TOKEN is not configured";

pub struct FacebookPagePublisher {
    page_id: Option<String>,
    access_token: Option<String>,
    graph_version: String,
    graph_api_base: String,
    http: reqwest::Client,
}

struct Outbound {
    url: String,
    content_type: &'static str,
    fields: Vec<(String, String)>,
    source: Option<SourceFile>,
}

struct SourceFile {
    filename: String,
    mime: String,
    bytes: Vec<u8>,
}

impl FacebookPagePublisher {
    pub fn from_config(config: &AppConfig, http: reqwest::Client) -> Self {
        Self {
            page_id: blank_to_none(config.facebook_page_id.clone()),
            access_token: blank_to_none(config.facebook_page_access_token.clone()),
            graph_version: config.facebook_graph_version.clone(),
            graph_api_base: config.facebook_graph_api_base.clone(),
            http,
        }
    }

    pub fn configured(&self) -> bool {
        self.page_id.is_some() && self.access_token.is_some()
    }

    fn endpoint(&self, edge: &str) -> String {
        let page = self.page_id.as_deref().unwrap_or("{page_id}");
        format!(
            "{}/{}/{}/{}",
            self.graph_api_base.trim_end_matches('/'),
            self.graph_version.trim_matches('/'),
            page,
            edge
        )
    }

    fn prepare(&self, request: &PublishRequest) -> Result<Outbound, PublishError> {
        let message = request.message.trim();
        if message.is_empty() {
            return Err(PublishError::invalid(
                "social copy is empty; write a caption before publishing",
            ));
        }
        if message.chars().count() > 60_000 {
            return Err(PublishError::invalid(
                "social copy is longer than the Graph API accepts",
            ));
        }
        let link = normalize_link(request.link.as_deref())?;

        if let Some(path) = &request.image_path {
            let bytes = std::fs::read(path).map_err(|_| {
                PublishError::invalid(format!("cover image {} could not be read", path.display()))
            })?;
            if bytes.is_empty() {
                return Err(PublishError::invalid("cover image is empty"));
            }
            if bytes.len() > 8 * 1024 * 1024 {
                return Err(PublishError::invalid("cover image must be 8 MB or smaller"));
            }
            let format = image::guess_format(&bytes)
                .map_err(|_| PublishError::invalid("cover image must be a PNG or JPEG"))?;
            let (mime, ext) = match format {
                image::ImageFormat::Png => ("image/png", "png"),
                image::ImageFormat::Jpeg => ("image/jpeg", "jpg"),
                _ => return Err(PublishError::invalid("cover image must be a PNG or JPEG")),
            };
            let filename = path
                .file_name()
                .and_then(|name| name.to_str())
                .filter(|name| !name.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| format!("cover.{ext}"));
            let mut fields = vec![
                ("caption".into(), message.to_string()),
                ("published".into(), "true".into()),
            ];
            if let Some(token) = &self.access_token {
                fields.push(("access_token".into(), token.clone()));
            }
            return Ok(Outbound {
                url: self.endpoint("photos"),
                content_type: "multipart/form-data",
                fields,
                source: Some(SourceFile {
                    filename,
                    mime: mime.into(),
                    bytes,
                }),
            });
        }

        let mut fields = vec![("message".into(), message.to_string())];
        if let Some(link) = link {
            fields.push(("link".into(), link));
        }
        if let Some(token) = &self.access_token {
            fields.push(("access_token".into(), token.clone()));
        }
        Ok(Outbound {
            url: self.endpoint("feed"),
            content_type: "application/x-www-form-urlencoded",
            fields,
            source: None,
        })
    }
}

#[async_trait]
impl SocialPublisher for FacebookPagePublisher {
    fn platform(&self) -> &'static str {
        "facebook"
    }

    async fn publish(&self, request: PublishRequest) -> Result<PublishOutcome, PublishError> {
        let outbound = self.prepare(&request)?;
        if !self.configured() {
            return Ok(PublishOutcome {
                mode: PublishMode::DryRun,
                external_id: None,
                payload: outbound.payload(true, Some(DRY_RUN_REASON)),
                response_body: None,
            });
        }

        let payload = outbound.payload(false, None);
        let response = match &outbound.source {
            Some(source) => {
                let mut form = reqwest::multipart::Form::new();
                for (key, value) in &outbound.fields {
                    form = form.text(key.clone(), value.clone());
                }
                let part = reqwest::multipart::Part::bytes(source.bytes.clone())
                    .file_name(source.filename.clone())
                    .mime_str(&source.mime)
                    .map_err(|err| PublishError::invalid(err.to_string()))?;
                form = form.part("source", part);
                self.http.post(&outbound.url).multipart(form).send().await
            }
            None => {
                let fields: Vec<(&str, &str)> = outbound
                    .fields
                    .iter()
                    .map(|(key, value)| (key.as_str(), value.as_str()))
                    .collect();
                self.http.post(&outbound.url).form(&fields).send().await
            }
        };

        let response = response.map_err(|err| PublishError::Transient {
            message: format!("Graph API request failed: {err}"),
            payload: Some(payload.clone()),
            response_body: None,
        })?;
        let status = response.status();
        let body = response
            .text()
            .await
            .map_err(|err| PublishError::Transient {
                message: format!("Graph API response could not be read: {err}"),
                payload: Some(payload.clone()),
                response_body: None,
            })?;

        if !status.is_success() {
            let message = graph_error_message(&body)
                .unwrap_or_else(|| format!("Graph API returned {status}"));
            if status.is_server_error() || status.as_u16() == 429 {
                return Err(PublishError::Transient {
                    message,
                    payload: Some(payload),
                    response_body: Some(body),
                });
            }
            return Err(PublishError::Invalid {
                message,
                payload: Some(payload),
            });
        }

        let value: Value = serde_json::from_str(&body).map_err(|err| PublishError::Transient {
            message: format!("Graph API returned invalid JSON: {err}"),
            payload: Some(payload.clone()),
            response_body: Some(body.clone()),
        })?;
        let external_id = value
            .get("post_id")
            .and_then(|id| id.as_str())
            .or_else(|| value.get("id").and_then(|id| id.as_str()))
            .filter(|id| !id.is_empty())
            .map(str::to_string)
            .ok_or_else(|| PublishError::Transient {
                message: "Graph API response did not include a post id".into(),
                payload: Some(payload.clone()),
                response_body: Some(body.clone()),
            })?;

        Ok(PublishOutcome {
            mode: PublishMode::Live,
            external_id: Some(external_id),
            payload,
            response_body: Some(body),
        })
    }
}

impl Outbound {
    fn payload(&self, dry_run: bool, reason: Option<&str>) -> Value {
        let mut fields = serde_json::Map::new();
        for (key, value) in &self.fields {
            if key == "access_token" {
                fields.insert(key.clone(), json!("<redacted>"));
            } else {
                fields.insert(key.clone(), json!(value));
            }
        }
        let mut payload = json!({
            "method": "POST",
            "url": self.url,
            "content_type": self.content_type,
            "fields": fields,
            "dry_run": dry_run,
        });
        if let Some(source) = &self.source {
            payload["source"] = json!({
                "field": "source",
                "filename": source.filename,
                "content_type": source.mime,
                "bytes": source.bytes.len(),
            });
        }
        if let Some(reason) = reason {
            payload["reason"] = json!(reason);
        }
        payload
    }
}

fn blank_to_none(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn normalize_link(link: Option<&str>) -> Result<Option<String>, PublishError> {
    let Some(link) = link.map(str::trim).filter(|link| !link.is_empty()) else {
        return Ok(None);
    };
    if !(link.starts_with("https://") || link.starts_with("http://")) {
        return Err(PublishError::invalid(
            "link must start with http:// or https://",
        ));
    }
    Ok(Some(link.to_string()))
}

fn graph_error_message(body: &str) -> Option<String> {
    let value: Value = serde_json::from_str(body).ok()?;
    value
        .get("error")
        .and_then(|error| error.get("message"))
        .and_then(|message| message.as_str())
        .map(str::trim)
        .filter(|message| !message.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::cover::{render_cover_png, CoverOptions, CoverTheme};

    fn client() -> reqwest::Client {
        reqwest::Client::builder()
            .timeout(Duration::from_millis(400))
            .connect_timeout(Duration::from_millis(200))
            .build()
            .unwrap()
    }

    fn write_cover(dir: &std::path::Path) -> std::path::PathBuf {
        let bytes = render_cover_png(&CoverOptions {
            title: "Dry run".into(),
            subtitle: Some("Record the payload.".into()),
            tag: Some("Test".into()),
            theme: CoverTheme::Ink,
            brand: "Folio".into(),
            background: None,
        })
        .unwrap();
        let path = dir.join("cover.png");
        std::fs::write(&path, bytes).unwrap();
        path
    }

    fn publisher(page_id: Option<&str>, token: Option<&str>) -> FacebookPagePublisher {
        FacebookPagePublisher {
            page_id: page_id.map(str::to_string),
            access_token: token.map(str::to_string),
            graph_version: "v21.0".into(),
            graph_api_base: "https://graph.facebook.com".into(),
            http: client(),
        }
    }

    #[tokio::test]
    async fn dry_run_records_the_photos_request_without_calling_graph() {
        let dir = tempfile::tempdir().unwrap();
        let image = write_cover(dir.path());
        let publisher = publisher(None, None);
        let outcome = publisher
            .publish(PublishRequest {
                message: "New on the blog.\n\nhttp://localhost:3000/posts/dry-run".into(),
                link: Some("http://localhost:3000/posts/dry-run".into()),
                image_path: Some(image),
            })
            .await
            .unwrap();
        assert_eq!(outcome.mode, PublishMode::DryRun);
        assert!(outcome.external_id.is_none());
        assert_eq!(
            outcome.payload["url"],
            "https://graph.facebook.com/v21.0/{page_id}/photos"
        );
        assert_eq!(outcome.payload["method"], "POST");
        assert_eq!(outcome.payload["content_type"], "multipart/form-data");
        assert_eq!(outcome.payload["dry_run"], true);
        assert_eq!(outcome.payload["reason"], DRY_RUN_REASON);
        assert_eq!(
            outcome.payload["fields"]["caption"],
            "New on the blog.\n\nhttp://localhost:3000/posts/dry-run"
        );
        assert_eq!(outcome.payload["fields"]["published"], "true");
        assert!(outcome.payload["fields"].get("access_token").is_none());
        assert_eq!(outcome.payload["source"]["filename"], "cover.png");
        assert_eq!(outcome.payload["source"]["content_type"], "image/png");
        assert!(outcome.payload["source"]["bytes"].as_u64().unwrap() > 1000);
    }

    #[tokio::test]
    async fn dry_run_feed_uses_the_page_id_when_only_the_token_is_missing() {
        let publisher = publisher(Some("998877"), None);
        let outcome = publisher
            .publish(PublishRequest {
                message: "Text only, with the essay linked.".into(),
                link: Some("https://example.com/posts/text".into()),
                image_path: None,
            })
            .await
            .unwrap();
        assert_eq!(
            outcome.payload["url"],
            "https://graph.facebook.com/v21.0/998877/feed"
        );
        assert_eq!(
            outcome.payload["fields"]["message"],
            "Text only, with the essay linked."
        );
        assert_eq!(
            outcome.payload["fields"]["link"],
            "https://example.com/posts/text"
        );
        assert!(outcome.payload.get("source").is_none());
    }

    #[tokio::test]
    async fn empty_copy_and_bad_links_fail_validation() {
        let publisher = publisher(None, None);
        let err = publisher
            .publish(PublishRequest {
                message: "   ".into(),
                link: None,
                image_path: None,
            })
            .await
            .unwrap_err();
        assert!(!err.retryable());
        assert!(err.message().contains("empty"));

        let err = publisher
            .publish(PublishRequest {
                message: "Hello".into(),
                link: Some("notaurl".into()),
                image_path: None,
            })
            .await
            .unwrap_err();
        assert!(err.message().contains("http"));
    }

    #[tokio::test]
    async fn live_photo_upload_posts_to_graph_and_keeps_the_token_out_of_the_payload() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v21.0/12345/photos"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": "photo-1",
                "post_id": "12345_987"
            })))
            .expect(1)
            .mount(&server)
            .await;

        let dir = tempfile::tempdir().unwrap();
        let image = write_cover(dir.path());
        let publisher = FacebookPagePublisher {
            page_id: Some("12345".into()),
            access_token: Some("page-token".into()),
            graph_version: "v21.0".into(),
            graph_api_base: server.uri(),
            http: reqwest::Client::new(),
        };
        let outcome = publisher
            .publish(PublishRequest {
                message: "Ship the photo".into(),
                link: Some("https://example.com/posts/photo".into()),
                image_path: Some(image),
            })
            .await
            .unwrap();
        assert_eq!(outcome.mode, PublishMode::Live);
        assert_eq!(outcome.external_id.as_deref(), Some("12345_987"));
        assert_eq!(outcome.payload["fields"]["access_token"], "<redacted>");
        assert!(outcome.payload["url"]
            .as_str()
            .unwrap()
            .ends_with("/v21.0/12345/photos"));
        let received = server.received_requests().await.unwrap();
        let raw = String::from_utf8_lossy(&received[0].body);
        assert!(raw.contains("page-token"));
        assert!(raw.contains("Ship the photo"));
        server.verify().await;
    }

    #[tokio::test]
    async fn live_feed_post_reads_the_id_and_server_errors_are_retryable() {
        use wiremock::matchers::{body_string_contains, method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v21.0/12345/feed"))
            .and(body_string_contains("HelloFeed"))
            .and(body_string_contains("page-token"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({ "id": "12345_333" })),
            )
            .expect(1)
            .mount(&server)
            .await;

        let publisher = FacebookPagePublisher {
            page_id: Some("12345".into()),
            access_token: Some("page-token".into()),
            graph_version: "v21.0".into(),
            graph_api_base: server.uri(),
            http: reqwest::Client::new(),
        };
        let outcome = publisher
            .publish(PublishRequest {
                message: "HelloFeed".into(),
                link: Some("https://example.com/posts/text".into()),
                image_path: None,
            })
            .await
            .unwrap();
        assert_eq!(outcome.external_id.as_deref(), Some("12345_333"));
        assert_eq!(
            outcome.payload["url"].as_str().unwrap().ends_with("/feed"),
            true
        );

        let failing = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(500).set_body_json(serde_json::json!({
                "error": { "message": "temporary outage" }
            })))
            .mount(&failing)
            .await;
        let publisher = FacebookPagePublisher {
            page_id: Some("12345".into()),
            access_token: Some("page-token".into()),
            graph_version: "v21.0".into(),
            graph_api_base: failing.uri(),
            http: reqwest::Client::new(),
        };
        let err = publisher
            .publish(PublishRequest {
                message: "HelloFeed".into(),
                link: None,
                image_path: None,
            })
            .await
            .unwrap_err();
        assert!(err.retryable());
        assert!(err.message().contains("temporary outage"));
        assert!(err.payload().is_some());
    }
}

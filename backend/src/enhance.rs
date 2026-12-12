//! Turns a blog post into a Facebook-ready caption.
//!
//! When an OpenAI-compatible key is configured, the route passes a completion
//! client. Any failure, or no key at all, uses the deterministic formatter so
//! the editor still produces a hook, short paragraphs, bullets, a takeaway,
//! hashtags, and the canonical URL.

use async_trait::async_trait;
use serde::Serialize;
use serde_json::Value;

use crate::textutil::{plain_text, sentences, truncate_chars};

#[async_trait]
pub trait CompletionClient: Send + Sync {
    async fn complete_json(&self, system: &str, user: &str) -> Result<String, String>;
}

#[derive(Debug, Clone)]
pub struct EnhanceInput {
    pub title: String,
    pub subtitle: Option<String>,
    pub body_markdown: String,
    pub tags: Vec<String>,
    pub canonical_url: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct EnhanceOutput {
    pub hook: String,
    pub paragraphs: Vec<String>,
    pub bullets: Vec<String>,
    pub takeaway: String,
    pub hashtags: Vec<String>,
    pub canonical_url: String,
    pub full_text: String,
    pub source: String,
    pub notice: Option<String>,
}

pub async fn enhance(input: &EnhanceInput, llm: Option<&dyn CompletionClient>) -> EnhanceOutput {
    let fallback = deterministic(input);
    let Some(llm) = llm else {
        return fallback;
    };

    match llm.complete_json(SYSTEM_PROMPT, &user_prompt(input)).await {
        Ok(raw) => match parse_llm(&raw, &input.canonical_url, &input.tags) {
            Some(mut output) => {
                output.full_text = assemble(&output);
                output
            }
            None => {
                let mut output = fallback;
                output.notice = Some(
                    "The language model reply was not usable, so Folio used the built-in formatter."
                        .into(),
                );
                output
            }
        },
        Err(err) => {
            let mut output = fallback;
            output.notice = Some(format!(
                "The language model was unavailable ({err}), so Folio used the built-in formatter."
            ));
            output
        }
    }
}

const SYSTEM_PROMPT: &str = "\
You write Facebook Page posts for a software developer who just published a blog post. \
Return only JSON with keys hook, paragraphs, bullets, takeaway, hashtags. \
hook is one or two sentences, specific, no 'excited to announce'. \
paragraphs is an array of one or two short sentences. \
bullets is an array of at most three concrete points, without emoji. \
takeaway is one sentence. \
hashtags is an array of 3 to 5 short tags without spaces. \
Do not include the URL; the app appends it.";

fn user_prompt(input: &EnhanceInput) -> String {
    let body = truncate_chars(&input.body_markdown, 6000);
    let tags = input.tags.join(", ");
    let subtitle = input.subtitle.as_deref().unwrap_or("");
    format!(
        "Title: {}\nSubtitle: {}\nTags: {}\nCanonical URL: {}\n\nMarkdown:\n{}",
        input.title.trim(),
        subtitle,
        tags,
        input.canonical_url.trim(),
        body
    )
}

fn parse_llm(raw: &str, canonical_url: &str, tags: &[String]) -> Option<EnhanceOutput> {
    let value = extract_json(raw)?;
    let hook = value.get("hook")?.as_str()?.trim().to_string();
    if hook.is_empty() {
        return None;
    }
    let paragraphs = string_list(value.get("paragraphs"))
        .into_iter()
        .take(2)
        .collect();
    let bullets = string_list(value.get("bullets"))
        .into_iter()
        .take(3)
        .collect::<Vec<_>>();
    let takeaway = value
        .get("takeaway")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("The full post has the details worth keeping.")
        .to_string();
    let mut hashtags = string_list(value.get("hashtags"))
        .into_iter()
        .filter_map(|tag| normalize_hashtag(&tag))
        .collect::<Vec<_>>();
    if hashtags.is_empty() {
        hashtags = hashtags_from_tags(tags);
    }
    hashtags.truncate(5);
    let output = EnhanceOutput {
        hook: truncate_chars(&hook, 280),
        paragraphs,
        bullets,
        takeaway: truncate_chars(&takeaway, 220),
        hashtags,
        canonical_url: canonical_url.trim().to_string(),
        full_text: String::new(),
        source: "llm".into(),
        notice: None,
    };
    Some(output)
}

fn extract_json(raw: &str) -> Option<Value> {
    let trimmed = raw.trim();
    let stripped = trimmed
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();
    if let Ok(value) = serde_json::from_str::<Value>(stripped) {
        return Some(value);
    }
    let start = stripped.find('{')?;
    let end = stripped.rfind('}')?;
    serde_json::from_str(&stripped[start..=end]).ok()
}

fn string_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(|value| value.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str())
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(|item| truncate_chars(item, 180))
                .collect()
        })
        .unwrap_or_default()
}

pub fn deterministic(input: &EnhanceInput) -> EnhanceOutput {
    let plain = plain_text(&input.body_markdown);
    let subtitle = input
        .subtitle
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let mut lines = sentences(&plain);
    if let Some(subtitle) = &subtitle {
        if lines
            .first()
            .is_none_or(|line| !line.contains(subtitle.as_str()))
        {
            lines.insert(0, subtitle.clone());
        }
    }
    let paragraphs = lines
        .iter()
        .take(2)
        .cloned()
        .map(|line| truncate_chars(&line, 240))
        .collect::<Vec<_>>();
    let mut bullets = extract_bullets(&input.body_markdown);
    if bullets.is_empty() {
        bullets = lines
            .iter()
            .skip(2)
            .take(3)
            .map(|line| truncate_chars(line.trim_end_matches(['.', '!', '?']), 140))
            .collect();
    }
    bullets.truncate(4);
    let takeaway = bullets
        .last()
        .cloned()
        .or_else(|| lines.last().cloned())
        .unwrap_or_else(|| "The useful part is in the full post, including the code.".into());
    let takeaway = truncate_chars(takeaway.trim_end_matches('.'), 200);
    let output = EnhanceOutput {
        hook: hook_for(&input.title),
        paragraphs,
        bullets,
        takeaway,
        hashtags: hashtags_from_tags(&input.tags),
        canonical_url: input.canonical_url.trim().to_string(),
        full_text: String::new(),
        source: "deterministic".into(),
        notice: None,
    };
    let mut output = output;
    output.full_text = assemble(&output);
    output
}

fn hook_for(title: &str) -> String {
    let title = title.trim();
    let title = if title.is_empty() {
        "a new note"
    } else {
        title
    };
    let options = [
        format!("New on the blog: {title}."),
        format!("{title}."),
        format!("A practical note on {title}."),
        format!("What I want to remember next time: {title}."),
    ];
    let index = title.bytes().map(|byte| byte as usize).sum::<usize>() % options.len();
    options[index].clone()
}

fn extract_bullets(markdown: &str) -> Vec<String> {
    let mut bullets = Vec::new();
    let mut in_code = false;
    for line in markdown.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        let item = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .or_else(|| strip_numbered(trimmed));
        if let Some(item) = item.map(str::trim).filter(|item| !item.is_empty()) {
            bullets.push(truncate_chars(&plain_text(item), 140));
        }
        if bullets.len() == 4 {
            break;
        }
    }
    if bullets.is_empty() {
        for line in markdown.lines() {
            if let Some(heading) = line.trim().strip_prefix("## ") {
                let heading = heading.trim();
                if !heading.is_empty() {
                    bullets.push(truncate_chars(heading, 140));
                }
            }
            if bullets.len() == 4 {
                break;
            }
        }
    }
    bullets
}

fn strip_numbered(line: &str) -> Option<&str> {
    let (index, rest) = line.split_once(". ")?;
    if index.chars().all(|ch| ch.is_ascii_digit()) && !index.is_empty() {
        Some(rest)
    } else {
        None
    }
}

fn hashtags_from_tags(tags: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for tag in tags {
        if let Some(tag) = normalize_hashtag(tag) {
            if !out
                .iter()
                .any(|existing: &String| existing.eq_ignore_ascii_case(&tag))
            {
                out.push(tag);
            }
        }
        if out.len() == 5 {
            break;
        }
    }
    if out.is_empty() {
        out.push("#SoftwareDevelopment".into());
        out.push("#Engineering".into());
    }
    out
}

fn normalize_hashtag(tag: &str) -> Option<String> {
    let mut compact = String::new();
    for ch in tag.trim().trim_start_matches('#').chars() {
        if ch.is_ascii_alphanumeric() {
            compact.push(ch);
        }
    }
    if compact.is_empty() || compact.len() > 40 {
        None
    } else {
        Some(format!("#{compact}"))
    }
}

/// Rewrites this site's `/posts/…` links to the slug that was actually saved.
///
/// The editor may guess a slug before the API allocates a unique one. The
/// published caption has to point at the page that exists.
pub fn align_canonical_url(copy: &str, site_url: &str, canonical: &str) -> String {
    let prefix = format!("{}/posts/", site_url.trim_end_matches('/'));
    let mut result = String::with_capacity(copy.len() + canonical.len());
    let mut rest = copy;
    let mut replaced = false;
    while let Some(index) = rest.find(&prefix) {
        result.push_str(&rest[..index]);
        let after = &rest[index + prefix.len()..];
        let slug_len = after
            .find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '-' || ch == '_'))
            .unwrap_or(after.len());
        if slug_len == 0 {
            result.push_str(&prefix);
            rest = after;
            continue;
        }
        result.push_str(canonical);
        rest = &after[slug_len..];
        replaced = true;
    }
    result.push_str(rest);
    if replaced || result.contains(canonical) {
        return result;
    }
    let trimmed = result.trim_end();
    if trimmed.is_empty() {
        canonical.to_string()
    } else {
        format!("{trimmed}\n\n{canonical}")
    }
}

pub fn assemble(output: &EnhanceOutput) -> String {
    let mut text = String::new();
    text.push_str(output.hook.trim());
    text.push_str("\n\n");
    for paragraph in &output.paragraphs {
        let paragraph = paragraph.trim();
        if paragraph.is_empty() {
            continue;
        }
        text.push_str(paragraph);
        text.push_str("\n\n");
    }
    if !output.bullets.is_empty() {
        for bullet in &output.bullets {
            text.push_str("• ");
            text.push_str(bullet.trim());
            text.push('\n');
        }
        text.push('\n');
    }
    text.push_str("Key takeaway: ");
    text.push_str(output.takeaway.trim());
    text.push_str("\n\n");
    if !output.hashtags.is_empty() {
        text.push_str(&output.hashtags.join(" "));
        text.push_str("\n\n");
    }
    text.push_str(output.canonical_url.trim());
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_input() -> EnhanceInput {
        EnhanceInput {
            title: "Shipping a Rust API".into(),
            subtitle: Some("SQLite, no extra services.".into()),
            body_markdown: "\
Opening sentence about shipping APIs without ceremony. Another sentence with the constraint.

## Why it matters

- Migrations run on startup
- No external database
- Dry-run publishing still records the request

The last note is worth keeping when you test locally.
"
            .into(),
            tags: vec!["Rust".into(), "SQLite".into()],
            canonical_url: "http://localhost:3000/posts/shipping-a-rust-api".into(),
        }
    }

    #[test]
    fn guessed_post_url_is_replaced_with_the_saved_slug() {
        let copy = "New on the blog.\n\nhttp://localhost:3000/posts/browser-check-essay";
        let aligned = align_canonical_url(
            copy,
            "http://localhost:3000",
            "http://localhost:3000/posts/browser-check-essay-3",
        );
        assert_eq!(
            aligned,
            "New on the blog.\n\nhttp://localhost:3000/posts/browser-check-essay-3"
        );
        let already = align_canonical_url(
            &aligned,
            "http://localhost:3000/",
            "http://localhost:3000/posts/browser-check-essay-3",
        );
        assert_eq!(already, aligned);
        let missing = align_canonical_url(
            "Just the caption.",
            "http://localhost:3000",
            "http://localhost:3000/posts/browser-check-essay-3",
        );
        assert!(missing.ends_with("http://localhost:3000/posts/browser-check-essay-3"));
        assert!(missing.contains("Just the caption."));
    }

    #[test]
    fn deterministic_post_has_the_facebook_shape() {
        let output = deterministic(&sample_input());
        assert_eq!(output.source, "deterministic");
        assert!(output.full_text.contains("Shipping a Rust API"));
        assert!(output.full_text.contains("Key takeaway:"));
        assert!(output
            .full_text
            .contains("http://localhost:3000/posts/shipping-a-rust-api"));
        assert!(output.full_text.contains("#Rust"));
        assert!(output
            .bullets
            .iter()
            .any(|b| b.contains("Migrations run on startup")));
        assert!(output.full_text.contains("• "));
    }

    struct FakeLlm {
        body: String,
        fail: bool,
    }

    #[async_trait]
    impl CompletionClient for FakeLlm {
        async fn complete_json(&self, _system: &str, _user: &str) -> Result<String, String> {
            if self.fail {
                Err("timeout".into())
            } else {
                Ok(self.body.clone())
            }
        }
    }

    #[tokio::test]
    async fn llm_json_is_assembled_and_bad_json_falls_back() {
        let good = FakeLlm {
            fail: false,
            body: r#"{"hook":"Stop burying the lede.","paragraphs":["Short paragraph."],"bullets":["One clear point"],"takeaway":"Ship the dry run first.","hashtags":["Rust","SQLite"]}"#.into(),
        };
        let output = enhance(&sample_input(), Some(&good)).await;
        assert_eq!(output.source, "llm");
        assert!(output.full_text.contains("Stop burying the lede."));
        assert!(output
            .full_text
            .contains("Key takeaway: Ship the dry run first."));
        assert!(output.full_text.contains("#Rust"));
        assert!(output
            .full_text
            .contains("http://localhost:3000/posts/shipping-a-rust-api"));

        let bad = FakeLlm {
            fail: false,
            body: "not json".into(),
        };
        let output = enhance(&sample_input(), Some(&bad)).await;
        assert_eq!(output.source, "deterministic");
        assert!(output.notice.is_some());

        let down = FakeLlm {
            fail: true,
            body: String::new(),
        };
        let output = enhance(&sample_input(), Some(&down)).await;
        assert_eq!(output.source, "deterministic");
        assert!(output.notice.unwrap().contains("timeout"));
    }
}

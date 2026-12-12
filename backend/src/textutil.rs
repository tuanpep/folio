use std::sync::LazyLock;

use regex::Regex;

static IMAGE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"!\[([^\]]*)\]\([^)]+\)").expect("image regex"));
static LINK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[([^\]]+)\]\([^)]+\)").expect("link regex"));

pub fn plain_text(markdown: &str) -> String {
    let mut without_code = String::new();
    let mut in_code = false;
    for line in markdown.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        without_code.push_str(line);
        without_code.push('\n');
    }

    let without_images = IMAGE_RE.replace_all(&without_code, "$1");
    let without_links = LINK_RE.replace_all(&without_images, "$1");
    let mut cleaned = String::new();
    for line in without_links.lines() {
        let mut line = line.trim().to_string();
        while let Some(rest) = line.strip_prefix('#') {
            line = rest.trim_start().to_string();
        }
        line = line.replace("**", "").replace("__", "").replace('`', "");
        line = line.replace('*', "").replace('_', " ");
        if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            line = rest.to_string();
        }
        let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if line.is_empty() {
            continue;
        }
        if !cleaned.is_empty() {
            cleaned.push(' ');
        }
        cleaned.push_str(&line);
    }
    cleaned
}

pub fn reading_minutes(markdown: &str) -> i64 {
    let words = plain_text(markdown).split_whitespace().count() as i64;
    ((words + 199) / 200).max(1)
}

pub fn make_excerpt(markdown: &str, explicit: Option<&str>) -> String {
    if let Some(excerpt) = explicit.map(str::trim).filter(|s| !s.is_empty()) {
        return truncate_chars(excerpt, 220);
    }
    truncate_chars(&plain_text(markdown), 180)
}

pub fn truncate_chars(value: &str, max_chars: usize) -> String {
    let count = value.chars().count();
    if count <= max_chars {
        return value.to_string();
    }
    let cut: String = value.chars().take(max_chars).collect();
    let cut = cut.rsplit_once(' ').map(|(head, _)| head).unwrap_or(&cut);
    format!("{cut}…")
}

pub fn slugify(value: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() {
        "post".to_string()
    } else {
        out
    }
}

pub fn normalize_tags(tags: &[String]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for tag in tags {
        let tag = tag.trim();
        if tag.is_empty() {
            continue;
        }
        if tag.chars().count() > 40 {
            return Err("each tag must be 40 characters or fewer".into());
        }
        if out
            .iter()
            .any(|existing: &String| existing.eq_ignore_ascii_case(tag))
        {
            continue;
        }
        out.push(tag.to_string());
        if out.len() > 8 {
            return Err("use at most 8 tags".into());
        }
    }
    Ok(out)
}

pub fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        current.push(ch);
        if matches!(ch, '.' | '!' | '?') {
            let sentence = current.trim().to_string();
            current.clear();
            if sentence.chars().count() > 24 {
                out.push(sentence);
            }
        }
    }
    let tail = current.trim();
    if tail.chars().count() > 24 {
        out.push(tail.to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_and_excerpt_are_stable() {
        assert_eq!(slugify("Shipping a Rust API!"), "shipping-a-rust-api");
        assert_eq!(slugify("***"), "post");
        let excerpt = make_excerpt("Hello world from the **blog**.", None);
        assert!(excerpt.contains("Hello world"));
        assert!(!excerpt.contains("**"));
    }

    #[test]
    fn reading_time_rounds_up_from_words() {
        let words = "word ".repeat(201);
        assert_eq!(reading_minutes(&words), 2);
        assert_eq!(reading_minutes("short"), 1);
    }
}

use chrono::{DateTime, SecondsFormat, Utc};

pub fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub fn iso(dt: DateTime<Utc>) -> String {
    dt.to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub fn parse_iso(value: &str) -> Result<DateTime<Utc>, String> {
    DateTime::parse_from_rfc3339(value.trim())
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|err| format!("invalid timestamp: {err}"))
}

pub fn normalize_iso(value: &str) -> Result<String, String> {
    parse_iso(value).map(iso)
}

/// Lexicographic ordering matches chronology for the `Z` timestamps this crate stores.
pub fn is_due(scheduled_at: Option<&str>, now: &str) -> bool {
    match scheduled_at {
        None => true,
        Some(at) => at <= now,
    }
}

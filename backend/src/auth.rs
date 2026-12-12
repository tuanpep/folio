use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use subtle::ConstantTimeEq;

use crate::error::AppError;
use crate::state::AppState;

/// Compare two secrets without short-circuiting on the first differing byte.
pub fn constant_time_eq(expected: &str, provided: &str) -> bool {
    let expected = expected.as_bytes();
    let provided = provided.as_bytes();
    let equal_len = expected.len() == provided.len();
    // Always compare a buffer the length of `expected`, so a length mismatch
    // does not skip the comparison entirely.
    let provided = if equal_len { provided } else { expected };
    let bytes_match: bool = expected.ct_eq(provided).into();
    equal_len && bytes_match
}

pub struct BotAuth;

impl FromRequestParts<AppState> for BotAuth {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Some(expected) = state.config.bot_token() else {
            tracing::warn!("rejected /api/bot request because BOT_API_TOKEN is unset");
            return Err(AppError::Unavailable);
        };
        match bearer_token(parts) {
            Some(token) if constant_time_eq(expected, token) => Ok(Self),
            _ => Err(AppError::Unauthorized),
        }
    }
}

pub struct AdminAuth;

impl FromRequestParts<AppState> for AdminAuth {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Some(expected) = state.config.admin_token() else {
            return Ok(Self);
        };
        match bearer_token(parts) {
            Some(token) if constant_time_eq(expected, token) => Ok(Self),
            _ => Err(AppError::Unauthorized),
        }
    }
}

fn bearer_token(parts: &Parts) -> Option<&str> {
    let header = parts
        .headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())?
        .trim();
    let (scheme, rest) = header.split_once(|ch: char| ch.is_whitespace())?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let token = rest.trim();
    if token.is_empty() {
        None
    } else {
        Some(token)
    }
}

#[cfg(test)]
mod tests {
    use super::constant_time_eq;

    #[test]
    fn constant_time_eq_matches_only_identical_secrets() {
        assert!(constant_time_eq("abc", "abc"));
        assert!(constant_time_eq("", ""));
        assert!(!constant_time_eq("abc", "abd"));
        assert!(!constant_time_eq("abc", "abcd"));
        assert!(!constant_time_eq("abc", ""));
        assert!(!constant_time_eq("", "abc"));
    }
}

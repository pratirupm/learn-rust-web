use std::fmt::Write;
use std::time::{SystemTime, UNIX_EPOCH};

use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use axum::extract::FromRequestParts;
use axum::http::HeaderMap;
use axum::http::header::COOKIE;
use axum::http::request::Parts;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::db;
use crate::error::AppError;
use crate::web::AppState;

pub const SESSION_COOKIE: &str = "session";
pub const CSRF_COOKIE: &str = "csrf";
pub const MIN_PASSWORD_LEN: usize = 12;
pub const MAX_PASSWORD_LEN: usize = 128;
pub const SESSION_TTL_SECONDS: i64 = 7 * 24 * 60 * 60;
pub const RESET_TTL_SECONDS: i64 = 30 * 60;

const TOKEN_BYTES: usize = 32;
const TOKEN_LEN: usize = 43;

#[derive(Debug, Clone)]
pub struct CurrentUser {
    pub id: i64,
    pub email: String,
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Some(token) = cookie_value(&parts.headers, SESSION_COOKIE) else {
            return Err(AppError::Unauthorized);
        };

        let now = now_unix();
        let token_hash = hash_token(&token);
        if let Some((id, email)) = db::session_user(&state.pool, &token_hash, now).await? {
            return Ok(Self { id, email });
        }

        // Expired rows would otherwise accumulate for every abandoned browser.
        db::delete_expired_sessions(&state.pool, now).await?;
        Err(AppError::Unauthorized)
    }
}

pub fn normalize_email(raw: &str) -> Option<String> {
    let email = raw.trim().to_lowercase();
    let (local, domain) = email.split_once('@')?;

    if local.is_empty() || domain.is_empty() || domain.contains('@') {
        return None;
    }

    Some(email)
}

pub fn validate_password(password: &str) -> Result<(), String> {
    let length = password.chars().count();

    if length < MIN_PASSWORD_LEN {
        return Err(format!(
            "Password must be at least {MIN_PASSWORD_LEN} characters."
        ));
    }

    if length > MAX_PASSWORD_LEN {
        return Err(format!(
            "Password must be at most {MAX_PASSWORD_LEN} characters."
        ));
    }

    Ok(())
}

pub async fn hash_password(password: String) -> anyhow::Result<String> {
    tokio::task::spawn_blocking(move || {
        let mut salt_bytes = [0u8; 16];
        getrandom::fill(&mut salt_bytes).expect("the operating system supplies randomness");
        let salt = SaltString::encode_b64(&salt_bytes)
            .map_err(|error| anyhow::anyhow!("failed to encode password salt: {error}"))?;

        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|error| anyhow::anyhow!("failed to hash password: {error}"))
    })
    .await?
}

pub async fn verify_password(password: String, password_hash: String) -> bool {
    tokio::task::spawn_blocking(move || {
        let Ok(parsed) = PasswordHash::new(&password_hash) else {
            return false;
        };
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
    .await
    .unwrap_or(false)
}

pub fn random_token() -> String {
    let mut bytes = [0u8; TOKEN_BYTES];
    getrandom::fill(&mut bytes).expect("the operating system supplies randomness");
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    let mut hash = String::with_capacity(digest.len() * 2);

    for byte in digest.iter() {
        write!(&mut hash, "{byte:02x}").expect("writing to memory cannot fail");
    }

    hash
}

pub fn constant_time_eq(left: &str, right: &str) -> bool {
    bool::from(left.as_bytes().ct_eq(right.as_bytes()))
}

pub fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    for header in headers.get_all(COOKIE) {
        let Ok(header) = header.to_str() else {
            continue;
        };

        for pair in header.split(';') {
            let Some((key, value)) = pair.trim().split_once('=') else {
                continue;
            };

            if key == name {
                return Some(value.to_string());
            }
        }
    }

    None
}

fn csrf_context(headers: &HeaderMap) -> String {
    cookie_value(headers, SESSION_COOKIE)
        .map(|token| hash_token(&token))
        .unwrap_or_default()
}

fn sign_csrf(secret: &str, context: &str, token: &str) -> String {
    let mut mac =
        Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC accepts keys of any length");
    mac.update(context.as_bytes());
    mac.update(b":");
    mac.update(token.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

fn valid_csrf(secret: &str, context: &str, value: &str) -> bool {
    let Some((token, signature)) = value.split_once('.') else {
        return false;
    };
    is_token(token) && constant_time_eq(signature, &sign_csrf(secret, context, token))
}

pub fn csrf_token(headers: &HeaderMap, secret: &str) -> String {
    let context = csrf_context(headers);
    if let Some(value) = cookie_value(headers, CSRF_COOKIE)
        && valid_csrf(secret, &context, &value)
    {
        return value;
    }

    let token = random_token();
    let signature = sign_csrf(secret, &context, &token);
    format!("{token}.{signature}")
}

pub fn check_csrf(headers: &HeaderMap, secret: &str, submitted: &str) -> Result<(), AppError> {
    let cookie = cookie_value(headers, CSRF_COOKIE).ok_or(AppError::Csrf)?;
    let context = csrf_context(headers);

    if !valid_csrf(secret, &context, &cookie) || !valid_csrf(secret, &context, submitted) {
        return Err(AppError::Csrf);
    }

    if constant_time_eq(&cookie, submitted) {
        Ok(())
    } else {
        Err(AppError::Csrf)
    }
}

pub fn session_cookie(token: &str, secure: bool) -> String {
    cookie(SESSION_COOKIE, token, SESSION_TTL_SECONDS, secure)
}

pub fn csrf_cookie(token: &str, secure: bool) -> String {
    cookie(CSRF_COOKIE, token, SESSION_TTL_SECONDS, secure)
}

pub fn clear_session_cookie(secure: bool) -> String {
    cookie(SESSION_COOKIE, "", 0, secure)
}

pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default()
}

fn is_token(value: &str) -> bool {
    value.len() == TOKEN_LEN
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

fn cookie(name: &str, value: &str, max_age: i64, secure: bool) -> String {
    let mut cookie = format!("{name}={value}; HttpOnly; SameSite=Lax; Path=/; Max-Age={max_age}");
    if secure {
        cookie.push_str("; Secure");
    }
    cookie
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_is_normalized_and_checked() {
        assert_eq!(
            normalize_email(" Alice@Example.COM "),
            Some("alice@example.com".to_string())
        );
        assert_eq!(normalize_email("not-an-email"), None);
        assert_eq!(normalize_email("@example.com"), None);
    }

    #[test]
    fn password_length_is_bounded() {
        assert!(validate_password(&"a".repeat(MIN_PASSWORD_LEN - 1)).is_err());
        assert!(validate_password(&"a".repeat(MIN_PASSWORD_LEN)).is_ok());
        assert!(validate_password(&"a".repeat(MAX_PASSWORD_LEN)).is_ok());
        assert!(validate_password(&"a".repeat(MAX_PASSWORD_LEN + 1)).is_err());
    }

    #[test]
    fn tokens_are_random_and_hashes_are_stable() {
        let first = random_token();
        let second = random_token();

        assert_eq!(first.len(), TOKEN_LEN);
        assert_ne!(first, second);
        assert_eq!(hash_token(&first).len(), 64);
        assert_eq!(hash_token(&first), hash_token(&first));
        assert_ne!(hash_token(&first), hash_token(&second));
    }

    #[test]
    fn constant_time_comparison_checks_the_whole_value() {
        assert!(constant_time_eq("same-value", "same-value"));
        assert!(!constant_time_eq("same-value", "different-value"));
        assert!(!constant_time_eq("short", "longer"));
    }

    #[test]
    fn empty_csrf_values_are_rejected() {
        assert!(check_csrf(&HeaderMap::new(), "secret", "").is_err());

        let mut headers = HeaderMap::new();
        headers.insert(COOKIE, "csrf=".parse().unwrap());
        assert!(check_csrf(&headers, "secret", "").is_err());
    }

    #[test]
    fn cookies_are_parsed_by_name() {
        let mut headers = HeaderMap::new();
        headers.insert(COOKIE, "one=1; session=abc; csrf=xyz".parse().unwrap());

        assert_eq!(cookie_value(&headers, "session").as_deref(), Some("abc"));
        assert_eq!(cookie_value(&headers, "csrf").as_deref(), Some("xyz"));
        assert_eq!(cookie_value(&headers, "missing"), None);
    }
}

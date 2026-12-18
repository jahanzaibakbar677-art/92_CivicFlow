//! Password hashing, JWT issue/verification and login throttling.
use crate::error::{ApiError, ApiResult};
use anyhow::anyhow;
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::Mutex, time::Instant};
use uuid::Uuid;

const ISSUER: &str = "civicflow";

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    /// Must match `users.token_version`; bumping it revokes every issued token.
    pub tv: i32,
    pub iss: String,
    pub iat: i64,
    pub exp: i64,
}

pub fn issue_token(secret: &str, user: Uuid, token_version: i32, ttl_minutes: i64) -> ApiResult<String> {
    let now = Utc::now();
    let claims = Claims {
        sub: user,
        tv: token_version,
        iss: ISSUER.into(),
        iat: now.timestamp(),
        exp: (now + Duration::minutes(ttl_minutes)).timestamp(),
    };
    encode(&Header::new(Algorithm::HS256), &claims, &EncodingKey::from_secret(secret.as_bytes()))
        .map_err(|e| ApiError::Internal(e.into()))
}

pub fn verify_token(secret: &str, token: &str) -> ApiResult<Claims> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_issuer(&[ISSUER]);
    validation.set_required_spec_claims(&["exp", "sub", "iss"]);
    validation.leeway = 5;
    decode::<Claims>(token, &DecodingKey::from_secret(secret.as_bytes()), &validation)
        .map(|data| data.claims)
        .map_err(|_| ApiError::Unauthorized("invalid or expired token"))
}

/// Argon2id is CPU-bound, so it runs off the async executor.
pub async fn hash_password(password: String) -> ApiResult<String> {
    tokio::task::spawn_blocking(move || {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| ApiError::Internal(anyhow!("password hashing failed: {e}")))
    })
    .await
    .map_err(|e| ApiError::Internal(e.into()))?
}

pub async fn verify_password(password: String, hash: String) -> ApiResult<bool> {
    tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash)
            .is_ok_and(|parsed| Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok())
    })
    .await
    .map_err(|e| ApiError::Internal(e.into()))
}

const MAX_FAILURES: u32 = 8;
const WINDOW_SECONDS: u64 = 900;

/// Per-process failed-login counter keyed by email.
#[derive(Default)]
pub struct LoginLimiter(Mutex<HashMap<String, (u32, Instant)>>);

impl LoginLimiter {
    fn with<T>(&self, f: impl FnOnce(&mut HashMap<String, (u32, Instant)>) -> T) -> T {
        let mut map = self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        map.retain(|_, (_, since)| since.elapsed().as_secs() < WINDOW_SECONDS);
        f(&mut map)
    }

    pub fn check(&self, key: &str) -> ApiResult<()> {
        self.with(|m| match m.get(key) {
            Some((n, _)) if *n >= MAX_FAILURES => Err(ApiError::TooManyRequests),
            _ => Ok(()),
        })
    }

    pub fn failure(&self, key: &str) {
        self.with(|m| m.entry(key.to_string()).or_insert((0, Instant::now())).0 += 1);
    }

    pub fn success(&self, key: &str) {
        self.with(|m| m.remove(key));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SECRET: &str = "unit-test-secret-that-is-long-enough-123";

    #[test]
    fn token_round_trip_and_tamper_detection() {
        let id = Uuid::new_v4();
        let token = issue_token(SECRET, id, 3, 5).expect("token");
        let claims = verify_token(SECRET, &token).expect("valid");
        assert_eq!((claims.sub, claims.tv), (id, 3));
        assert!(verify_token("another-secret-that-is-long-enough-456", &token).is_err());
        assert!(verify_token(SECRET, &format!("{token}x")).is_err());
    }

    #[test]
    fn expired_tokens_are_rejected() {
        let token = issue_token(SECRET, Uuid::new_v4(), 0, -5).expect("token");
        assert!(verify_token(SECRET, &token).is_err());
    }

    #[tokio::test]
    async fn password_hashes_are_salted_argon2id() {
        let a = hash_password("correct horse battery".into()).await.expect("hash");
        let b = hash_password("correct horse battery".into()).await.expect("hash");
        assert!(a.starts_with("$argon2id$") && a != b);
        assert!(verify_password("correct horse battery".into(), a.clone()).await.expect("verify"));
        assert!(!verify_password("wrong".into(), a).await.expect("verify"));
    }

    #[test]
    fn limiter_blocks_after_repeated_failures() {
        let limiter = LoginLimiter::default();
        for _ in 0..MAX_FAILURES {
            assert!(limiter.check("a@b.c").is_ok());
            limiter.failure("a@b.c");
        }
        assert!(limiter.check("a@b.c").is_err());
        limiter.success("a@b.c");
        assert!(limiter.check("a@b.c").is_ok());
    }
}

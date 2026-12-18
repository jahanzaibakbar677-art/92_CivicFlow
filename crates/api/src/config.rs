use anyhow::{bail, Context};
use std::{env, net::SocketAddr, str::FromStr};

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_ttl_minutes: i64,
    pub bind_addr: SocketAddr,
    pub cors_allowed_origins: Vec<String>,
    pub database_max_connections: u32,
    pub run_migrations: bool,
    pub escalation_interval_seconds: u64,
    pub log_json: bool,
    pub production: bool,
    pub enable_docs: bool,
}

fn parsed<T: FromStr>(name: &str, default: &str) -> anyhow::Result<T>
where
    T::Err: std::fmt::Display,
{
    let raw = env::var(name).unwrap_or_else(|_| default.to_string());
    raw.parse::<T>().map_err(|e| anyhow::anyhow!("invalid {name}: {e}"))
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let database_url = env::var("DATABASE_URL").context("DATABASE_URL is required")?;
        let jwt_secret = env::var("JWT_SECRET").context("JWT_SECRET is required")?;
        if jwt_secret.len() < 32 || jwt_secret.starts_with("change-me") {
            bail!("JWT_SECRET must be a random value of at least 32 characters");
        }
        let production = env::var("APP_ENV").is_ok_and(|v| v == "production");
        Ok(Self {
            database_url,
            jwt_secret,
            jwt_ttl_minutes: parsed("JWT_TTL_MINUTES", "60")?,
            bind_addr: parsed("BIND_ADDR", "127.0.0.1:8080")?,
            cors_allowed_origins: env::var("CORS_ALLOWED_ORIGINS")
                .unwrap_or_else(|_| "http://localhost:5173".into())
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            database_max_connections: parsed("DATABASE_MAX_CONNECTIONS", "10")?,
            run_migrations: parsed("RUN_MIGRATIONS", "true")?,
            escalation_interval_seconds: parsed("ESCALATION_INTERVAL_SECONDS", "300")?,
            log_json: env::var("LOG_FORMAT").is_ok_and(|v| v == "json"),
            production,
            enable_docs: parsed("ENABLE_DOCS", if production { "false" } else { "true" })?,
        })
    }
}

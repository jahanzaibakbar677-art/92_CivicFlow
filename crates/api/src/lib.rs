//! CivicFlow HTTP API. Layering: routes -> handlers -> services -> repositories.
pub mod auth;
pub mod config;
pub mod dto;
pub mod error;
pub mod extract;
pub mod handlers;
pub mod jobs;
pub mod middleware;
pub mod models;
pub mod pagination;
pub mod repositories;
pub mod routes;
pub mod seed;
pub mod services;
pub mod state;

pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

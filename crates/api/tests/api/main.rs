//! HTTP-level integration tests. Each test gets its own migrated database
//! (created by `#[sqlx::test]` from `DATABASE_URL`) with the demo data loaded.
mod access;
mod administration;
mod auth;
mod concurrency;
mod harness;
mod lifecycle;
mod requests;
mod scheduling;

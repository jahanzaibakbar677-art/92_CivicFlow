use super::{ok, Reply};
use crate::{dto::HealthResponse, state::AppState};
use axum::{extract::State, http::StatusCode, Json};

/// Process is running.
#[utoipa::path(get, path = "/health/live", tag = "health", security(()), responses((status = 200, body = HealthResponse)))]
pub async fn live() -> Reply<HealthResponse> {
    ok(HealthResponse { status: "ok" })
}

/// Database is reachable.
#[utoipa::path(get, path = "/health/ready", tag = "health", security(()),
    responses((status = 200, body = HealthResponse), (status = 503, body = HealthResponse)))]
pub async fn ready(State(s): State<AppState>) -> (StatusCode, Json<HealthResponse>) {
    match sqlx::query("SELECT 1").execute(&s.db).await {
        Ok(_) => (StatusCode::OK, Json(HealthResponse { status: "ready" })),
        Err(error) => {
            tracing::warn!(%error, "readiness check failed");
            (StatusCode::SERVICE_UNAVAILABLE, Json(HealthResponse { status: "unavailable" }))
        }
    }
}

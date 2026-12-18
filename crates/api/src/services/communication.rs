use crate::{
    dto::*,
    error::{ApiError, ApiResult},
    extract::Actor,
    models::*,
    repositories::support,
    state::AppState,
};
use civicflow_core::Permission;
use serde_json::json;

pub async fn publish_update(
    state: &AppState,
    actor: &Actor,
    body: CreateDepartmentUpdateRequest,
) -> ApiResult<DepartmentUpdate> {
    actor.require(Permission::PublishUpdates)?;
    actor.require_department(body.department_id)?;
    let municipality = actor.tenant()?;
    let mut tx = state.db.begin().await?;
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM departments WHERE id = $1 AND municipality_id = $2)")
            .bind(body.department_id)
            .bind(municipality)
            .fetch_one(&mut *tx)
            .await?;
    if !exists {
        return Err(ApiError::NotFound("department"));
    }
    let update: DepartmentUpdate = sqlx::query_as(
        "INSERT INTO department_updates (municipality_id, department_id, title, body, published_by)
         VALUES ($1,$2,$3,$4,$5) RETURNING id, department_id, title, body, published_by, created_at",
    )
    .bind(municipality)
    .bind(body.department_id)
    .bind(body.title.trim())
    .bind(body.body.trim())
    .bind(actor.id)
    .fetch_one(&mut *tx)
    .await?;
    // Tell citizens who have an open request with this department.
    sqlx::query(
        "INSERT INTO notifications (user_id, kind, title, body)
         SELECT DISTINCT citizen_id, 'department_update', $2, $3 FROM service_requests
         WHERE department_id = $1 AND status NOT IN ('closed','rejected','cancelled','duplicate')",
    )
    .bind(body.department_id)
    .bind(&update.title)
    .bind(&update.body)
    .execute(&mut *tx)
    .await?;
    support::audit(
        &mut tx,
        Some(municipality),
        Some(actor.id),
        "department_update.published",
        "department_update",
        update.id,
        json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(update)
}

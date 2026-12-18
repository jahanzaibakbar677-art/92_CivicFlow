use crate::{
    dto::*,
    error::{ApiError, ApiResult},
    extract::Actor,
    models::*,
    repositories::{quality as repo, support, work_orders as work_repo},
    state::AppState,
};
use civicflow_core::{InspectionStatus, ItemResult, Permission, Severity, WorkOrderStatus};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

pub async fn detail(conn: &mut PgConnection, inspection: Inspection) -> ApiResult<InspectionDetail> {
    Ok(InspectionDetail {
        items: repo::items(conn, inspection.id).await?,
        defects: repo::defects_of(conn, "inspection_id", inspection.id).await?,
        inspection,
    })
}

pub async fn schedule(
    state: &AppState,
    actor: &Actor,
    work_order_id: Uuid,
    body: ScheduleInspectionRequest,
) -> ApiResult<InspectionDetail> {
    actor.require(Permission::ScheduleInspections)?;
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    let work_order = work_repo::find(&mut tx, scope, work_order_id, true).await?;
    if work_order.status != WorkOrderStatus::PendingInspection {
        return Err(ApiError::conflict("not_ready", "work must be submitted for completion before inspection"));
    }
    let eligible: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM users WHERE id = $1 AND municipality_id = $2 AND role = 'inspector' AND status = 'active')",
    )
    .bind(body.inspector_id)
    .bind(scope.municipality)
    .fetch_one(&mut *tx)
    .await?;
    if !eligible {
        return Err(ApiError::BadRequest("inspector_id must be an active inspector".into()));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO inspections (municipality_id, work_order_id, inspector_id, scheduled_at) VALUES ($1,$2,$3,$4) RETURNING id",
    )
    .bind(scope.municipality)
    .bind(work_order_id)
    .bind(body.inspector_id)
    .bind(body.scheduled_at)
    .fetch_one(&mut *tx)
    .await?;
    for (position, item) in (1_i32..).zip(&body.items) {
        sqlx::query("INSERT INTO inspection_items (inspection_id, position, label, required) VALUES ($1,$2,$3,$4)")
            .bind(id)
            .bind(position)
            .bind(item.label.trim())
            .bind(item.required)
            .execute(&mut *tx)
            .await?;
    }
    support::notify(&mut tx, body.inspector_id, "inspection", "Inspection assigned", &work_order.reference, None)
        .await?;
    support::audit(
        &mut tx,
        Some(scope.municipality),
        Some(actor.id),
        "inspection.scheduled",
        "work_order",
        work_order_id,
        json!({ "inspection_id": id, "inspector_id": body.inspector_id }),
    )
    .await?;
    let inspection = repo::find(&mut tx, scope, id).await?;
    let result = detail(&mut tx, inspection).await?;
    tx.commit().await?;
    Ok(result)
}

/// Records the checklist. A failure raises defects and sends the work back.
pub async fn record_result(
    state: &AppState,
    actor: &Actor,
    id: Uuid,
    body: InspectionResultRequest,
) -> ApiResult<InspectionDetail> {
    actor.require(Permission::PerformInspections)?;
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    let found = repo::find(&mut tx, scope, id).await?;
    // Work order first, matching the lock order used everywhere else.
    sqlx::query("SELECT 1 FROM work_orders WHERE id = $1 FOR UPDATE")
        .bind(found.work_order_id)
        .execute(&mut *tx)
        .await?;
    let inspection = repo::find(&mut tx, scope, id).await?;
    if inspection.status != InspectionStatus::Scheduled {
        return Err(ApiError::conflict("already_completed", "this inspection is no longer open"));
    }
    for input in &body.items {
        if input.result == ItemResult::Pending {
            return Err(ApiError::BadRequest("a result cannot be pending".into()));
        }
        let updated =
            sqlx::query("UPDATE inspection_items SET result = $3, note = $4 WHERE id = $1 AND inspection_id = $2")
                .bind(input.item_id)
                .bind(id)
                .bind(input.result)
                .bind(&input.note)
                .execute(&mut *tx)
                .await?;
        if updated.rows_affected() == 0 {
            return Err(ApiError::BadRequest("item does not belong to this inspection".into()));
        }
    }
    let items = repo::items(&mut tx, id).await?;
    if items.iter().any(|i| i.result == ItemResult::Pending || (i.required && i.result == ItemResult::NotApplicable)) {
        return Err(ApiError::BadRequest("every item needs a result, and required items must pass or fail".into()));
    }
    let failed_items: Vec<&InspectionItem> = items.iter().filter(|i| i.result == ItemResult::Fail).collect();
    let failed = !failed_items.is_empty() || !body.defects.is_empty();
    let status = if failed { InspectionStatus::Failed } else { InspectionStatus::Passed };
    sqlx::query("UPDATE inspections SET status = $2, summary = $3, completed_at = now() WHERE id = $1")
        .bind(id)
        .bind(status)
        .bind(body.summary.trim())
        .execute(&mut *tx)
        .await?;
    let work_order =
        work_repo::find(&mut tx, crate::extract::Scope { inspector: None, ..scope }, inspection.work_order_id, false)
            .await?;
    if failed {
        let defects: Vec<(String, Severity)> = if body.defects.is_empty() {
            failed_items.iter().map(|i| (format!("Failed check: {}", i.label), Severity::Moderate)).collect()
        } else {
            body.defects.iter().map(|d| (d.description.trim().to_string(), d.severity)).collect()
        };
        for (description, severity) in defects {
            sqlx::query(
                "INSERT INTO defects (inspection_id, work_order_id, description, severity) VALUES ($1,$2,$3,$4)",
            )
            .bind(id)
            .bind(work_order.id)
            .bind(description)
            .bind(severity)
            .execute(&mut *tx)
            .await?;
        }
        sqlx::query(
            "UPDATE work_orders SET status = 'rework', version = version + 1, updated_at = now() WHERE id = $1",
        )
        .bind(work_order.id)
        .execute(&mut *tx)
        .await?;
    } else {
        sqlx::query(
            "UPDATE defects SET status = 'resolved', resolved_at = now() WHERE work_order_id = $1 AND status = 'open'",
        )
        .bind(work_order.id)
        .execute(&mut *tx)
        .await?;
    }
    let title = if failed { "Inspection failed: rework required" } else { "Inspection passed: approval needed" };
    support::notify_managers(
        &mut tx,
        work_order.department_id,
        "inspection_result",
        title,
        &work_order.reference,
        None,
    )
    .await?;
    support::audit(
        &mut tx,
        Some(scope.municipality),
        Some(actor.id),
        "inspection.completed",
        "work_order",
        work_order.id,
        json!({ "inspection_id": id, "result": status }),
    )
    .await?;
    let inspection = repo::find(&mut tx, scope, id).await?;
    let result = detail(&mut tx, inspection).await?;
    tx.commit().await?;
    Ok(result)
}

pub async fn cancel(state: &AppState, actor: &Actor, id: Uuid) -> ApiResult<InspectionDetail> {
    actor.require(Permission::ScheduleInspections)?;
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    repo::find(&mut tx, scope, id).await?;
    let changed = sqlx::query("UPDATE inspections SET status = 'cancelled' WHERE id = $1 AND status = 'scheduled'")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    if changed.rows_affected() == 0 {
        return Err(ApiError::conflict("already_completed", "this inspection is no longer open"));
    }
    support::audit(
        &mut tx,
        Some(scope.municipality),
        Some(actor.id),
        "inspection.cancelled",
        "inspection",
        id,
        json!({}),
    )
    .await?;
    let inspection = repo::find(&mut tx, scope, id).await?;
    let result = detail(&mut tx, inspection).await?;
    tx.commit().await?;
    Ok(result)
}

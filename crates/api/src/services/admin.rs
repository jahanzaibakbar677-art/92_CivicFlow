use crate::{
    dto::*,
    error::{ApiError, ApiResult},
    extract::Actor,
    models::*,
    repositories::{admin as repo, support},
    state::AppState,
};
use civicflow_core::Permission;
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

async fn ensure_department(conn: &mut PgConnection, municipality: Uuid, id: Uuid) -> ApiResult<()> {
    let ok: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM departments WHERE id = $1 AND municipality_id = $2 AND active)",
    )
    .bind(id)
    .bind(municipality)
    .fetch_one(conn)
    .await?;
    if ok {
        Ok(())
    } else {
        Err(ApiError::BadRequest("department is not available".into()))
    }
}

pub async fn create_municipality(
    state: &AppState,
    actor: &Actor,
    body: CreateMunicipalityRequest,
) -> ApiResult<Municipality> {
    actor.require(Permission::ManageMunicipalities)?;
    let timezone = body.timezone.unwrap_or_else(|| "UTC".into());
    let mut tx = state.db.begin().await?;
    let known: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM pg_timezone_names WHERE name = $1)")
        .bind(&timezone)
        .fetch_one(&mut *tx)
        .await?;
    if !known {
        return Err(ApiError::BadRequest("unknown timezone; use an IANA name such as Asia/Karachi".into()));
    }
    let created: Municipality = sqlx::query_as(&format!(
        "INSERT INTO municipalities (code, name, region, timezone, contact_email) VALUES ($1,$2,$3,$4,$5)
         RETURNING {}",
        repo::MUNICIPALITY_COLUMNS
    ))
    .bind(&body.code)
    .bind(body.name.trim())
    .bind(body.region.unwrap_or_default())
    .bind(timezone)
    .bind(&body.contact_email)
    .fetch_one(&mut *tx)
    .await?;
    support::audit(
        &mut tx,
        Some(created.id),
        Some(actor.id),
        "municipality.created",
        "municipality",
        created.id,
        json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}

pub async fn update_municipality(
    state: &AppState,
    actor: &Actor,
    body: UpdateMunicipalityRequest,
) -> ApiResult<Municipality> {
    actor.require(Permission::ManageAdminSettings)?;
    let id = actor.tenant()?;
    let mut tx = state.db.begin().await?;
    let updated: Municipality = sqlx::query_as(&format!(
        "UPDATE municipalities SET name = COALESCE($2, name), contact_email = COALESCE($3, contact_email),
            duplicate_radius_m = COALESCE($4, duplicate_radius_m),
            duplicate_window_days = COALESCE($5, duplicate_window_days),
            auto_escalation = COALESCE($6, auto_escalation), updated_at = now()
         WHERE id = $1 RETURNING {}",
        repo::MUNICIPALITY_COLUMNS
    ))
    .bind(id)
    .bind(body.name)
    .bind(body.contact_email)
    .bind(body.duplicate_radius_m)
    .bind(body.duplicate_window_days)
    .bind(body.auto_escalation)
    .fetch_one(&mut *tx)
    .await?;
    support::audit(
        &mut tx,
        Some(id),
        Some(actor.id),
        "municipality.settings_updated",
        "municipality",
        id,
        serde_json::to_value(&updated).unwrap_or_default(),
    )
    .await?;
    tx.commit().await?;
    Ok(updated)
}

pub async fn create_department(
    state: &AppState,
    actor: &Actor,
    body: CreateDepartmentRequest,
) -> ApiResult<Department> {
    actor.require(Permission::ManageDepartments)?;
    let municipality = actor.tenant()?;
    let mut tx = state.db.begin().await?;
    let created: Department = sqlx::query_as(&format!(
        "INSERT INTO departments (municipality_id, code, name, description) VALUES ($1,$2,$3,$4) RETURNING {}",
        repo::DEPARTMENT_COLUMNS
    ))
    .bind(municipality)
    .bind(&body.code)
    .bind(body.name.trim())
    .bind(body.description.unwrap_or_default())
    .fetch_one(&mut *tx)
    .await?;
    support::audit(
        &mut tx,
        Some(municipality),
        Some(actor.id),
        "department.created",
        "department",
        created.id,
        json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}

pub async fn update_department(
    state: &AppState,
    actor: &Actor,
    id: Uuid,
    body: UpdateDepartmentRequest,
) -> ApiResult<Department> {
    actor.require(Permission::ManageDepartments)?;
    let municipality = actor.tenant()?;
    let mut tx = state.db.begin().await?;
    let updated: Department = sqlx::query_as(&format!(
        "UPDATE departments SET name = COALESCE($3, name), description = COALESCE($4, description),
            active = COALESCE($5, active) WHERE id = $1 AND municipality_id = $2 RETURNING {}",
        repo::DEPARTMENT_COLUMNS
    ))
    .bind(id)
    .bind(municipality)
    .bind(body.name)
    .bind(body.description)
    .bind(body.active)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound("department"))?;
    support::audit(
        &mut tx,
        Some(municipality),
        Some(actor.id),
        "department.updated",
        "department",
        id,
        json!({ "active": updated.active }),
    )
    .await?;
    tx.commit().await?;
    Ok(updated)
}

pub async fn create_category(state: &AppState, actor: &Actor, body: CreateCategoryRequest) -> ApiResult<Category> {
    actor.require(Permission::ManageDepartments)?;
    let municipality = actor.tenant()?;
    if body.sla_resolution_hours < body.sla_response_hours {
        return Err(ApiError::BadRequest("resolution SLA cannot be shorter than response SLA".into()));
    }
    let mut tx = state.db.begin().await?;
    ensure_department(&mut tx, municipality, body.department_id).await?;
    let created: Category = sqlx::query_as(&format!(
        "INSERT INTO service_categories (municipality_id, department_id, code, name, default_priority,
            sla_response_hours, sla_resolution_hours) VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING {}",
        repo::CATEGORY_COLUMNS
    ))
    .bind(municipality)
    .bind(body.department_id)
    .bind(&body.code)
    .bind(body.name.trim())
    .bind(body.default_priority)
    .bind(body.sla_response_hours)
    .bind(body.sla_resolution_hours)
    .fetch_one(&mut *tx)
    .await?;
    support::audit(&mut tx, Some(municipality), Some(actor.id), "category.created", "category", created.id, json!({}))
        .await?;
    tx.commit().await?;
    Ok(created)
}

/// SLA changes apply to new and re-triaged requests, not retroactively.
pub async fn update_category(
    state: &AppState,
    actor: &Actor,
    id: Uuid,
    body: UpdateCategoryRequest,
) -> ApiResult<Category> {
    actor.require(Permission::ManageDepartments)?;
    let municipality = actor.tenant()?;
    let mut tx = state.db.begin().await?;
    if let Some(department) = body.department_id {
        ensure_department(&mut tx, municipality, department).await?;
    }
    let updated: Category = sqlx::query_as(&format!(
        "UPDATE service_categories SET department_id = COALESCE($3, department_id), name = COALESCE($4, name),
            default_priority = COALESCE($5, default_priority), sla_response_hours = COALESCE($6, sla_response_hours),
            sla_resolution_hours = COALESCE($7, sla_resolution_hours), active = COALESCE($8, active)
         WHERE id = $1 AND municipality_id = $2 RETURNING {}",
        repo::CATEGORY_COLUMNS
    ))
    .bind(id)
    .bind(municipality)
    .bind(body.department_id)
    .bind(body.name)
    .bind(body.default_priority)
    .bind(body.sla_response_hours)
    .bind(body.sla_resolution_hours)
    .bind(body.active)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound("category"))?;
    support::audit(&mut tx, Some(municipality), Some(actor.id), "category.updated", "category", id, json!({})).await?;
    tx.commit().await?;
    Ok(updated)
}

pub async fn create_coverage_area(
    state: &AppState,
    actor: &Actor,
    body: CreateCoverageAreaRequest,
) -> ApiResult<CoverageArea> {
    actor.require(Permission::ManageDepartments)?;
    let municipality = actor.tenant()?;
    if body.min_lat >= body.max_lat || body.min_lng >= body.max_lng {
        return Err(ApiError::BadRequest("minimum coordinates must be below maximum coordinates".into()));
    }
    let mut tx = state.db.begin().await?;
    ensure_department(&mut tx, municipality, body.department_id).await?;
    let created: CoverageArea = sqlx::query_as(&format!(
        "INSERT INTO coverage_areas (municipality_id, department_id, name, min_lat, max_lat, min_lng, max_lng)
         VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING {}",
        repo::COVERAGE_COLUMNS
    ))
    .bind(municipality)
    .bind(body.department_id)
    .bind(body.name.trim())
    .bind(body.min_lat)
    .bind(body.max_lat)
    .bind(body.min_lng)
    .bind(body.max_lng)
    .fetch_one(&mut *tx)
    .await?;
    support::audit(
        &mut tx,
        Some(municipality),
        Some(actor.id),
        "coverage_area.created",
        "coverage_area",
        created.id,
        json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}

pub async fn delete_coverage_area(state: &AppState, actor: &Actor, id: Uuid) -> ApiResult<()> {
    actor.require(Permission::ManageDepartments)?;
    let municipality = actor.tenant()?;
    let mut tx = state.db.begin().await?;
    let result = sqlx::query("DELETE FROM coverage_areas WHERE id = $1 AND municipality_id = $2")
        .bind(id)
        .bind(municipality)
        .execute(&mut *tx)
        .await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::NotFound("coverage area"));
    }
    support::audit(
        &mut tx,
        Some(municipality),
        Some(actor.id),
        "coverage_area.deleted",
        "coverage_area",
        id,
        json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

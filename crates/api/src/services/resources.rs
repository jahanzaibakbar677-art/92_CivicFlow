use crate::{
    dto::*,
    error::{ApiError, ApiResult},
    extract::Actor,
    models::*,
    repositories::{resources as repo, support, work_orders as work_repo},
    state::AppState,
};
use chrono::Utc;
use civicflow_core::{finance, EquipmentStatus, Permission};
use serde_json::json;
use uuid::Uuid;

pub async fn create_equipment(state: &AppState, actor: &Actor, body: CreateEquipmentRequest) -> ApiResult<Equipment> {
    actor.require(Permission::ManageResources)?;
    actor.require_department(body.department_id)?;
    let municipality = actor.tenant()?;
    let mut tx = state.db.begin().await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO equipment (municipality_id, department_id, asset_tag, name, kind) VALUES ($1,$2,$3,$4,$5) RETURNING id",
    )
    .bind(municipality)
    .bind(body.department_id)
    .bind(body.asset_tag.trim())
    .bind(body.name.trim())
    .bind(body.kind.trim())
    .fetch_one(&mut *tx)
    .await?;
    support::audit(&mut tx, Some(municipality), Some(actor.id), "equipment.created", "equipment", id, json!({}))
        .await?;
    let item = repo::equipment(&mut tx, municipality, None, id, false).await?.ok_or(ApiError::NotFound("equipment"))?;
    tx.commit().await?;
    Ok(item)
}

pub async fn update_equipment(
    state: &AppState,
    actor: &Actor,
    id: Uuid,
    body: UpdateEquipmentRequest,
) -> ApiResult<Equipment> {
    actor.require(Permission::ManageResources)?;
    let municipality = actor.tenant()?;
    let mut tx = state.db.begin().await?;
    repo::equipment(&mut tx, municipality, actor.department_scope(), id, true)
        .await?
        .ok_or(ApiError::NotFound("equipment"))?;
    if body.status.is_some_and(|s| s != EquipmentStatus::Available) {
        let booked: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM equipment_bookings WHERE equipment_id = $1 AND upper(period) > now())",
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
        if booked {
            return Err(ApiError::conflict("has_bookings", "the equipment has current or future bookings"));
        }
    }
    sqlx::query("UPDATE equipment SET name = COALESCE($2, name), status = COALESCE($3, status) WHERE id = $1")
        .bind(id)
        .bind(body.name)
        .bind(body.status)
        .execute(&mut *tx)
        .await?;
    support::audit(
        &mut tx,
        Some(municipality),
        Some(actor.id),
        "equipment.updated",
        "equipment",
        id,
        json!({ "status": body.status }),
    )
    .await?;
    let item = repo::equipment(&mut tx, municipality, None, id, false).await?.ok_or(ApiError::NotFound("equipment"))?;
    tx.commit().await?;
    Ok(item)
}

/// Records maintenance; a non-zero cost is charged to the owning department.
pub async fn add_maintenance(
    state: &AppState,
    actor: &Actor,
    id: Uuid,
    body: CreateMaintenanceRequest,
) -> ApiResult<Maintenance> {
    actor.require(Permission::ManageResources)?;
    let municipality = actor.tenant()?;
    let mut tx = state.db.begin().await?;
    let item = repo::equipment(&mut tx, municipality, actor.department_scope(), id, true)
        .await?
        .ok_or(ApiError::NotFound("equipment"))?;
    let record: Maintenance = sqlx::query_as(
        "INSERT INTO equipment_maintenance (equipment_id, performed_on, description, cost_cents, recorded_by)
         VALUES ($1,$2,$3,$4,$5) RETURNING id, equipment_id, performed_on, description, cost_cents",
    )
    .bind(id)
    .bind(body.performed_on)
    .bind(body.description.trim())
    .bind(body.cost_cents)
    .bind(actor.id)
    .fetch_one(&mut *tx)
    .await?;
    if body.cost_cents > 0 {
        sqlx::query(
            "INSERT INTO expenditures (municipality_id, department_id, category, amount_cents, description, incurred_on, recorded_by)
             VALUES ($1,$2,'equipment',$3,$4,$5,$6)",
        )
        .bind(municipality)
        .bind(item.department_id)
        .bind(body.cost_cents)
        .bind(format!("Maintenance of {}", item.asset_tag))
        .bind(body.performed_on)
        .bind(actor.id)
        .execute(&mut *tx)
        .await?;
    }
    support::audit(
        &mut tx,
        Some(municipality),
        Some(actor.id),
        "equipment.maintenance_recorded",
        "equipment",
        id,
        json!({ "cost_cents": body.cost_cents }),
    )
    .await?;
    tx.commit().await?;
    Ok(record)
}

pub async fn book(
    state: &AppState,
    actor: &Actor,
    work_order_id: Uuid,
    body: CreateBookingRequest,
) -> ApiResult<Booking> {
    actor.require(Permission::ManageWorkOrders)?;
    if body.ends_at <= body.starts_at || body.ends_at <= Utc::now() {
        return Err(ApiError::BadRequest("the period must end after it starts and in the future".into()));
    }
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    let work_order = work_repo::find(&mut tx, scope, work_order_id, true).await?;
    if work_order.status.is_terminal() {
        return Err(ApiError::conflict("not_editable", "the work order is finished"));
    }
    let item = repo::equipment(&mut tx, scope.municipality, Some(work_order.department_id), body.equipment_id, true)
        .await?
        .ok_or_else(|| ApiError::BadRequest("equipment does not belong to this department".into()))?;
    if item.status != EquipmentStatus::Available {
        return Err(ApiError::conflict("unavailable", format!("equipment is {}", item.status)));
    }
    // Overlaps are rejected by the exclusion constraint.
    let booking: Booking = sqlx::query_as(&format!(
        "INSERT INTO equipment_bookings (municipality_id, equipment_id, work_order_id, period)
         VALUES ($1,$2,$3,tstzrange($4,$5)) RETURNING {}",
        repo::BOOKING_COLUMNS
    ))
    .bind(scope.municipality)
    .bind(item.id)
    .bind(work_order_id)
    .bind(body.starts_at)
    .bind(body.ends_at)
    .fetch_one(&mut *tx)
    .await?;
    support::audit(
        &mut tx,
        Some(scope.municipality),
        Some(actor.id),
        "equipment.booked",
        "work_order",
        work_order_id,
        json!({ "equipment_id": item.id }),
    )
    .await?;
    tx.commit().await?;
    Ok(booking)
}

pub async fn create_material(state: &AppState, actor: &Actor, body: CreateMaterialRequest) -> ApiResult<Material> {
    actor.require(Permission::ManageResources)?;
    let municipality = actor.tenant()?;
    let mut tx = state.db.begin().await?;
    let created: Material = sqlx::query_as(&format!(
        "INSERT INTO materials (municipality_id, sku, name, unit, unit_cost_cents, stock_quantity)
         VALUES ($1,$2,$3,$4,$5,$6) RETURNING {}",
        repo::MATERIAL_COLUMNS
    ))
    .bind(municipality)
    .bind(body.sku.trim())
    .bind(body.name.trim())
    .bind(body.unit.trim())
    .bind(body.unit_cost_cents)
    .bind(body.stock_quantity)
    .fetch_one(&mut *tx)
    .await?;
    support::audit(&mut tx, Some(municipality), Some(actor.id), "material.created", "material", created.id, json!({}))
        .await?;
    tx.commit().await?;
    Ok(created)
}

pub async fn update_material(
    state: &AppState,
    actor: &Actor,
    id: Uuid,
    body: UpdateMaterialRequest,
) -> ApiResult<Material> {
    actor.require(Permission::ManageResources)?;
    let municipality = actor.tenant()?;
    let mut tx = state.db.begin().await?;
    let updated: Material = sqlx::query_as(&format!(
        "UPDATE materials SET unit_cost_cents = COALESCE($3, unit_cost_cents), stock_quantity = stock_quantity + $4
         WHERE id = $1 AND municipality_id = $2 RETURNING {}",
        repo::MATERIAL_COLUMNS
    ))
    .bind(id)
    .bind(municipality)
    .bind(body.unit_cost_cents)
    .bind(body.restock_quantity.unwrap_or(0))
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::NotFound("material"))?;
    support::audit(
        &mut tx,
        Some(municipality),
        Some(actor.id),
        "material.updated",
        "material",
        id,
        json!({ "unit_cost_cents": body.unit_cost_cents, "restock": body.restock_quantity }),
    )
    .await?;
    tx.commit().await?;
    Ok(updated)
}

pub async fn set_requirements(
    state: &AppState,
    actor: &Actor,
    work_order_id: Uuid,
    body: SetRequirementsRequest,
) -> ApiResult<Vec<ResourceLine>> {
    actor.require(Permission::ManageWorkOrders)?;
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    let work_order = work_repo::find(&mut tx, scope, work_order_id, true).await?;
    if work_order.status.is_terminal() {
        return Err(ApiError::conflict("not_editable", "the work order is finished"));
    }
    sqlx::query("DELETE FROM material_requirements WHERE work_order_id = $1")
        .bind(work_order_id)
        .execute(&mut *tx)
        .await?;
    for item in &body.items {
        let inserted = sqlx::query(
            "INSERT INTO material_requirements (work_order_id, material_id, estimated_quantity, unit_cost_cents)
             SELECT $1, id, $3, unit_cost_cents FROM materials WHERE id = $2 AND municipality_id = $4",
        )
        .bind(work_order_id)
        .bind(item.material_id)
        .bind(item.estimated_quantity)
        .bind(scope.municipality)
        .execute(&mut *tx)
        .await?;
        if inserted.rows_affected() == 0 {
            return Err(ApiError::BadRequest("unknown material".into()));
        }
    }
    support::audit(
        &mut tx,
        Some(scope.municipality),
        Some(actor.id),
        "work_order.requirements_set",
        "work_order",
        work_order_id,
        json!({}),
    )
    .await?;
    let lines = repo::resource_lines(&mut tx, work_order_id).await?;
    tx.commit().await?;
    Ok(lines)
}

/// Takes stock and books the cost in one transaction.
pub async fn record_usage(
    state: &AppState,
    actor: &Actor,
    work_order_id: Uuid,
    body: RecordUsageRequest,
) -> ApiResult<Vec<ResourceLine>> {
    actor.require(Permission::RecordUsage)?;
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    let work_order = work_repo::find(&mut tx, scope, work_order_id, true).await?;
    if !work_order.status.is_active() {
        return Err(ApiError::conflict("not_started", "materials can only be used while work is under way"));
    }
    // The stock condition is part of the UPDATE, so concurrent usage cannot oversell.
    let taken: Option<(i64, String)> = sqlx::query_as(
        "UPDATE materials SET stock_quantity = stock_quantity - $3
         WHERE id = $1 AND municipality_id = $2 AND stock_quantity >= $3 RETURNING unit_cost_cents, name",
    )
    .bind(body.material_id)
    .bind(scope.municipality)
    .bind(body.quantity)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((unit_cost, name)) = taken else {
        return Err(ApiError::conflict("insufficient_stock", "unknown material or not enough stock"));
    };
    sqlx::query("INSERT INTO material_usage (work_order_id, material_id, quantity, unit_cost_cents, recorded_by) VALUES ($1,$2,$3,$4,$5)")
        .bind(work_order_id)
        .bind(body.material_id)
        .bind(body.quantity)
        .bind(unit_cost)
        .bind(actor.id)
        .execute(&mut *tx)
        .await?;
    let amount = finance::line_cost_cents(body.quantity, unit_cost)
        .ok_or_else(|| ApiError::BadRequest("cost is out of range".into()))?;
    sqlx::query(
        "INSERT INTO expenditures (municipality_id, department_id, work_order_id, category, amount_cents, description, recorded_by)
         VALUES ($1,$2,$3,'material',$4,$5,$6)",
    )
    .bind(scope.municipality)
    .bind(work_order.department_id)
    .bind(work_order_id)
    .bind(amount)
    .bind(format!("{} x {name}", body.quantity))
    .bind(actor.id)
    .execute(&mut *tx)
    .await?;
    support::audit(
        &mut tx,
        Some(scope.municipality),
        Some(actor.id),
        "material.used",
        "work_order",
        work_order_id,
        json!({ "material_id": body.material_id, "quantity": body.quantity }),
    )
    .await?;
    let lines = repo::resource_lines(&mut tx, work_order_id).await?;
    tx.commit().await?;
    Ok(lines)
}

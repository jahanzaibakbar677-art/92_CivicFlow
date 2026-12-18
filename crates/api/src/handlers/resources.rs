use super::{created, ok, Created, Reply};
use crate::{
    dto::*,
    error::{ApiError, ApiResult},
    extract::{Actor, ApiPath, ValidJson, ValidQuery},
    models::*,
    pagination::{fetch_page, Paged},
    repositories::{resources as repo, work_orders as work_repo},
    services::resources as service,
    state::AppState,
};
use axum::extract::State;
use civicflow_core::Permission;
use sqlx::{pool::PoolConnection, Postgres};
use uuid::Uuid;

async fn visible_equipment(s: &AppState, actor: &Actor, id: Uuid) -> ApiResult<PoolConnection<Postgres>> {
    actor.require(Permission::ViewResources)?;
    let mut conn = s.db.acquire().await?;
    repo::equipment(&mut conn, actor.tenant()?, actor.department_scope(), id, false)
        .await?
        .ok_or(ApiError::NotFound("equipment"))?;
    Ok(conn)
}

#[utoipa::path(get, path = "/equipment", tag = "resources", params(EquipmentQuery), responses((status = 200, body = Paged<Equipment>)))]
pub async fn list_equipment(
    State(s): State<AppState>,
    actor: Actor,
    ValidQuery(q): ValidQuery<EquipmentQuery>,
) -> Reply<Paged<Equipment>> {
    actor.require(Permission::ViewResources)?;
    let (municipality, own, status, department) =
        (actor.tenant()?, actor.department_scope(), q.status, q.department_id);
    let page = fetch_page(
        &s.db,
        repo::EQUIPMENT_COLUMNS,
        move |b| {
            b.push("FROM equipment e WHERE e.municipality_id = ").push_bind(municipality);
            if let Some(v) = own {
                b.push(" AND e.department_id = ").push_bind(v);
            }
            if let Some(v) = department {
                b.push(" AND e.department_id = ").push_bind(v);
            }
            if let Some(v) = status {
                b.push(" AND e.status = ").push_bind(v);
            }
        },
        &[("asset_tag", "e.asset_tag"), ("name", "e.name"), ("status", "e.status")],
        q.spec(),
    )
    .await?;
    ok(page)
}

#[utoipa::path(post, path = "/equipment", tag = "resources", request_body = CreateEquipmentRequest, responses((status = 201, body = Equipment)))]
pub async fn create_equipment(
    State(s): State<AppState>,
    actor: Actor,
    ValidJson(body): ValidJson<CreateEquipmentRequest>,
) -> Created<Equipment> {
    created(service::create_equipment(&s, &actor, body).await?)
}

#[utoipa::path(patch, path = "/equipment/{id}", tag = "resources", params(("id" = Uuid, Path)), request_body = UpdateEquipmentRequest,
    responses((status = 200, body = Equipment)))]
pub async fn update_equipment(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<UpdateEquipmentRequest>,
) -> Reply<Equipment> {
    ok(service::update_equipment(&s, &actor, id, body).await?)
}

#[utoipa::path(get, path = "/equipment/{id}/maintenance", tag = "resources", params(("id" = Uuid, Path)), responses((status = 200, body = Vec<Maintenance>)))]
pub async fn maintenance(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
) -> Reply<Vec<Maintenance>> {
    let mut conn = visible_equipment(&s, &actor, id).await?;
    let rows = sqlx::query_as(
        "SELECT id, equipment_id, performed_on, description, cost_cents FROM equipment_maintenance
         WHERE equipment_id = $1 ORDER BY performed_on DESC",
    )
    .bind(id)
    .fetch_all(&mut *conn)
    .await
    .map_err(ApiError::from)?;
    ok(rows)
}

#[utoipa::path(post, path = "/equipment/{id}/maintenance", tag = "resources", params(("id" = Uuid, Path)),
    request_body = CreateMaintenanceRequest, responses((status = 201, body = Maintenance)))]
pub async fn add_maintenance(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<CreateMaintenanceRequest>,
) -> Created<Maintenance> {
    created(service::add_maintenance(&s, &actor, id, body).await?)
}

#[utoipa::path(get, path = "/equipment/{id}/bookings", tag = "resources", params(("id" = Uuid, Path)), responses((status = 200, body = Vec<Booking>)))]
pub async fn bookings(State(s): State<AppState>, actor: Actor, ApiPath(id): ApiPath<Uuid>) -> Reply<Vec<Booking>> {
    let mut conn = visible_equipment(&s, &actor, id).await?;
    let rows = sqlx::query_as(&format!(
        "SELECT {} FROM equipment_bookings WHERE equipment_id = $1 ORDER BY lower(period)",
        repo::BOOKING_COLUMNS
    ))
    .bind(id)
    .fetch_all(&mut *conn)
    .await
    .map_err(ApiError::from)?;
    ok(rows)
}

/// Reserve equipment for a work order; overlaps return 409.
#[utoipa::path(post, path = "/work-orders/{id}/equipment-bookings", tag = "resources", params(("id" = Uuid, Path)),
    request_body = CreateBookingRequest, responses((status = 201, body = Booking)))]
pub async fn book(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<CreateBookingRequest>,
) -> Created<Booking> {
    created(service::book(&s, &actor, id, body).await?)
}

#[utoipa::path(get, path = "/materials", tag = "resources", params(PageQuery), responses((status = 200, body = Paged<Material>)))]
pub async fn list_materials(
    State(s): State<AppState>,
    actor: Actor,
    ValidQuery(q): ValidQuery<PageQuery>,
) -> Reply<Paged<Material>> {
    actor.require(Permission::ViewResources)?;
    let municipality = actor.tenant()?;
    let page = fetch_page(
        &s.db,
        repo::MATERIAL_COLUMNS,
        move |b| {
            b.push("FROM materials WHERE municipality_id = ").push_bind(municipality);
        },
        &[("name", "name"), ("sku", "sku"), ("stock_quantity", "stock_quantity")],
        q.spec(),
    )
    .await?;
    ok(page)
}

#[utoipa::path(post, path = "/materials", tag = "resources", request_body = CreateMaterialRequest, responses((status = 201, body = Material)))]
pub async fn create_material(
    State(s): State<AppState>,
    actor: Actor,
    ValidJson(body): ValidJson<CreateMaterialRequest>,
) -> Created<Material> {
    created(service::create_material(&s, &actor, body).await?)
}

#[utoipa::path(patch, path = "/materials/{id}", tag = "resources", params(("id" = Uuid, Path)), request_body = UpdateMaterialRequest,
    responses((status = 200, body = Material)))]
pub async fn update_material(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<UpdateMaterialRequest>,
) -> Reply<Material> {
    ok(service::update_material(&s, &actor, id, body).await?)
}

/// Estimated against actual material usage.
#[utoipa::path(get, path = "/work-orders/{id}/materials", tag = "resources", params(("id" = Uuid, Path)), responses((status = 200, body = Vec<ResourceLine>)))]
pub async fn resource_lines(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
) -> Reply<Vec<ResourceLine>> {
    actor.require(Permission::ViewResources)?;
    let mut conn = s.db.acquire().await.map_err(ApiError::from)?;
    work_repo::find(&mut conn, actor.scope()?, id, false).await?;
    ok(repo::resource_lines(&mut conn, id).await.map_err(ApiError::from)?)
}

#[utoipa::path(put, path = "/work-orders/{id}/materials", tag = "resources", params(("id" = Uuid, Path)),
    request_body = SetRequirementsRequest, responses((status = 200, body = Vec<ResourceLine>)))]
pub async fn set_requirements(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<SetRequirementsRequest>,
) -> Reply<Vec<ResourceLine>> {
    ok(service::set_requirements(&s, &actor, id, body).await?)
}

#[utoipa::path(post, path = "/work-orders/{id}/material-usage", tag = "resources", params(("id" = Uuid, Path)),
    request_body = RecordUsageRequest, responses((status = 201, body = Vec<ResourceLine>)))]
pub async fn record_usage(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<RecordUsageRequest>,
) -> Created<Vec<ResourceLine>> {
    created(service::record_usage(&s, &actor, id, body).await?)
}

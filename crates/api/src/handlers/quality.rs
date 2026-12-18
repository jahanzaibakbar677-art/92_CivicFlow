use super::{created, ok, Created, Reply};
use crate::{
    dto::*,
    error::ApiError,
    extract::{Actor, ApiPath, ValidJson, ValidQuery},
    models::*,
    pagination::{fetch_page, Paged},
    repositories::{quality as repo, work_orders as work_repo},
    services::quality as service,
    state::AppState,
};
use axum::extract::State;
use civicflow_core::Permission;
use uuid::Uuid;

#[utoipa::path(get, path = "/inspections", tag = "inspections", params(InspectionQuery), responses((status = 200, body = Paged<Inspection>)))]
pub async fn list(
    State(s): State<AppState>,
    actor: Actor,
    ValidQuery(q): ValidQuery<InspectionQuery>,
) -> Reply<Paged<Inspection>> {
    actor.require(Permission::ViewInspections)?;
    let (scope, status, work_order) = (actor.scope()?, q.status, q.work_order_id);
    let page = fetch_page(
        &s.db,
        repo::INSPECTION_COLUMNS,
        move |b| {
            repo::push_visible(b, scope);
            if let Some(v) = status {
                b.push(" AND i.status = ").push_bind(v);
            }
            if let Some(v) = work_order {
                b.push(" AND i.work_order_id = ").push_bind(v);
            }
        },
        &[("scheduled_at", "i.scheduled_at"), ("status", "i.status")],
        q.spec(),
    )
    .await?;
    ok(page)
}

#[utoipa::path(get, path = "/inspections/{id}", tag = "inspections", params(("id" = Uuid, Path)), responses((status = 200, body = InspectionDetail)))]
pub async fn get(State(s): State<AppState>, actor: Actor, ApiPath(id): ApiPath<Uuid>) -> Reply<InspectionDetail> {
    actor.require(Permission::ViewInspections)?;
    let mut conn = s.db.acquire().await.map_err(ApiError::from)?;
    let inspection = repo::find(&mut conn, actor.scope()?, id).await?;
    ok(service::detail(&mut conn, inspection).await?)
}

/// Schedule an inspection with its checklist.
#[utoipa::path(post, path = "/work-orders/{id}/inspections", tag = "inspections", params(("id" = Uuid, Path)),
    request_body = ScheduleInspectionRequest, responses((status = 201, body = InspectionDetail)))]
pub async fn schedule(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<ScheduleInspectionRequest>,
) -> Created<InspectionDetail> {
    created(service::schedule(&s, &actor, id, body).await?)
}

#[utoipa::path(post, path = "/inspections/{id}/results", tag = "inspections", params(("id" = Uuid, Path)),
    request_body = InspectionResultRequest, responses((status = 200, body = InspectionDetail)))]
pub async fn record_result(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<InspectionResultRequest>,
) -> Reply<InspectionDetail> {
    ok(service::record_result(&s, &actor, id, body).await?)
}

#[utoipa::path(post, path = "/inspections/{id}/cancel", tag = "inspections", params(("id" = Uuid, Path)), responses((status = 200, body = InspectionDetail)))]
pub async fn cancel(State(s): State<AppState>, actor: Actor, ApiPath(id): ApiPath<Uuid>) -> Reply<InspectionDetail> {
    ok(service::cancel(&s, &actor, id).await?)
}

#[utoipa::path(get, path = "/work-orders/{id}/defects", tag = "inspections", params(("id" = Uuid, Path)), responses((status = 200, body = Vec<Defect>)))]
pub async fn defects(State(s): State<AppState>, actor: Actor, ApiPath(id): ApiPath<Uuid>) -> Reply<Vec<Defect>> {
    actor.require(Permission::ViewWorkOrders)?;
    let mut conn = s.db.acquire().await.map_err(ApiError::from)?;
    work_repo::find(&mut conn, actor.scope()?, id, false).await?;
    ok(repo::defects_of(&mut conn, "work_order_id", id).await.map_err(ApiError::from)?)
}

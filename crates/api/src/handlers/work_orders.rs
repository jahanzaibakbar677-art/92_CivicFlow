use super::{created, ok, Created, Reply};
use crate::{
    dto::*,
    error::{ApiError, ApiResult},
    extract::{Actor, ApiPath, ValidJson, ValidQuery},
    models::*,
    pagination::{fetch_page, Paged},
    repositories::{insight, work_orders as repo},
    services::work_orders as service,
    state::AppState,
};
use axum::extract::State;
use civicflow_core::Permission;
use sqlx::{pool::PoolConnection, Postgres};
use uuid::Uuid;

async fn visible(s: &AppState, actor: &Actor, id: Uuid) -> ApiResult<(PoolConnection<Postgres>, WorkOrder)> {
    actor.require(Permission::ViewWorkOrders)?;
    let mut conn = s.db.acquire().await?;
    let work_order = repo::find(&mut conn, actor.scope()?, id, false).await?;
    Ok((conn, work_order))
}

#[utoipa::path(get, path = "/work-orders", tag = "work orders", params(WorkOrderQuery), responses((status = 200, body = Paged<WorkOrder>)))]
pub async fn list(
    State(s): State<AppState>,
    actor: Actor,
    ValidQuery(q): ValidQuery<WorkOrderQuery>,
) -> Reply<Paged<WorkOrder>> {
    actor.require(Permission::ViewWorkOrders)?;
    let scope = actor.scope()?;
    let (status, department, search) = (q.status, q.department_id, q.q.clone().map(|v| format!("%{v}%")));
    let page = fetch_page(
        &s.db,
        repo::COLUMNS,
        move |b| {
            b.push("FROM work_orders w");
            repo::push_scope(b, scope);
            if let Some(v) = status {
                b.push(" AND w.status = ").push_bind(v);
            }
            if let Some(v) = department {
                b.push(" AND w.department_id = ").push_bind(v);
            }
            if let Some(v) = &search {
                b.push(" AND (w.reference ILIKE ")
                    .push_bind(v.clone())
                    .push(" OR w.title ILIKE ")
                    .push_bind(v.clone())
                    .push(")");
            }
        },
        &[("created_at", "w.created_at"), ("planned_start", "w.planned_start"), ("status", "w.status")],
        q.spec(),
    )
    .await?;
    ok(page)
}

/// Create a work order, optionally from one or more approved requests.
#[utoipa::path(post, path = "/work-orders", tag = "work orders", request_body = CreateWorkOrderRequest,
    responses((status = 201, body = WorkOrderDetail)))]
pub async fn create(
    State(s): State<AppState>,
    actor: Actor,
    ValidJson(body): ValidJson<CreateWorkOrderRequest>,
) -> Created<WorkOrderDetail> {
    created(service::create(&s, &actor, body).await?)
}

#[utoipa::path(get, path = "/work-orders/{id}", tag = "work orders", params(("id" = Uuid, Path)), responses((status = 200, body = WorkOrderDetail)))]
pub async fn get(State(s): State<AppState>, actor: Actor, ApiPath(id): ApiPath<Uuid>) -> Reply<WorkOrderDetail> {
    let (mut conn, work_order) = visible(&s, &actor, id).await?;
    ok(service::detail(&mut conn, work_order).await?)
}

#[utoipa::path(patch, path = "/work-orders/{id}", tag = "work orders", params(("id" = Uuid, Path)), request_body = UpdateWorkOrderRequest,
    responses((status = 200, body = WorkOrderDetail)))]
pub async fn update(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<UpdateWorkOrderRequest>,
) -> Reply<WorkOrderDetail> {
    ok(service::update(&s, &actor, id, body).await?)
}

/// Schedule, start, hold or cancel.
#[utoipa::path(post, path = "/work-orders/{id}/status", tag = "work orders", params(("id" = Uuid, Path)), request_body = ChangeWorkOrderStatus,
    responses((status = 200, body = WorkOrderDetail)))]
pub async fn change_status(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<ChangeWorkOrderStatus>,
) -> Reply<WorkOrderDetail> {
    ok(service::change_status(&s, &actor, id, body).await?)
}

#[utoipa::path(post, path = "/work-orders/{id}/requests", tag = "work orders", params(("id" = Uuid, Path)), request_body = LinkWorkOrderRequests,
    responses((status = 200, body = WorkOrderDetail)))]
pub async fn link_requests(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<LinkWorkOrderRequests>,
) -> Reply<WorkOrderDetail> {
    ok(service::link(&s, &actor, id, body).await?)
}

#[utoipa::path(post, path = "/work-orders/{id}/tasks", tag = "work orders", params(("id" = Uuid, Path)), request_body = CreateTaskRequest,
    responses((status = 201, body = Task)))]
pub async fn add_task(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<CreateTaskRequest>,
) -> Created<Task> {
    created(service::add_task(&s, &actor, id, body).await?)
}

/// Update status, progress, time worked or assignee.
#[utoipa::path(patch, path = "/tasks/{id}", tag = "work orders", params(("id" = Uuid, Path)), request_body = UpdateTaskRequest,
    responses((status = 200, body = Task)))]
pub async fn update_task(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<UpdateTaskRequest>,
) -> Reply<Task> {
    ok(service::update_task(&s, &actor, id, body).await?)
}

#[utoipa::path(get, path = "/work-orders/{id}/progress", tag = "work orders", params(("id" = Uuid, Path)), responses((status = 200, body = Vec<Progress>)))]
pub async fn progress(State(s): State<AppState>, actor: Actor, ApiPath(id): ApiPath<Uuid>) -> Reply<Vec<Progress>> {
    let (mut conn, _) = visible(&s, &actor, id).await?;
    ok(repo::progress(&mut conn, id).await.map_err(ApiError::from)?)
}

#[utoipa::path(post, path = "/work-orders/{id}/progress", tag = "work orders", params(("id" = Uuid, Path)), request_body = CreateProgressRequest,
    responses((status = 201, body = Progress)))]
pub async fn add_progress(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<CreateProgressRequest>,
) -> Created<Progress> {
    created(service::add_progress(&s, &actor, id, body).await?)
}

#[utoipa::path(post, path = "/work-orders/{id}/submit-completion", tag = "work orders", params(("id" = Uuid, Path)),
    request_body = SubmitCompletionRequest, responses((status = 200, body = WorkOrderDetail)))]
pub async fn submit_completion(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<SubmitCompletionRequest>,
) -> Reply<WorkOrderDetail> {
    ok(service::submit_completion(&s, &actor, id, body).await?)
}

/// Send submitted work back with a reason.
#[utoipa::path(post, path = "/work-orders/{id}/rework", tag = "work orders", params(("id" = Uuid, Path)), request_body = ReworkRequest,
    responses((status = 200, body = WorkOrderDetail)))]
pub async fn rework(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<ReworkRequest>,
) -> Reply<WorkOrderDetail> {
    ok(service::request_rework(&s, &actor, id, body).await?)
}

/// Approve completion; resolves the linked requests.
#[utoipa::path(post, path = "/work-orders/{id}/approve", tag = "work orders", params(("id" = Uuid, Path)), request_body = VersionedRequest,
    responses((status = 200, body = WorkOrderDetail)))]
pub async fn approve(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<VersionedRequest>,
) -> Reply<WorkOrderDetail> {
    ok(service::approve(&s, &actor, id, body.version).await?)
}

/// Status, assignment and change history of one work order.
#[utoipa::path(get, path = "/work-orders/{id}/history", tag = "work orders", params(("id" = Uuid, Path)), responses((status = 200, body = Vec<AuditEntry>)))]
pub async fn history(State(s): State<AppState>, actor: Actor, ApiPath(id): ApiPath<Uuid>) -> Reply<Vec<AuditEntry>> {
    actor.require(Permission::ManageWorkOrders).or_else(|_| actor.require(Permission::ViewAudit))?;
    let (_, work_order) = visible(&s, &actor, id).await?;
    ok(insight::entity_history(&s.db, work_order.municipality_id, "work_order", id).await.map_err(ApiError::from)?)
}

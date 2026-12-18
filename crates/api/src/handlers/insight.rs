//! Analytics, audit log, notifications and department updates.
use super::{created, ok, Created, Reply};
use crate::{
    dto::*,
    error::{ApiError, ApiResult},
    extract::{Actor, ApiPath, ValidJson, ValidQuery},
    models::*,
    pagination::{fetch_page, Paged},
    repositories::{communication as comm_repo, insight as repo},
    services::communication as comm,
    state::AppState,
};
use axum::extract::State;
use civicflow_core::Permission;
use uuid::Uuid;

fn window(actor: &Actor, q: &PeriodQuery) -> ApiResult<repo::Window> {
    actor.require(Permission::ViewAnalytics)?;
    Ok(repo::Window { municipality: actor.tenant()?, department: actor.department_scope(), from: q.from, to: q.to })
}

macro_rules! analytics {
    ($fn_name:ident, $path:literal, $query:ident, $body:ty, $doc:literal) => {
        #[doc = $doc]
        #[utoipa::path(get, path = $path, tag = "analytics", params(PeriodQuery), responses((status = 200, body = $body)))]
        pub async fn $fn_name(State(s): State<AppState>, actor: Actor, ValidQuery(q): ValidQuery<PeriodQuery>) -> Reply<$body> {
            ok(repo::$query(&s.db, window(&actor, &q)?).await.map_err(ApiError::from)?)
        }
    };
}

analytics!(requests, "/analytics/requests", requests, RequestBreakdown, "Requests by status and category.");
analytics!(
    performance,
    "/analytics/performance",
    performance,
    PerformanceStats,
    "Resolution time, overdue count and SLA compliance."
);
analytics!(
    departments,
    "/analytics/departments",
    department_load,
    Vec<DepartmentLoad>,
    "Current workload per department."
);
analytics!(work_orders, "/analytics/work-orders", work_orders, WorkOrderStats, "Work order completion rate.");
analytics!(satisfaction, "/analytics/satisfaction", satisfaction, SatisfactionStats, "Citizen satisfaction ratings.");
analytics!(geography, "/analytics/geography", geography, Vec<GeoCell>, "Issue density on a grid of about 1 km.");

/// Append-only audit trail.
#[utoipa::path(get, path = "/audit-logs", tag = "audit", params(AuditQuery), responses((status = 200, body = Paged<AuditEntry>)))]
pub async fn audit_logs(
    State(s): State<AppState>,
    actor: Actor,
    ValidQuery(q): ValidQuery<AuditQuery>,
) -> Reply<Paged<AuditEntry>> {
    actor.require(Permission::ViewAudit)?;
    let municipality = actor.tenant()?;
    let (entity_type, entity_id, by, action) = (q.entity_type.clone(), q.entity_id, q.actor_id, q.action.clone());
    let page = fetch_page(
        &s.db,
        "id, actor_id, action, entity_type, entity_id, details, created_at",
        move |b| {
            b.push("FROM audit_logs WHERE municipality_id = ").push_bind(municipality);
            if let Some(v) = &entity_type {
                b.push(" AND entity_type = ").push_bind(v.clone());
            }
            if let Some(v) = entity_id {
                b.push(" AND entity_id = ").push_bind(v);
            }
            if let Some(v) = by {
                b.push(" AND actor_id = ").push_bind(v);
            }
            if let Some(v) = &action {
                b.push(" AND action = ").push_bind(v.clone());
            }
        },
        &[("id", "id")],
        q.spec(),
    )
    .await?;
    ok(page)
}

#[utoipa::path(get, path = "/notifications", tag = "communication", params(NotificationQuery), responses((status = 200, body = Paged<Notification>)))]
pub async fn notifications(
    State(s): State<AppState>,
    actor: Actor,
    ValidQuery(q): ValidQuery<NotificationQuery>,
) -> Reply<Paged<Notification>> {
    let (user, unread) = (actor.id, q.unread.unwrap_or(false));
    let page = fetch_page(
        &s.db,
        "id, kind, title, body, request_id, read_at, created_at",
        move |b| {
            b.push("FROM notifications WHERE user_id = ").push_bind(user);
            if unread {
                b.push(" AND read_at IS NULL");
            }
        },
        &[("created_at", "created_at")],
        q.spec(),
    )
    .await?;
    ok(page)
}

#[utoipa::path(post, path = "/notifications/{id}/read", tag = "communication", params(("id" = Uuid, Path)), responses((status = 200, body = CountResponse)))]
pub async fn mark_read(State(s): State<AppState>, actor: Actor, ApiPath(id): ApiPath<Uuid>) -> Reply<CountResponse> {
    let count = comm_repo::mark_read(&s.db, actor.id, Some(id)).await?;
    // Zero rows means "already read" for your own notification and "no such record" otherwise.
    if count == 0 && !comm_repo::owns_notification(&s.db, actor.id, id).await? {
        return Err(ApiError::NotFound("notification"));
    }
    ok(CountResponse { count })
}

#[utoipa::path(post, path = "/notifications/read-all", tag = "communication", responses((status = 200, body = CountResponse)))]
pub async fn mark_all_read(State(s): State<AppState>, actor: Actor) -> Reply<CountResponse> {
    ok(CountResponse { count: comm_repo::mark_read(&s.db, actor.id, None).await.map_err(ApiError::from)? })
}

#[utoipa::path(get, path = "/department-updates", tag = "communication", params(PageQuery), responses((status = 200, body = Paged<DepartmentUpdate>)))]
pub async fn updates(
    State(s): State<AppState>,
    actor: Actor,
    ValidQuery(q): ValidQuery<PageQuery>,
) -> Reply<Paged<DepartmentUpdate>> {
    let municipality = actor.tenant()?;
    let page = fetch_page(
        &s.db,
        "id, department_id, title, body, published_by, created_at",
        move |b| {
            b.push("FROM department_updates WHERE municipality_id = ").push_bind(municipality);
        },
        &[("created_at", "created_at")],
        q.spec(),
    )
    .await?;
    ok(page)
}

#[utoipa::path(post, path = "/department-updates", tag = "communication", request_body = CreateDepartmentUpdateRequest,
    responses((status = 201, body = DepartmentUpdate)))]
pub async fn publish_update(
    State(s): State<AppState>,
    actor: Actor,
    ValidJson(body): ValidJson<CreateDepartmentUpdateRequest>,
) -> Created<DepartmentUpdate> {
    created(comm::publish_update(&s, &actor, body).await?)
}

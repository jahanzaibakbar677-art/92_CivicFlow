use super::{created, ok, Created, Reply};
use crate::{
    dto::*,
    error::{ApiError, ApiResult},
    extract::{Actor, ApiPath, ValidJson, ValidQuery},
    models::*,
    pagination::{fetch_page, Paged},
    repositories::requests as repo,
    services::{requests as service, sla},
    state::AppState,
};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    Json,
};
use civicflow_core::{geo, Permission, Role};
use sqlx::PgConnection;
use uuid::Uuid;

/// Fetches a request through the actor's scope, or 404.
async fn visible(
    s: &AppState,
    actor: &Actor,
    id: Uuid,
) -> ApiResult<(sqlx::pool::PoolConnection<sqlx::Postgres>, ServiceRequest)> {
    actor.require(Permission::ViewRequests)?;
    let mut conn = s.db.acquire().await?;
    let request = repo::find(&mut conn as &mut PgConnection, actor.scope()?, id, false).await?;
    Ok((conn, request))
}

fn geo_filter(q: &RequestQuery) -> ApiResult<Option<(f64, f64, f64)>> {
    match (q.near_lat, q.near_lng, q.radius_m) {
        (None, None, None) => Ok(None),
        (Some(lat), Some(lng), Some(radius))
            if (-90.0..=90.0).contains(&lat)
                && (-180.0..=180.0).contains(&lng)
                && radius > 0.0
                && radius <= 100_000.0 =>
        {
            Ok(Some((lat, lng, radius)))
        }
        _ => {
            Err(ApiError::BadRequest("near_lat, near_lng and radius_m (up to 100000) must be supplied together".into()))
        }
    }
}

/// List requests visible to you, with filtering, sorting and pagination.
#[utoipa::path(get, path = "/requests", tag = "requests", params(RequestQuery), responses((status = 200, body = Paged<ServiceRequest>)))]
pub async fn list(
    State(s): State<AppState>,
    actor: Actor,
    ValidQuery(q): ValidQuery<RequestQuery>,
) -> Reply<Paged<ServiceRequest>> {
    actor.require(Permission::ViewRequests)?;
    let scope = actor.scope()?;
    let near = geo_filter(&q)?;
    let (status, priority, severity, category, department) =
        (q.status, q.priority, q.severity, q.category_id, q.department_id);
    let search = q.q.clone().map(|v| format!("%{v}%"));
    let (overdue, bbox) = (q.overdue, [q.min_lat, q.max_lat, q.min_lng, q.max_lng]);
    let page = fetch_page(
        &s.db,
        repo::COLUMNS,
        move |b| {
            b.push("FROM service_requests r");
            repo::push_scope(b, scope);
            if let Some(v) = status { b.push(" AND r.status = ").push_bind(v); }
            if let Some(v) = priority { b.push(" AND r.priority = ").push_bind(v); }
            if let Some(v) = severity { b.push(" AND r.severity = ").push_bind(v); }
            if let Some(v) = category { b.push(" AND r.category_id = ").push_bind(v); }
            if let Some(v) = department { b.push(" AND r.department_id = ").push_bind(v); }
            if let Some(v) = &search {
                b.push(" AND (r.reference ILIKE ").push_bind(v.clone());
                b.push(" OR r.title ILIKE ").push_bind(v.clone());
                b.push(" OR r.address ILIKE ").push_bind(v.clone()).push(")");
            }
            if let Some(v) = overdue {
                let clause = "(r.status NOT IN ('resolved','closed','rejected','cancelled','duplicate') AND r.resolution_due_at < now())";
                b.push(if v { " AND " } else { " AND NOT " }).push(clause);
            }
            for (clause, value) in ["r.latitude >= ", "r.latitude <= ", "r.longitude >= ", "r.longitude <= "].iter().zip(bbox) {
                if let Some(v) = value { b.push(" AND ").push(clause).push_bind(v); }
            }
            if let Some((lat, lng, radius)) = near {
                // Indexable box first, then the exact great-circle distance.
                let (a, z, w, e) = geo::bounding_box(lat, lng, radius);
                b.push(" AND r.latitude BETWEEN ").push_bind(a).push(" AND ").push_bind(z);
                b.push(" AND r.longitude BETWEEN ").push_bind(w).push(" AND ").push_bind(e);
                b.push(" AND 12742000 * asin(least(1, sqrt(power(sin(radians(r.latitude - ").push_bind(lat);
                b.push(") / 2), 2) + cos(radians(").push_bind(lat);
                b.push(")) * cos(radians(r.latitude)) * power(sin(radians(r.longitude - ").push_bind(lng);
                b.push(") / 2), 2)))) <= ").push_bind(radius);
            }
        },
        &[
            ("created_at", "r.created_at"),
            ("priority", "array_position(ARRAY['low','medium','high','urgent'], r.priority)"),
            ("resolution_due_at", "r.resolution_due_at"),
            ("status", "r.status"),
        ],
        q.spec(),
    )
    .await?;
    ok(page)
}

/// Report a problem. Send `Idempotency-Key` to make retries safe (200 on replay).
#[utoipa::path(post, path = "/requests", tag = "requests", request_body = CreateServiceRequest,
    params(("Idempotency-Key" = Option<String>, Header)),
    responses((status = 201, body = RequestDetail), (status = 200, body = RequestDetail)))]
pub async fn create(
    State(s): State<AppState>,
    actor: Actor,
    headers: HeaderMap,
    ValidJson(body): ValidJson<CreateServiceRequest>,
) -> ApiResult<(StatusCode, Json<RequestDetail>)> {
    let key = headers.get("idempotency-key").and_then(|v| v.to_str().ok()).map(str::to_string);
    let (detail, is_new) = service::create(&s, &actor, body, key).await?;
    Ok((if is_new { StatusCode::CREATED } else { StatusCode::OK }, Json(detail)))
}

#[utoipa::path(get, path = "/requests/{id}", tag = "requests", params(("id" = Uuid, Path)), responses((status = 200, body = RequestDetail)))]
pub async fn get(State(s): State<AppState>, actor: Actor, ApiPath(id): ApiPath<Uuid>) -> Reply<RequestDetail> {
    let (mut conn, request) = visible(&s, &actor, id).await?;
    ok(service::detail(&mut conn, request).await?)
}

/// Citizen edit while submitted or when information was requested.
#[utoipa::path(patch, path = "/requests/{id}", tag = "requests", params(("id" = Uuid, Path)), request_body = UpdateServiceRequest,
    responses((status = 200, body = RequestDetail)))]
pub async fn update(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<UpdateServiceRequest>,
) -> Reply<RequestDetail> {
    ok(service::update(&s, &actor, id, body).await?)
}

#[utoipa::path(post, path = "/requests/{id}/cancel", tag = "requests", params(("id" = Uuid, Path)), request_body = VersionedRequest,
    responses((status = 200, body = RequestDetail)))]
pub async fn cancel(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<VersionedRequest>,
) -> Reply<RequestDetail> {
    ok(service::cancel(&s, &actor, id, body.version).await?)
}

/// Categorise, prioritise and route.
#[utoipa::path(post, path = "/requests/{id}/triage", tag = "triage", params(("id" = Uuid, Path)), request_body = TriageRequest,
    responses((status = 200, body = RequestDetail)))]
pub async fn triage(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<TriageRequest>,
) -> Reply<RequestDetail> {
    ok(service::triage(&s, &actor, id, body).await?)
}

/// Approve, reject, ask for information, mark duplicate or close.
#[utoipa::path(post, path = "/requests/{id}/status", tag = "triage", params(("id" = Uuid, Path)), request_body = ChangeRequestStatus,
    responses((status = 200, body = RequestDetail)))]
pub async fn change_status(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<ChangeRequestStatus>,
) -> Reply<RequestDetail> {
    ok(service::change_status(&s, &actor, id, body).await?)
}

/// Status history. Citizens do not see which staff member acted.
#[utoipa::path(get, path = "/requests/{id}/history", tag = "requests", params(("id" = Uuid, Path)), responses((status = 200, body = Vec<StatusChange>)))]
pub async fn history(State(s): State<AppState>, actor: Actor, ApiPath(id): ApiPath<Uuid>) -> Reply<Vec<StatusChange>> {
    let (mut conn, _) = visible(&s, &actor, id).await?;
    ok(repo::history(&mut conn, id, actor.role == Role::Citizen).await.map_err(ApiError::from)?)
}

#[utoipa::path(get, path = "/requests/{id}/comments", tag = "requests", params(("id" = Uuid, Path)), responses((status = 200, body = Vec<Comment>)))]
pub async fn comments(State(s): State<AppState>, actor: Actor, ApiPath(id): ApiPath<Uuid>) -> Reply<Vec<Comment>> {
    let (mut conn, _) = visible(&s, &actor, id).await?;
    ok(repo::comments(&mut conn, id, actor.role != Role::Citizen).await.map_err(ApiError::from)?)
}

#[utoipa::path(post, path = "/requests/{id}/comments", tag = "requests", params(("id" = Uuid, Path)), request_body = CreateCommentRequest,
    responses((status = 201, body = Comment)))]
pub async fn add_comment(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<CreateCommentRequest>,
) -> Created<Comment> {
    created(service::add_comment(&s, &actor, id, body).await?)
}

#[utoipa::path(get, path = "/requests/{id}/attachments", tag = "requests", params(("id" = Uuid, Path)), responses((status = 200, body = Vec<Attachment>)))]
pub async fn attachments(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
) -> Reply<Vec<Attachment>> {
    let (mut conn, _) = visible(&s, &actor, id).await?;
    ok(repo::attachments(&mut conn, id).await.map_err(ApiError::from)?)
}

/// Register metadata for a file stored elsewhere; no bytes are uploaded here.
#[utoipa::path(post, path = "/requests/{id}/attachments", tag = "requests", params(("id" = Uuid, Path)), request_body = CreateAttachmentRequest,
    responses((status = 201, body = Attachment)))]
pub async fn add_attachment(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<CreateAttachmentRequest>,
) -> Created<Attachment> {
    created(service::add_attachment(&s, &actor, id, body).await?)
}

/// Open requests that may describe the same problem (staff only).
#[utoipa::path(get, path = "/requests/{id}/duplicates", tag = "triage", params(("id" = Uuid, Path)), responses((status = 200, body = Vec<DuplicateCandidate>)))]
pub async fn duplicates(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
) -> Reply<Vec<DuplicateCandidate>> {
    actor.require(Permission::TriageRequests)?;
    let (mut conn, _) = visible(&s, &actor, id).await?;
    ok(repo::duplicate_candidates(&mut conn, id, actor.department_scope()).await.map_err(ApiError::from)?)
}

#[utoipa::path(get, path = "/requests/{id}/links", tag = "triage", params(("id" = Uuid, Path)), responses((status = 200, body = Vec<RequestLink>)))]
pub async fn links(State(s): State<AppState>, actor: Actor, ApiPath(id): ApiPath<Uuid>) -> Reply<Vec<RequestLink>> {
    actor.require(Permission::TriageRequests)?;
    let (mut conn, _) = visible(&s, &actor, id).await?;
    ok(repo::links(&mut conn, id, actor.department_scope()).await.map_err(ApiError::from)?)
}

#[utoipa::path(post, path = "/requests/{id}/links", tag = "triage", params(("id" = Uuid, Path)), request_body = LinkRequestsRequest,
    responses((status = 201, body = RequestLink)))]
pub async fn add_link(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<LinkRequestsRequest>,
) -> Created<RequestLink> {
    created(service::link(&s, &actor, id, body).await?)
}

/// Citizen confirms the resolution with a rating, or reopens the request.
#[utoipa::path(post, path = "/requests/{id}/resolution", tag = "requests", params(("id" = Uuid, Path)), request_body = ResolutionRequest,
    responses((status = 200, body = RequestDetail)))]
pub async fn resolution(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<ResolutionRequest>,
) -> Reply<RequestDetail> {
    ok(service::resolve_confirmation(&s, &actor, id, body).await?)
}

/// Run escalation now for this municipality (administrators).
#[utoipa::path(post, path = "/requests/escalate-overdue", tag = "triage", responses((status = 200, body = CountResponse)))]
pub async fn escalate(State(s): State<AppState>, actor: Actor) -> Reply<CountResponse> {
    actor.require(Permission::ManageAdminSettings)?;
    let count =
        sla::escalate_overdue(&s.db, Some(actor.tenant()?), chrono::Utc::now()).await.map_err(ApiError::from)?;
    ok(CountResponse { count })
}

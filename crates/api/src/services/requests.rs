use crate::{
    dto::*,
    error::{ApiError, ApiResult},
    extract::Actor,
    models::*,
    repositories::{requests as repo, support},
    state::AppState,
};
use chrono::Utc;
use civicflow_core::{sla, LinkType, Permission, Priority, RequestStatus as Status, Role, Severity};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

const ATTACHMENT_TYPES: [&str; 5] = ["image/jpeg", "image/png", "image/webp", "application/pdf", "text/plain"];

fn expect_version(current: i32, given: i32) -> ApiResult<()> {
    if current == given {
        Ok(())
    } else {
        Err(ApiError::stale())
    }
}

fn transition(from: Status, to: Status) -> ApiResult<()> {
    if from.can_transition_to(to) {
        Ok(())
    } else {
        Err(ApiError::conflict("invalid_transition", format!("a {from} request cannot become {to}")))
    }
}

/// Severity can raise, but never lower, the category's default priority.
fn initial_priority(default: Priority, severity: Severity) -> Priority {
    let floor = match severity {
        Severity::Critical => Priority::Urgent,
        Severity::Major => Priority::High,
        _ => return default,
    };
    let rank = |p: Priority| Priority::ALL.iter().position(|x| *x == p);
    if rank(default) >= rank(floor) {
        default
    } else {
        floor
    }
}

pub async fn detail(conn: &mut PgConnection, request: ServiceRequest) -> ApiResult<RequestDetail> {
    let now = Utc::now();
    let settled_at = request.status.is_settled().then(|| request.resolved_at.unwrap_or(request.updated_at));
    Ok(RequestDetail {
        response_sla: sla::state(
            request.created_at,
            request.response_due_at,
            request.first_responded_at.or(settled_at),
            now,
        ),
        resolution_sla: sla::state(request.created_at, request.resolution_due_at, settled_at, now),
        work_order_id: repo::work_order_of(conn, request.id).await?,
        feedback: repo::feedback(conn, request.id).await?,
        possible_duplicates: Vec::new(),
        request,
    })
}

/// Returns the request and whether it was newly created (false for an idempotent replay).
pub async fn create(
    state: &AppState,
    actor: &Actor,
    body: CreateServiceRequest,
    idempotency_key: Option<String>,
) -> ApiResult<(RequestDetail, bool)> {
    actor.require(Permission::CreateRequest)?;
    let municipality = actor.tenant()?;
    if body.latitude.is_some() != body.longitude.is_some() {
        return Err(ApiError::BadRequest("latitude and longitude must be supplied together".into()));
    }
    if idempotency_key.as_ref().is_some_and(|k| k.is_empty() || k.len() > 100) {
        return Err(ApiError::BadRequest("Idempotency-Key must be 1 to 100 characters".into()));
    }
    let mut tx = state.db.begin().await?;
    // Serialises one citizen's submissions so the duplicate checks cannot race.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1::text, 0))").bind(actor.id).execute(&mut *tx).await?;
    if let Some(key) = &idempotency_key {
        if let Some(existing) = repo::find_by_idempotency_key(&mut tx, actor.id, key).await? {
            return Ok((detail(&mut tx, existing).await?, false));
        }
    }
    let category: Category = sqlx::query_as(
        "SELECT c.id, c.municipality_id, c.department_id, c.code, c.name, c.default_priority,
                c.sla_response_hours, c.sla_resolution_hours, c.active
         FROM service_categories c JOIN departments d ON d.id = c.department_id
         WHERE c.id = $1 AND c.municipality_id = $2 AND c.active AND d.active",
    )
    .bind(body.category_id)
    .bind(municipality)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ApiError::BadRequest("category is not available".into()))?;

    let (title, address) = (body.title.trim(), body.address.trim());
    let repeated: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM service_requests WHERE citizen_id = $1 AND category_id = $2
           AND lower(title) = lower($3) AND lower(address) = lower($4)
           AND status <> 'cancelled' AND created_at > now() - interval '10 minutes')",
    )
    .bind(actor.id)
    .bind(category.id)
    .bind(title)
    .bind(address)
    .fetch_one(&mut *tx)
    .await?;
    if repeated {
        return Err(ApiError::conflict("duplicate_submission", "you submitted this request a few minutes ago"));
    }

    let severity = body.severity.unwrap_or(Severity::Moderate);
    let priority = initial_priority(category.default_priority, severity);
    let now = Utc::now();
    let due = sla::deadlines(now, category.sla_response_hours, category.sla_resolution_hours, priority);
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO service_requests (municipality_id, citizen_id, category_id, department_id, title,
            description, address, latitude, longitude, priority, severity, response_due_at,
            resolution_due_at, idempotency_key, created_at, updated_at)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$15) RETURNING id",
    )
    .bind(municipality)
    .bind(actor.id)
    .bind(category.id)
    .bind(category.department_id)
    .bind(title)
    .bind(body.description.trim())
    .bind(address)
    .bind(body.latitude)
    .bind(body.longitude)
    .bind(priority)
    .bind(severity)
    .bind(due.response_due_at)
    .bind(due.resolution_due_at)
    .bind(&idempotency_key)
    .bind(now)
    .fetch_one(&mut *tx)
    .await?;
    repo::add_history(&mut tx, id, None, Status::Submitted, Some(actor.id), None).await?;
    support::audit(&mut tx, Some(municipality), Some(actor.id), "request.created", "service_request", id, json!({}))
        .await?;
    support::notify_managers(
        &mut tx,
        category.department_id,
        "request_submitted",
        "New service request",
        title,
        Some(id),
    )
    .await?;
    let request = repo::find(&mut tx, actor.scope()?, id, false).await?;
    let result = detail(&mut tx, request).await?;
    tx.commit().await?;
    Ok((result, true))
}

/// Citizen edits, allowed before review or when more information was requested.
pub async fn update(state: &AppState, actor: &Actor, id: Uuid, body: UpdateServiceRequest) -> ApiResult<RequestDetail> {
    if actor.role != Role::Citizen {
        return Err(ApiError::Forbidden);
    }
    if body.latitude.is_some() != body.longitude.is_some() {
        return Err(ApiError::BadRequest("latitude and longitude must be supplied together".into()));
    }
    let mut tx = state.db.begin().await?;
    let current = repo::find(&mut tx, actor.scope()?, id, true).await?;
    expect_version(current.version, body.version)?;
    if !matches!(current.status, Status::Submitted | Status::InfoRequested) {
        return Err(ApiError::conflict(
            "not_editable",
            format!("a {} request can no longer be edited", current.status),
        ));
    }
    let next = if current.status == Status::InfoRequested { Status::UnderReview } else { current.status };
    sqlx::query(
        "UPDATE service_requests SET title = COALESCE($2, title), description = COALESCE($3, description),
            address = COALESCE($4, address), latitude = COALESCE($5, latitude),
            longitude = COALESCE($6, longitude), status = $7, version = version + 1, updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(body.title.as_deref().map(str::trim))
    .bind(body.description.as_deref().map(str::trim))
    .bind(body.address.as_deref().map(str::trim))
    .bind(body.latitude)
    .bind(body.longitude)
    .bind(next)
    .execute(&mut *tx)
    .await?;
    if next != current.status {
        repo::add_history(&mut tx, id, Some(current.status), next, Some(actor.id), Some("information supplied"))
            .await?;
        support::notify_managers(
            &mut tx,
            current.department_id,
            "request_updated",
            "Information supplied",
            &current.reference,
            Some(id),
        )
        .await?;
    }
    support::audit(
        &mut tx,
        Some(current.municipality_id),
        Some(actor.id),
        "request.updated",
        "service_request",
        id,
        json!({}),
    )
    .await?;
    let request = repo::find(&mut tx, actor.scope()?, id, false).await?;
    let result = detail(&mut tx, request).await?;
    tx.commit().await?;
    Ok(result)
}

/// Moves a locked request to `next`, recording history and telling the citizen.
pub async fn set_status(
    conn: &mut PgConnection,
    request: &ServiceRequest,
    next: Status,
    by: Option<Uuid>,
    note: Option<&str>,
) -> ApiResult<()> {
    transition(request.status, next)?;
    sqlx::query(
        "UPDATE service_requests SET status = $2, version = version + 1, updated_at = now(),
            first_responded_at = COALESCE(first_responded_at, CASE WHEN $3::uuid IS DISTINCT FROM citizen_id THEN now() END),
            resolved_at = CASE WHEN $2 = 'resolved' THEN now() WHEN $2 = 'under_review' THEN NULL ELSE resolved_at END
         WHERE id = $1",
    )
    .bind(request.id)
    .bind(next)
    .bind(by)
    .execute(&mut *conn)
    .await?;
    repo::add_history(conn, request.id, Some(request.status), next, by, note).await?;
    if by != Some(request.citizen_id) {
        let title = format!("{} is now {}", request.reference, next.as_str().replace('_', " "));
        let body = note.unwrap_or(&request.title);
        support::notify(conn, request.citizen_id, "request_status", &title, body, Some(request.id)).await?;
    }
    support::audit(
        conn,
        Some(request.municipality_id),
        by,
        "request.status_changed",
        "service_request",
        request.id,
        json!({ "from": request.status, "to": next }),
    )
    .await?;
    Ok(())
}

pub async fn cancel(state: &AppState, actor: &Actor, id: Uuid, version: i32) -> ApiResult<RequestDetail> {
    if actor.role != Role::Citizen {
        return Err(ApiError::Forbidden);
    }
    let mut tx = state.db.begin().await?;
    let current = repo::find(&mut tx, actor.scope()?, id, true).await?;
    expect_version(current.version, version)?;
    if !matches!(current.status, Status::Submitted | Status::UnderReview | Status::InfoRequested) {
        return Err(ApiError::conflict("invalid_transition", "work has been approved; contact the department"));
    }
    set_status(&mut tx, &current, Status::Cancelled, Some(actor.id), Some("cancelled by citizen")).await?;
    let request = repo::find(&mut tx, actor.scope()?, id, false).await?;
    let result = detail(&mut tx, request).await?;
    tx.commit().await?;
    Ok(result)
}

pub async fn triage(state: &AppState, actor: &Actor, id: Uuid, body: TriageRequest) -> ApiResult<RequestDetail> {
    actor.require(Permission::TriageRequests)?;
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    let current = repo::find(&mut tx, scope, id, true).await?;
    expect_version(current.version, body.version)?;
    if current.status.is_settled() {
        return Err(ApiError::conflict("not_editable", format!("a {} request cannot be triaged", current.status)));
    }
    let category_id = body.category_id.unwrap_or(current.category_id);
    let (routed, response_hours, resolution_hours): (Uuid, i32, i32) = sqlx::query_as(
        "SELECT department_id, sla_response_hours, sla_resolution_hours FROM service_categories
         WHERE id = $1 AND municipality_id = $2",
    )
    .bind(category_id)
    .bind(scope.municipality)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ApiError::BadRequest("category is not available".into()))?;
    let department =
        body.department_id.unwrap_or(if body.category_id.is_some() { routed } else { current.department_id });
    if department != current.department_id {
        if actor.department_scope().is_some() {
            return Err(ApiError::Forbidden);
        }
        if repo::work_order_of(&mut tx, id).await?.is_some() {
            return Err(ApiError::conflict("has_work_order", "the request already belongs to a work order"));
        }
        let active: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM departments WHERE id = $1 AND municipality_id = $2 AND active)",
        )
        .bind(department)
        .bind(scope.municipality)
        .fetch_one(&mut *tx)
        .await?;
        if !active {
            return Err(ApiError::BadRequest("department is not available".into()));
        }
    }
    let priority = body.priority.unwrap_or(current.priority);
    let due = sla::deadlines(current.created_at, response_hours, resolution_hours, priority);
    let next = if current.status == Status::Submitted { Status::UnderReview } else { current.status };
    sqlx::query(
        "UPDATE service_requests SET category_id = $2, department_id = $3, priority = $4, severity = $5,
            response_due_at = $6, resolution_due_at = $7, status = $8, version = version + 1,
            first_responded_at = COALESCE(first_responded_at, now()), updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(category_id)
    .bind(department)
    .bind(priority)
    .bind(body.severity.unwrap_or(current.severity))
    .bind(due.response_due_at)
    .bind(due.resolution_due_at)
    .bind(next)
    .execute(&mut *tx)
    .await?;
    if next != current.status {
        repo::add_history(&mut tx, id, Some(current.status), next, Some(actor.id), Some("triaged")).await?;
    }
    if department != current.department_id {
        support::notify_managers(
            &mut tx,
            department,
            "request_assigned",
            "Request assigned to your department",
            &current.reference,
            Some(id),
        )
        .await?;
    }
    support::audit(
        &mut tx,
        Some(scope.municipality),
        Some(actor.id),
        "request.triaged",
        "service_request",
        id,
        json!({
            "before": { "category_id": current.category_id, "department_id": current.department_id, "priority": current.priority },
            "after": { "category_id": category_id, "department_id": department, "priority": priority }
        }),
    )
    .await?;
    // A dispatcher or manager keeps sight of the record only within their scope.
    let request = repo::find(&mut tx, scope, id, false).await?;
    let result = detail(&mut tx, request).await?;
    tx.commit().await?;
    Ok(result)
}

pub async fn change_status(
    state: &AppState,
    actor: &Actor,
    id: Uuid,
    body: ChangeRequestStatus,
) -> ApiResult<RequestDetail> {
    actor.require(Permission::TriageRequests)?;
    let scope = actor.scope()?;
    if matches!(body.status, Status::InProgress | Status::Resolved | Status::Submitted) {
        return Err(ApiError::conflict(
            "managed_by_workflow",
            format!("{} is set by work orders, not directly", body.status),
        ));
    }
    let note = body.note.as_deref().map(str::trim).filter(|n| !n.is_empty());
    if matches!(body.status, Status::Rejected | Status::InfoRequested) && note.is_none() {
        return Err(ApiError::BadRequest("a note for the citizen is required".into()));
    }
    let mut tx = state.db.begin().await?;
    let current = repo::find(&mut tx, scope, id, true).await?;
    expect_version(current.version, body.version)?;
    if repo::work_order_of(&mut tx, id).await?.is_some() && body.status != Status::Closed {
        return Err(ApiError::conflict("has_work_order", "the request belongs to a work order"));
    }
    if body.status == Status::Duplicate {
        let original = body.duplicate_of.ok_or_else(|| ApiError::BadRequest("duplicate_of is required".into()))?;
        let original = repo::find(&mut tx, scope, original, false).await?;
        if original.id == id || original.status == Status::Duplicate {
            return Err(ApiError::BadRequest("duplicate_of must be a different, non-duplicate request".into()));
        }
        repo::upsert_link(&mut tx, id, original.id, LinkType::Duplicate, actor.id).await?;
    }
    set_status(&mut tx, &current, body.status, Some(actor.id), note).await?;
    let request = repo::find(&mut tx, scope, id, false).await?;
    let result = detail(&mut tx, request).await?;
    tx.commit().await?;
    Ok(result)
}

pub async fn add_comment(state: &AppState, actor: &Actor, id: Uuid, body: CreateCommentRequest) -> ApiResult<Comment> {
    actor.require(Permission::CommentRequests)?;
    let mut tx = state.db.begin().await?;
    let request = repo::find(&mut tx, actor.scope()?, id, true).await?;
    let citizen = actor.role == Role::Citizen;
    let internal = !citizen && body.internal.unwrap_or(false);
    let comment = repo::insert_comment(&mut tx, id, actor.id, body.body.trim(), internal).await?;
    if citizen {
        if request.status == Status::InfoRequested {
            set_status(&mut tx, &request, Status::UnderReview, Some(actor.id), Some("citizen replied")).await?;
        }
        support::notify_managers(
            &mut tx,
            request.department_id,
            "citizen_comment",
            "Citizen commented",
            &request.reference,
            Some(id),
        )
        .await?;
    } else if !internal {
        sqlx::query(
            "UPDATE service_requests SET first_responded_at = COALESCE(first_responded_at, now()) WHERE id = $1",
        )
        .bind(id)
        .execute(&mut *tx)
        .await?;
        support::notify(
            &mut tx,
            request.citizen_id,
            "comment",
            &format!("New reply on {}", request.reference),
            &comment.body,
            Some(id),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(comment)
}

pub async fn add_attachment(
    state: &AppState,
    actor: &Actor,
    id: Uuid,
    body: CreateAttachmentRequest,
) -> ApiResult<Attachment> {
    actor.require(Permission::CommentRequests)?;
    if !ATTACHMENT_TYPES.contains(&body.content_type.as_str()) {
        return Err(ApiError::BadRequest(format!("content_type must be one of: {}", ATTACHMENT_TYPES.join(", "))));
    }
    let unsafe_path =
        |s: &str| s.contains("..") || s.contains('\\') || s.starts_with('/') || s.chars().any(char::is_control);
    if unsafe_path(&body.storage_key) || unsafe_path(&body.file_name) || body.file_name.contains('/') {
        return Err(ApiError::BadRequest("file_name or storage_key is not a safe name".into()));
    }
    let mut tx = state.db.begin().await?;
    repo::find(&mut tx, actor.scope()?, id, true).await?;
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM request_attachments WHERE request_id = $1")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    if count >= 20 {
        return Err(ApiError::conflict("attachment_limit", "a request can have at most 20 attachments"));
    }
    let attachment = sqlx::query_as(
        "INSERT INTO request_attachments (request_id, uploaded_by, file_name, content_type, size_bytes, storage_key)
         VALUES ($1,$2,$3,$4,$5,$6)
         RETURNING id, request_id, uploaded_by, file_name, content_type, size_bytes, storage_key, created_at",
    )
    .bind(id)
    .bind(actor.id)
    .bind(body.file_name.trim())
    .bind(&body.content_type)
    .bind(body.size_bytes)
    .bind(&body.storage_key)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(attachment)
}

pub async fn link(state: &AppState, actor: &Actor, id: Uuid, body: LinkRequestsRequest) -> ApiResult<RequestLink> {
    actor.require(Permission::TriageRequests)?;
    if body.related_request_id == id {
        return Err(ApiError::BadRequest("a request cannot be linked to itself".into()));
    }
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    repo::find(&mut tx, scope, id, false).await?;
    repo::find(&mut tx, scope, body.related_request_id, false).await?;
    let link = repo::upsert_link(&mut tx, id, body.related_request_id, body.link_type, actor.id).await?;
    support::audit(
        &mut tx,
        Some(scope.municipality),
        Some(actor.id),
        "request.linked",
        "service_request",
        id,
        json!({ "related": body.related_request_id, "type": body.link_type }),
    )
    .await?;
    tx.commit().await?;
    Ok(link)
}

/// The citizen confirms the fix (closing the request) or reopens it.
pub async fn resolve_confirmation(
    state: &AppState,
    actor: &Actor,
    id: Uuid,
    body: ResolutionRequest,
) -> ApiResult<RequestDetail> {
    actor.require(Permission::SubmitFeedback)?;
    let comment = body.comment.as_deref().map(str::trim).filter(|c| !c.is_empty());
    if body.confirmed && body.rating.is_none() {
        return Err(ApiError::BadRequest("a rating from 1 to 5 is required".into()));
    }
    if !body.confirmed && comment.is_none() {
        return Err(ApiError::BadRequest("describe what is still wrong".into()));
    }
    let mut tx = state.db.begin().await?;
    let current = repo::find(&mut tx, actor.scope()?, id, true).await?;
    if current.status != Status::Resolved {
        return Err(ApiError::conflict("invalid_transition", "only resolved requests can be confirmed or reopened"));
    }
    if let Some(rating) = body.rating {
        sqlx::query(
            "INSERT INTO request_feedback (request_id, citizen_id, rating, comment) VALUES ($1,$2,$3,$4)
             ON CONFLICT (request_id) DO UPDATE SET rating = EXCLUDED.rating, comment = EXCLUDED.comment, created_at = now()",
        )
        .bind(id)
        .bind(actor.id)
        .bind(rating)
        .bind(comment)
        .execute(&mut *tx)
        .await?;
    }
    if body.confirmed {
        set_status(&mut tx, &current, Status::Closed, Some(actor.id), Some("confirmed by citizen")).await?;
    } else {
        set_status(&mut tx, &current, Status::UnderReview, Some(actor.id), comment).await?;
        // Detach from the finished work order so a new one can be raised.
        let previous = repo::work_order_of(&mut tx, id).await?;
        sqlx::query("DELETE FROM work_order_requests WHERE request_id = $1").bind(id).execute(&mut *tx).await?;
        support::audit(
            &mut tx,
            Some(current.municipality_id),
            Some(actor.id),
            "request.reopened",
            "service_request",
            id,
            json!({ "previous_work_order": previous }),
        )
        .await?;
        support::notify_managers(
            &mut tx,
            current.department_id,
            "request_reopened",
            "Request reopened by citizen",
            &current.reference,
            Some(id),
        )
        .await?;
    }
    let request = repo::find(&mut tx, actor.scope()?, id, false).await?;
    let result = detail(&mut tx, request).await?;
    tx.commit().await?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn severity_raises_but_never_lowers_priority() {
        assert_eq!(initial_priority(Priority::Low, Severity::Critical), Priority::Urgent);
        assert_eq!(initial_priority(Priority::Medium, Severity::Major), Priority::High);
        assert_eq!(initial_priority(Priority::Urgent, Severity::Major), Priority::Urgent);
        assert_eq!(initial_priority(Priority::Low, Severity::Minor), Priority::Low);
    }
}

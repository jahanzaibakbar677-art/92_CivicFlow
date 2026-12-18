use crate::{
    error::{ApiError, ApiResult},
    extract::Scope,
    models::*,
};
use civicflow_core::*;
use sqlx::{PgConnection, Postgres, QueryBuilder};
use uuid::Uuid;

pub const COLUMNS: &str = "r.id, r.municipality_id, r.reference, r.citizen_id, r.category_id, r.department_id,
    r.title, r.description, r.address, r.latitude, r.longitude, r.priority, r.severity, r.status,
    r.response_due_at, r.resolution_due_at, r.first_responded_at, r.resolved_at, r.escalation_level,
    r.version, r.created_at, r.updated_at";

/// Appends `WHERE` clauses limiting alias `r` to what the actor may see.
pub fn push_scope(q: &mut QueryBuilder<'_, Postgres>, s: Scope) {
    q.push(" WHERE r.municipality_id = ").push_bind(s.municipality);
    if let Some(citizen) = s.citizen {
        q.push(" AND r.citizen_id = ").push_bind(citizen);
    }
    if let Some(department) = s.department {
        q.push(" AND r.department_id = ").push_bind(department);
    }
    if let Some(worker) = s.worker {
        q.push(
            " AND EXISTS (SELECT 1 FROM work_order_requests wr WHERE wr.request_id = r.id AND (
                    EXISTS (SELECT 1 FROM assignments a JOIN assignment_slots sl ON sl.assignment_id = a.id
                            WHERE a.work_order_id = wr.work_order_id AND sl.user_id = ",
        );
        q.push_bind(worker);
        q.push(") OR EXISTS (SELECT 1 FROM work_order_tasks t WHERE t.work_order_id = wr.work_order_id AND t.assigned_user_id = ");
        q.push_bind(worker);
        q.push(")))");
    }
    if let Some(inspector) = s.inspector {
        q.push(
            " AND EXISTS (SELECT 1 FROM work_order_requests wr JOIN inspections i ON i.work_order_id = wr.work_order_id
                    WHERE wr.request_id = r.id AND i.status <> 'cancelled' AND i.inspector_id = ",
        );
        q.push_bind(inspector);
        q.push(")");
    }
}

/// A request outside the actor's scope is reported as missing, not forbidden.
pub async fn find(conn: &mut PgConnection, scope: Scope, id: Uuid, lock: bool) -> ApiResult<ServiceRequest> {
    let mut q = QueryBuilder::new(format!("SELECT {COLUMNS} FROM service_requests r"));
    push_scope(&mut q, scope);
    q.push(" AND r.id = ").push_bind(id);
    if lock {
        q.push(" FOR UPDATE OF r");
    }
    q.build_query_as::<ServiceRequest>().fetch_optional(conn).await?.ok_or(ApiError::NotFound("service request"))
}

pub async fn find_by_idempotency_key(
    conn: &mut PgConnection,
    citizen: Uuid,
    key: &str,
) -> sqlx::Result<Option<ServiceRequest>> {
    sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM service_requests r WHERE r.citizen_id = $1 AND r.idempotency_key = $2"
    ))
    .bind(citizen)
    .bind(key)
    .fetch_optional(conn)
    .await
}

pub async fn add_history(
    conn: &mut PgConnection,
    request: Uuid,
    from: Option<RequestStatus>,
    to: RequestStatus,
    by: Option<Uuid>,
    note: Option<&str>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO request_status_history (request_id, from_status, to_status, changed_by, note)
         VALUES ($1, $2, $3, $4, $5)",
        request,
        from.map(RequestStatus::as_str),
        to.as_str(),
        by,
        note
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn history(conn: &mut PgConnection, request: Uuid, hide_staff: bool) -> sqlx::Result<Vec<StatusChange>> {
    sqlx::query_as(
        "SELECT id, from_status, to_status, CASE WHEN $2 THEN NULL ELSE changed_by END AS changed_by,
                note, created_at
         FROM request_status_history WHERE request_id = $1 ORDER BY id",
    )
    .bind(request)
    .bind(hide_staff)
    .fetch_all(conn)
    .await
}

pub async fn work_order_of(conn: &mut PgConnection, request: Uuid) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!("SELECT work_order_id FROM work_order_requests WHERE request_id = $1", request)
        .fetch_optional(conn)
        .await
}

pub async fn feedback(conn: &mut PgConnection, request: Uuid) -> sqlx::Result<Option<Feedback>> {
    sqlx::query_as("SELECT request_id, rating, comment, created_at FROM request_feedback WHERE request_id = $1")
        .bind(request)
        .fetch_optional(conn)
        .await
}

const DISTANCE: &str = "CASE WHEN o.latitude IS NULL OR t.latitude IS NULL THEN NULL ELSE
    12742000 * asin(least(1, sqrt(power(sin(radians(o.latitude - t.latitude) / 2), 2)
        + cos(radians(t.latitude)) * cos(radians(o.latitude)) * power(sin(radians(o.longitude - t.longitude) / 2), 2)))) END";

/// Open requests that are nearby in the same category, at the same address, or
/// textually similar, within the municipality's duplicate window.
pub async fn duplicate_candidates(
    conn: &mut PgConnection,
    target: Uuid,
    department: Option<Uuid>,
) -> sqlx::Result<Vec<DuplicateCandidate>> {
    let sql = format!(
        "SELECT * FROM (
            SELECT o.id, o.reference, o.title, o.address, o.status, o.created_at,
                   similarity(o.title || ' ' || o.description, t.title || ' ' || t.description) AS similarity,
                   {DISTANCE} AS distance_m,
                   o.category_id = t.category_id AS same_category,
                   lower(o.address) = lower(t.address) AS same_address,
                   m.duplicate_radius_m AS radius
            FROM service_requests t
            JOIN municipalities m ON m.id = t.municipality_id
            JOIN service_requests o ON o.municipality_id = t.municipality_id AND o.id <> t.id
            WHERE t.id = $1 AND ($2::uuid IS NULL OR o.department_id = $2)
              AND o.status NOT IN ('closed','rejected','cancelled','duplicate')
              AND o.created_at > t.created_at - make_interval(days => m.duplicate_window_days)
        ) c
        WHERE (same_category AND (same_address OR distance_m <= radius)) OR similarity > 0.4
        ORDER BY similarity DESC, distance_m ASC NULLS LAST LIMIT 10"
    );
    sqlx::query_as(&sql).bind(target).bind(department).fetch_all(conn).await
}

pub async fn comments(conn: &mut PgConnection, request: Uuid, include_internal: bool) -> sqlx::Result<Vec<Comment>> {
    sqlx::query_as(
        "SELECT c.id, c.request_id, c.author_id, u.full_name AS author_name, u.role AS author_role,
                c.body, c.internal, c.created_at
         FROM request_comments c JOIN users u ON u.id = c.author_id
         WHERE c.request_id = $1 AND ($2 OR NOT c.internal) ORDER BY c.created_at, c.id",
    )
    .bind(request)
    .bind(include_internal)
    .fetch_all(conn)
    .await
}

pub async fn insert_comment(
    conn: &mut PgConnection,
    request: Uuid,
    author: Uuid,
    body: &str,
    internal: bool,
) -> sqlx::Result<Comment> {
    sqlx::query_as(
        "WITH c AS (INSERT INTO request_comments (request_id, author_id, body, internal)
                    VALUES ($1, $2, $3, $4) RETURNING *)
         SELECT c.id, c.request_id, c.author_id, u.full_name AS author_name, u.role AS author_role,
                c.body, c.internal, c.created_at
         FROM c JOIN users u ON u.id = c.author_id",
    )
    .bind(request)
    .bind(author)
    .bind(body)
    .bind(internal)
    .fetch_one(conn)
    .await
}

pub async fn attachments(conn: &mut PgConnection, request: Uuid) -> sqlx::Result<Vec<Attachment>> {
    sqlx::query_as(
        "SELECT id, request_id, uploaded_by, file_name, content_type, size_bytes, storage_key, created_at
         FROM request_attachments WHERE request_id = $1 ORDER BY created_at",
    )
    .bind(request)
    .fetch_all(conn)
    .await
}

pub async fn links(conn: &mut PgConnection, request: Uuid, department: Option<Uuid>) -> sqlx::Result<Vec<RequestLink>> {
    sqlx::query_as(
        "SELECT l.request_id, l.related_request_id, l.link_type, l.created_at FROM request_links l
         JOIN service_requests o ON o.id = CASE WHEN l.request_id = $1 THEN l.related_request_id ELSE l.request_id END
         WHERE (l.request_id = $1 OR l.related_request_id = $1) AND ($2::uuid IS NULL OR o.department_id = $2)
         ORDER BY l.created_at",
    )
    .bind(request)
    .bind(department)
    .fetch_all(conn)
    .await
}

pub async fn upsert_link(
    conn: &mut PgConnection,
    from: Uuid,
    to: Uuid,
    kind: LinkType,
    by: Uuid,
) -> sqlx::Result<RequestLink> {
    sqlx::query_as(
        "INSERT INTO request_links (request_id, related_request_id, link_type, created_by) VALUES ($1, $2, $3, $4)
         ON CONFLICT (request_id, related_request_id) DO UPDATE SET link_type = EXCLUDED.link_type
         RETURNING request_id, related_request_id, link_type, created_at",
    )
    .bind(from)
    .bind(to)
    .bind(kind)
    .bind(by)
    .fetch_one(conn)
    .await
}

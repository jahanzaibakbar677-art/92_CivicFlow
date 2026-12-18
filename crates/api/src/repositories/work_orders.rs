use crate::{
    error::{ApiError, ApiResult},
    extract::Scope,
    models::*,
};
use sqlx::{PgConnection, Postgres, QueryBuilder};
use uuid::Uuid;

pub const COLUMNS: &str = "w.id, w.municipality_id, w.department_id, w.reference, w.title, w.scope, w.priority,
    w.status, w.estimated_cost_cents, w.requires_inspection, w.planned_start, w.planned_end, w.started_at,
    w.submitted_at, w.completed_at, w.completion_notes, w.approved_by, w.version, w.created_at";

/// Appends `WHERE` clauses limiting alias `w`. Citizens never see work orders.
pub fn push_scope(q: &mut QueryBuilder<'_, Postgres>, s: Scope) {
    q.push(" WHERE w.municipality_id = ").push_bind(s.municipality);
    if s.citizen.is_some() {
        q.push(" AND FALSE");
    }
    if let Some(department) = s.department {
        q.push(" AND w.department_id = ").push_bind(department);
    }
    if let Some(worker) = s.worker {
        q.push(
            " AND (EXISTS (SELECT 1 FROM assignments a JOIN assignment_slots sl ON sl.assignment_id = a.id
                         WHERE a.work_order_id = w.id AND sl.user_id = ",
        );
        q.push_bind(worker);
        q.push(") OR EXISTS (SELECT 1 FROM work_order_tasks t WHERE t.work_order_id = w.id AND t.assigned_user_id = ");
        q.push_bind(worker);
        q.push("))");
    }
    if let Some(inspector) = s.inspector {
        q.push(
            " AND EXISTS (SELECT 1 FROM inspections i WHERE i.work_order_id = w.id
                    AND i.status <> 'cancelled' AND i.inspector_id = ",
        );
        q.push_bind(inspector);
        q.push(")");
    }
}

pub async fn find(conn: &mut PgConnection, scope: Scope, id: Uuid, lock: bool) -> ApiResult<WorkOrder> {
    let mut q = QueryBuilder::new(format!("SELECT {COLUMNS} FROM work_orders w"));
    push_scope(&mut q, scope);
    q.push(" AND w.id = ").push_bind(id);
    if lock {
        q.push(" FOR UPDATE OF w");
    }
    q.build_query_as::<WorkOrder>().fetch_optional(conn).await?.ok_or(ApiError::NotFound("work order"))
}

pub async fn linked_requests(conn: &mut PgConnection, work_order: Uuid) -> sqlx::Result<Vec<LinkedRequest>> {
    sqlx::query_as(
        "SELECT r.id, r.reference, r.title, r.status FROM work_order_requests wr
         JOIN service_requests r ON r.id = wr.request_id WHERE wr.work_order_id = $1 ORDER BY r.reference",
    )
    .bind(work_order)
    .fetch_all(conn)
    .await
}

pub const TASK_COLUMNS: &str = "id, work_order_id, title, description, status, assigned_user_id,
    progress_percent, estimated_minutes, actual_minutes";

pub async fn tasks(conn: &mut PgConnection, work_order: Uuid) -> sqlx::Result<Vec<Task>> {
    sqlx::query_as(&format!(
        "SELECT {TASK_COLUMNS} FROM work_order_tasks WHERE work_order_id = $1 ORDER BY created_at, id"
    ))
    .bind(work_order)
    .fetch_all(conn)
    .await
}

pub async fn progress(conn: &mut PgConnection, work_order: Uuid) -> sqlx::Result<Vec<Progress>> {
    sqlx::query_as(
        "SELECT p.id, p.task_id, p.author_id, u.full_name AS author_name, p.note, p.created_at
         FROM progress_updates p JOIN users u ON u.id = p.author_id WHERE p.work_order_id = $1 ORDER BY p.id",
    )
    .bind(work_order)
    .fetch_all(conn)
    .await
}

pub async fn add_progress(
    conn: &mut PgConnection,
    work_order: Uuid,
    task: Option<Uuid>,
    author: Uuid,
    note: &str,
) -> sqlx::Result<Progress> {
    sqlx::query_as(
        "WITH p AS (INSERT INTO progress_updates (work_order_id, task_id, author_id, note)
                    VALUES ($1, $2, $3, $4) RETURNING *)
         SELECT p.id, p.task_id, p.author_id, u.full_name AS author_name, p.note, p.created_at
         FROM p JOIN users u ON u.id = p.author_id",
    )
    .bind(work_order)
    .bind(task)
    .bind(author)
    .bind(note)
    .fetch_one(conn)
    .await
}

/// Frees people and equipment from now on, keeping the record of past time.
pub async fn release_schedule(conn: &mut PgConnection, work_order: Uuid, status: &str) -> sqlx::Result<()> {
    for sql in [
        "DELETE FROM assignment_slots WHERE lower(period) >= now()
           AND assignment_id IN (SELECT id FROM assignments WHERE work_order_id = $1)",
        "UPDATE assignment_slots SET period = tstzrange(lower(period), now()) WHERE upper(period) > now()
           AND assignment_id IN (SELECT id FROM assignments WHERE work_order_id = $1)",
        "DELETE FROM equipment_bookings WHERE work_order_id = $1 AND lower(period) >= now()",
        "UPDATE equipment_bookings SET period = tstzrange(lower(period), now())
           WHERE work_order_id = $1 AND upper(period) > now()",
    ] {
        sqlx::query(sql).bind(work_order).execute(&mut *conn).await?;
    }
    sqlx::query("UPDATE assignments SET status = $2 WHERE work_order_id = $1 AND status = 'scheduled'")
        .bind(work_order)
        .bind(status)
        .execute(conn)
        .await?;
    Ok(())
}

use crate::{
    error::{ApiError, ApiResult},
    extract::Scope,
    models::*,
};
use sqlx::{PgConnection, Postgres, QueryBuilder};
use uuid::Uuid;

pub const INSPECTION_COLUMNS: &str =
    "i.id, i.work_order_id, i.inspector_id, i.scheduled_at, i.status, i.summary, i.completed_at";
pub const DEFECT_COLUMNS: &str =
    "id, inspection_id, work_order_id, description, severity, status, created_at, resolved_at";

/// `FROM`/`WHERE` for inspections visible to the actor.
pub fn push_visible(q: &mut QueryBuilder<'_, Postgres>, s: Scope) {
    q.push("FROM inspections i JOIN work_orders w ON w.id = i.work_order_id WHERE i.municipality_id = ")
        .push_bind(s.municipality);
    if s.citizen.is_some() {
        q.push(" AND FALSE");
    }
    if let Some(department) = s.department {
        q.push(" AND w.department_id = ").push_bind(department);
    }
    if let Some(inspector) = s.inspector {
        q.push(" AND i.inspector_id = ").push_bind(inspector);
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
}

pub async fn find(conn: &mut PgConnection, scope: Scope, id: Uuid) -> ApiResult<Inspection> {
    let mut q = QueryBuilder::new(format!("SELECT {INSPECTION_COLUMNS} "));
    push_visible(&mut q, scope);
    q.push(" AND i.id = ").push_bind(id);
    q.build_query_as::<Inspection>().fetch_optional(conn).await?.ok_or(ApiError::NotFound("inspection"))
}

pub async fn items(conn: &mut PgConnection, inspection: Uuid) -> sqlx::Result<Vec<InspectionItem>> {
    sqlx::query_as("SELECT id, position, label, required, result, note FROM inspection_items WHERE inspection_id = $1 ORDER BY position")
        .bind(inspection)
        .fetch_all(conn)
        .await
}

pub async fn defects_of(conn: &mut PgConnection, column: &'static str, id: Uuid) -> sqlx::Result<Vec<Defect>> {
    sqlx::query_as(&format!("SELECT {DEFECT_COLUMNS} FROM defects WHERE {column} = $1 ORDER BY created_at, id"))
        .bind(id)
        .fetch_all(conn)
        .await
}

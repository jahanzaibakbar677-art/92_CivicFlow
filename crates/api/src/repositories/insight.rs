//! Aggregate queries. `department = None` covers the whole municipality.
use crate::dto::*;
use chrono::{DateTime, Utc};
use civicflow_core::finance::utilization_percent;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone, Copy)]
pub struct Window {
    pub municipality: Uuid,
    pub department: Option<Uuid>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
}

const REQUESTS: &str =
    "FROM service_requests r WHERE r.municipality_id = $1 AND ($2::uuid IS NULL OR r.department_id = $2)
    AND ($3::timestamptz IS NULL OR r.created_at >= $3) AND ($4::timestamptz IS NULL OR r.created_at < $4)";

pub async fn requests(db: &PgPool, w: Window) -> sqlx::Result<RequestBreakdown> {
    let status_sql =
        format!("SELECT r.status AS key, r.status AS label, count(*) AS count {REQUESTS} GROUP BY r.status ORDER BY 1");
    let by_status: Vec<CountRow> = sqlx::query_as(&status_sql)
        .bind(w.municipality)
        .bind(w.department)
        .bind(w.from)
        .bind(w.to)
        .fetch_all(db)
        .await?;
    let category_sql = format!(
        "SELECT c.code AS key, c.name AS label, count(*) AS count
         FROM (SELECT r.category_id {REQUESTS}) x JOIN service_categories c ON c.id = x.category_id
         GROUP BY c.code, c.name ORDER BY count DESC, key"
    );
    let by_category = sqlx::query_as(&category_sql)
        .bind(w.municipality)
        .bind(w.department)
        .bind(w.from)
        .bind(w.to)
        .fetch_all(db)
        .await?;
    Ok(RequestBreakdown { total: by_status.iter().map(|r| r.count).sum(), by_status, by_category })
}

pub async fn performance(db: &PgPool, w: Window) -> sqlx::Result<PerformanceStats> {
    let sql = format!(
        "SELECT count(*) FILTER (WHERE r.resolved_at IS NOT NULL),
                (avg(extract(epoch FROM (r.resolved_at - r.created_at))) FILTER (WHERE r.resolved_at IS NOT NULL) / 3600)::float8,
                count(*) FILTER (WHERE r.status NOT IN ('resolved','closed','rejected','cancelled','duplicate') AND r.resolution_due_at < now()),
                count(*) FILTER (WHERE r.resolved_at <= r.resolution_due_at)
         {REQUESTS}"
    );
    let (resolved, hours, overdue, within): (i64, Option<f64>, i64, i64) =
        sqlx::query_as(&sql).bind(w.municipality).bind(w.department).bind(w.from).bind(w.to).fetch_one(db).await?;
    Ok(PerformanceStats {
        resolved_count: resolved,
        average_resolution_hours: hours.map(|h| (h * 100.0).round() / 100.0),
        open_overdue_count: overdue,
        resolved_within_sla: within,
        resolution_sla_compliance_percent: utilization_percent(within, resolved),
    })
}

pub async fn department_load(db: &PgPool, w: Window) -> sqlx::Result<Vec<DepartmentLoad>> {
    sqlx::query_as(
        "SELECT d.id AS department_id, d.name AS department_name,
            (SELECT count(*) FROM service_requests r WHERE r.department_id = d.id
               AND r.status NOT IN ('resolved','closed','rejected','cancelled','duplicate')) AS open_requests,
            (SELECT count(*) FROM service_requests r WHERE r.department_id = d.id
               AND r.status NOT IN ('resolved','closed','rejected','cancelled','duplicate') AND r.resolution_due_at < now()) AS overdue_requests,
            (SELECT count(*) FROM work_orders o WHERE o.department_id = d.id AND o.status NOT IN ('completed','cancelled')) AS open_work_orders,
            (SELECT count(*) FROM users u WHERE u.department_id = d.id AND u.role = 'field_worker' AND u.status = 'active') AS active_field_workers
         FROM departments d WHERE d.municipality_id = $1 AND ($2::uuid IS NULL OR d.id = $2) ORDER BY d.name",
    )
    .bind(w.municipality)
    .bind(w.department)
    .fetch_all(db)
    .await
}

pub async fn work_orders(db: &PgPool, w: Window) -> sqlx::Result<WorkOrderStats> {
    let by_status: Vec<CountRow> = sqlx::query_as(
        "SELECT status AS key, status AS label, count(*) AS count FROM work_orders
         WHERE municipality_id = $1 AND ($2::uuid IS NULL OR department_id = $2)
           AND ($3::timestamptz IS NULL OR created_at >= $3) AND ($4::timestamptz IS NULL OR created_at < $4)
         GROUP BY status ORDER BY 1",
    )
    .bind(w.municipality)
    .bind(w.department)
    .bind(w.from)
    .bind(w.to)
    .fetch_all(db)
    .await?;
    let of = |key: &str| by_status.iter().find(|r| r.key == key).map_or(0, |r| r.count);
    let total: i64 = by_status.iter().map(|r| r.count).sum();
    let (completed, cancelled) = (of("completed"), of("cancelled"));
    Ok(WorkOrderStats {
        total,
        completed,
        cancelled,
        completion_rate_percent: utilization_percent(completed, total - cancelled),
        by_status,
    })
}

pub async fn satisfaction(db: &PgPool, w: Window) -> sqlx::Result<SatisfactionStats> {
    let by_rating: Vec<CountRow> = sqlx::query_as(
        "SELECT f.rating::text AS key, f.rating::text AS label, count(*) AS count
         FROM request_feedback f JOIN service_requests r ON r.id = f.request_id
         WHERE r.municipality_id = $1 AND ($2::uuid IS NULL OR r.department_id = $2)
           AND ($3::timestamptz IS NULL OR f.created_at >= $3) AND ($4::timestamptz IS NULL OR f.created_at < $4)
         GROUP BY f.rating ORDER BY f.rating",
    )
    .bind(w.municipality)
    .bind(w.department)
    .bind(w.from)
    .bind(w.to)
    .fetch_all(db)
    .await?;
    let responses: i64 = by_rating.iter().map(|r| r.count).sum();
    let sum: i64 = by_rating.iter().filter_map(|r| r.key.parse::<i64>().ok().map(|k| k * r.count)).sum();
    Ok(SatisfactionStats {
        responses,
        average_rating: (responses > 0).then(|| (sum as f64 / responses as f64 * 100.0).round() / 100.0),
        by_rating,
    })
}

pub async fn geography(db: &PgPool, w: Window) -> sqlx::Result<Vec<GeoCell>> {
    let sql = format!(
        "SELECT round(r.latitude::numeric, 2)::float8 AS latitude, round(r.longitude::numeric, 2)::float8 AS longitude,
                count(*) AS total,
                count(*) FILTER (WHERE r.status NOT IN ('resolved','closed','rejected','cancelled','duplicate')) AS open
         {REQUESTS} AND r.latitude IS NOT NULL GROUP BY 1, 2 ORDER BY total DESC, 1, 2 LIMIT 500"
    );
    sqlx::query_as(&sql).bind(w.municipality).bind(w.department).bind(w.from).bind(w.to).fetch_all(db).await
}

pub async fn entity_history(
    db: &PgPool,
    municipality: Uuid,
    entity_type: &str,
    id: Uuid,
) -> sqlx::Result<Vec<crate::models::AuditEntry>> {
    sqlx::query_as(
        "SELECT id, actor_id, action, entity_type, entity_id, details, created_at FROM audit_logs
         WHERE municipality_id = $1 AND entity_type = $2 AND entity_id = $3 ORDER BY id",
    )
    .bind(municipality)
    .bind(entity_type)
    .bind(id)
    .fetch_all(db)
    .await
}

use crate::models::*;
use sqlx::PgConnection;
use uuid::Uuid;

pub const EQUIPMENT_COLUMNS: &str = "e.id, e.department_id, e.asset_tag, e.name, e.kind, e.status";
pub const MATERIAL_COLUMNS: &str = "id, sku, name, unit, unit_cost_cents, stock_quantity";
pub const BOOKING_COLUMNS: &str =
    "id, equipment_id, work_order_id, lower(period) AS starts_at, upper(period) AS ends_at";

pub async fn equipment(
    conn: &mut PgConnection,
    municipality: Uuid,
    department: Option<Uuid>,
    id: Uuid,
    lock: bool,
) -> sqlx::Result<Option<Equipment>> {
    let suffix = if lock { " FOR UPDATE" } else { "" };
    sqlx::query_as(&format!(
        "SELECT {EQUIPMENT_COLUMNS} FROM equipment e WHERE e.id = $1 AND e.municipality_id = $2
         AND ($3::uuid IS NULL OR e.department_id = $3){suffix}"
    ))
    .bind(id)
    .bind(municipality)
    .bind(department)
    .fetch_optional(conn)
    .await
}

/// Estimated (requirements) against actual (usage) per material.
pub async fn resource_lines(conn: &mut PgConnection, work_order: Uuid) -> sqlx::Result<Vec<ResourceLine>> {
    sqlx::query_as(
        "WITH est AS (
            SELECT material_id, estimated_quantity AS q, estimated_quantity * unit_cost_cents AS c
            FROM material_requirements WHERE work_order_id = $1
         ), act AS (
            SELECT material_id, sum(quantity)::bigint AS q, sum(quantity * unit_cost_cents)::bigint AS c
            FROM material_usage WHERE work_order_id = $1 GROUP BY material_id
         )
         SELECT m.id AS material_id, m.sku, m.name, m.unit,
                COALESCE(est.q, 0)::bigint AS estimated_quantity, COALESCE(act.q, 0)::bigint AS actual_quantity,
                COALESCE(est.c, 0)::bigint AS estimated_cost_cents, COALESCE(act.c, 0)::bigint AS actual_cost_cents
         FROM est FULL JOIN act USING (material_id) JOIN materials m ON m.id = COALESCE(est.material_id, act.material_id)
         ORDER BY m.name",
    )
    .bind(work_order)
    .fetch_all(conn)
    .await
}

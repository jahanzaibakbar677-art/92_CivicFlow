use crate::dto::BudgetLine;
use civicflow_core::finance::utilization_percent;
use sqlx::PgPool;
use uuid::Uuid;

/// Budget, spend and open commitments per department for a calendar fiscal year.
pub async fn budget_lines(
    db: &PgPool,
    municipality: Uuid,
    department: Option<Uuid>,
    year: i32,
) -> sqlx::Result<Vec<BudgetLine>> {
    let mut lines: Vec<BudgetLine> = sqlx::query_as(
        "SELECT d.id AS department_id, d.name AS department_name, $3::int AS fiscal_year,
                COALESCE(b.allocated_cents, 0) AS allocated_cents,
                COALESCE((SELECT sum(e.amount_cents) FROM expenditures e
                          WHERE e.department_id = d.id AND extract(year FROM e.incurred_on) = $3), 0)::bigint AS spent_cents,
                COALESCE((SELECT sum(w.estimated_cost_cents) FROM work_orders w
                          WHERE w.department_id = d.id AND w.status NOT IN ('completed','cancelled')
                            AND extract(year FROM COALESCE(w.planned_start, w.created_at)) = $3), 0)::bigint AS committed_cents
         FROM departments d LEFT JOIN budgets b ON b.department_id = d.id AND b.fiscal_year = $3
         WHERE d.municipality_id = $1 AND ($2::uuid IS NULL OR d.id = $2) ORDER BY d.name",
    )
    .bind(municipality)
    .bind(department)
    .bind(year)
    .fetch_all(db)
    .await?;
    for line in &mut lines {
        line.remaining_cents = line.allocated_cents - line.spent_cents;
        line.utilization_percent = utilization_percent(line.spent_cents, line.allocated_cents);
    }
    Ok(lines)
}

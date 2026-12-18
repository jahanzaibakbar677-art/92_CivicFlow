use crate::{
    dto::*,
    error::{ApiError, ApiResult},
    extract::Actor,
    models::*,
    repositories::{resources, support, work_orders as work_repo},
    state::AppState,
};
use civicflow_core::{ExpenseCategory, Permission};
use serde_json::json;
use uuid::Uuid;

pub async fn upsert_budget(state: &AppState, actor: &Actor, body: UpsertBudgetRequest) -> ApiResult<Budget> {
    actor.require(Permission::ManageBudgets)?;
    let municipality = actor.tenant()?;
    let mut tx = state.db.begin().await?;
    let budget: Budget = sqlx::query_as(
        "INSERT INTO budgets (municipality_id, department_id, fiscal_year, allocated_cents) VALUES ($1,$2,$3,$4)
         ON CONFLICT (department_id, fiscal_year) DO UPDATE SET allocated_cents = EXCLUDED.allocated_cents
           WHERE budgets.municipality_id = EXCLUDED.municipality_id
         RETURNING id, department_id, fiscal_year, allocated_cents",
    )
    .bind(municipality)
    .bind(body.department_id)
    .bind(body.fiscal_year)
    .bind(body.allocated_cents)
    .fetch_one(&mut *tx)
    .await?;
    support::audit(
        &mut tx,
        Some(municipality),
        Some(actor.id),
        "budget.set",
        "budget",
        budget.id,
        json!({ "fiscal_year": body.fiscal_year, "allocated_cents": body.allocated_cents }),
    )
    .await?;
    tx.commit().await?;
    Ok(budget)
}

pub async fn add_expenditure(
    state: &AppState,
    actor: &Actor,
    body: CreateExpenditureRequest,
) -> ApiResult<Expenditure> {
    actor.require(Permission::RecordExpenditure)?;
    actor.require_department(body.department_id)?;
    if matches!(body.category, ExpenseCategory::Material | ExpenseCategory::Labor) {
        return Err(ApiError::BadRequest("material and labor costs are recorded automatically from work".into()));
    }
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    if let Some(id) = body.work_order_id {
        let work_order = work_repo::find(&mut tx, scope, id, false).await?;
        if work_order.department_id != body.department_id {
            return Err(ApiError::BadRequest("the work order belongs to another department".into()));
        }
    }
    let record: Expenditure = sqlx::query_as(
        "INSERT INTO expenditures (municipality_id, department_id, work_order_id, category, amount_cents,
            description, incurred_on, recorded_by)
         VALUES ($1,$2,$3,$4,$5,$6,COALESCE($7, CURRENT_DATE),$8)
         RETURNING id, department_id, work_order_id, category, amount_cents, description, incurred_on, recorded_by",
    )
    .bind(scope.municipality)
    .bind(body.department_id)
    .bind(body.work_order_id)
    .bind(body.category)
    .bind(body.amount_cents)
    .bind(body.description.trim())
    .bind(body.incurred_on)
    .bind(actor.id)
    .fetch_one(&mut *tx)
    .await?;
    support::audit(
        &mut tx,
        Some(scope.municipality),
        Some(actor.id),
        "expenditure.recorded",
        "expenditure",
        record.id,
        json!({ "amount_cents": record.amount_cents }),
    )
    .await?;
    tx.commit().await?;
    Ok(record)
}

pub async fn cost_summary(state: &AppState, actor: &Actor, work_order_id: Uuid) -> ApiResult<CostSummary> {
    actor.require(Permission::ViewFinance)?;
    let mut conn = state.db.acquire().await?;
    let work_order = work_repo::find(&mut conn, actor.scope()?, work_order_id, false).await?;
    let materials = resources::resource_lines(&mut conn, work_order_id).await?;
    let (material, labor, other): (i64, i64, i64) = sqlx::query_as(
        "SELECT COALESCE(sum(amount_cents) FILTER (WHERE category = 'material'), 0)::bigint,
                COALESCE(sum(amount_cents) FILTER (WHERE category = 'labor'), 0)::bigint,
                COALESCE(sum(amount_cents) FILTER (WHERE category NOT IN ('material','labor')), 0)::bigint
         FROM expenditures WHERE work_order_id = $1",
    )
    .bind(work_order_id)
    .fetch_one(&mut *conn)
    .await?;
    let total = material + labor + other;
    Ok(CostSummary {
        estimated_cost_cents: work_order.estimated_cost_cents,
        planned_material_cost_cents: materials.iter().map(|m| m.estimated_cost_cents).sum(),
        actual_material_cost_cents: material,
        actual_labor_cost_cents: labor,
        actual_other_cost_cents: other,
        actual_total_cents: total,
        variance_cents: total - work_order.estimated_cost_cents,
        materials,
    })
}

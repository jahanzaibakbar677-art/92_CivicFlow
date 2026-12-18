use super::{created, ok, Created, Reply};
use crate::{
    dto::*,
    error::ApiError,
    extract::{Actor, ApiPath, ValidJson, ValidQuery},
    models::*,
    pagination::{fetch_page, Paged},
    repositories::finance as repo,
    services::finance as service,
    state::AppState,
};
use axum::extract::State;
use chrono::{Datelike, Utc};
use civicflow_core::Permission;
use uuid::Uuid;

/// Allocation, spend, commitments and utilisation per department.
#[utoipa::path(get, path = "/budgets", tag = "finance", params(PeriodQuery), responses((status = 200, body = Vec<BudgetLine>)))]
pub async fn budgets(
    State(s): State<AppState>,
    actor: Actor,
    ValidQuery(q): ValidQuery<PeriodQuery>,
) -> Reply<Vec<BudgetLine>> {
    actor.require(Permission::ViewFinance)?;
    let year = q.fiscal_year.unwrap_or_else(|| Utc::now().year());
    ok(repo::budget_lines(&s.db, actor.tenant()?, actor.department_scope(), year).await.map_err(ApiError::from)?)
}

#[utoipa::path(put, path = "/budgets", tag = "finance", request_body = UpsertBudgetRequest, responses((status = 200, body = Budget)))]
pub async fn put_budget(
    State(s): State<AppState>,
    actor: Actor,
    ValidJson(body): ValidJson<UpsertBudgetRequest>,
) -> Reply<Budget> {
    ok(service::upsert_budget(&s, &actor, body).await?)
}

#[utoipa::path(get, path = "/expenditures", tag = "finance", params(ExpenditureQuery), responses((status = 200, body = Paged<Expenditure>)))]
pub async fn expenditures(
    State(s): State<AppState>,
    actor: Actor,
    ValidQuery(q): ValidQuery<ExpenditureQuery>,
) -> Reply<Paged<Expenditure>> {
    actor.require(Permission::ViewFinance)?;
    let (municipality, own) = (actor.tenant()?, actor.department_scope());
    let (department, work_order, category, year) = (q.department_id, q.work_order_id, q.category, q.fiscal_year);
    let page = fetch_page(
        &s.db,
        "id, department_id, work_order_id, category, amount_cents, description, incurred_on, recorded_by",
        move |b| {
            b.push("FROM expenditures WHERE municipality_id = ").push_bind(municipality);
            if let Some(v) = own {
                b.push(" AND department_id = ").push_bind(v);
            }
            if let Some(v) = department {
                b.push(" AND department_id = ").push_bind(v);
            }
            if let Some(v) = work_order {
                b.push(" AND work_order_id = ").push_bind(v);
            }
            if let Some(v) = category {
                b.push(" AND category = ").push_bind(v);
            }
            if let Some(v) = year {
                b.push(" AND extract(year FROM incurred_on) = ").push_bind(v);
            }
        },
        &[("incurred_on", "incurred_on"), ("amount_cents", "amount_cents")],
        q.spec(),
    )
    .await?;
    ok(page)
}

/// Record equipment, contractor or other spend.
#[utoipa::path(post, path = "/expenditures", tag = "finance", request_body = CreateExpenditureRequest, responses((status = 201, body = Expenditure)))]
pub async fn add_expenditure(
    State(s): State<AppState>,
    actor: Actor,
    ValidJson(body): ValidJson<CreateExpenditureRequest>,
) -> Created<Expenditure> {
    created(service::add_expenditure(&s, &actor, body).await?)
}

/// Estimated against actual cost of a work order.
#[utoipa::path(get, path = "/work-orders/{id}/costs", tag = "finance", params(("id" = Uuid, Path)), responses((status = 200, body = CostSummary)))]
pub async fn costs(State(s): State<AppState>, actor: Actor, ApiPath(id): ApiPath<Uuid>) -> Reply<CostSummary> {
    ok(service::cost_summary(&s, &actor, id).await?)
}

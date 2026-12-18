use crate::{
    dto::*,
    error::{ApiError, ApiResult},
    extract::Actor,
    models::*,
    repositories::{requests as request_repo, support, work_orders as repo, workforce},
    services::requests::set_status,
    state::AppState,
};
use chrono::{DateTime, Utc};
use civicflow_core::{finance, Permission, RequestStatus, Role, TaskStatus, WorkOrderStatus as Status};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

pub async fn detail(conn: &mut PgConnection, work_order: WorkOrder) -> ApiResult<WorkOrderDetail> {
    Ok(WorkOrderDetail {
        requests: repo::linked_requests(conn, work_order.id).await?,
        tasks: repo::tasks(conn, work_order.id).await?,
        assignments: workforce::assignments_for(conn, work_order.id).await?,
        work_order,
    })
}

fn check_plan(start: Option<DateTime<Utc>>, end: Option<DateTime<Utc>>) -> ApiResult<()> {
    match (start, end) {
        (Some(s), Some(e)) if e <= s => Err(ApiError::BadRequest("planned_end must be after planned_start".into())),
        _ => Ok(()),
    }
}

fn ensure_open(status: Status) -> ApiResult<()> {
    if status.is_terminal() || status == Status::PendingInspection {
        return Err(ApiError::conflict("not_editable", format!("a {status} work order cannot be changed")));
    }
    Ok(())
}

async fn link_requests(conn: &mut PgConnection, actor: &Actor, work_order: &WorkOrder, ids: &[Uuid]) -> ApiResult<()> {
    let scope = actor.scope()?;
    // Lock in a stable order so two linkers cannot deadlock.
    let mut ids = ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    for id in ids {
        let request = request_repo::find(conn, scope, id, true).await?;
        if request.department_id != work_order.department_id {
            return Err(ApiError::conflict(
                "department_mismatch",
                format!("{} belongs to another department", request.reference),
            ));
        }
        if request.status != RequestStatus::Approved {
            return Err(ApiError::conflict("not_approved", format!("{} is not approved", request.reference)));
        }
        if request_repo::work_order_of(conn, id).await?.is_some() {
            return Err(ApiError::conflict(
                "has_work_order",
                format!("{} already has a work order", request.reference),
            ));
        }
        sqlx::query("INSERT INTO work_order_requests (work_order_id, request_id, municipality_id) VALUES ($1,$2,$3)")
            .bind(work_order.id)
            .bind(id)
            .bind(work_order.municipality_id)
            .execute(&mut *conn)
            .await?;
        if matches!(work_order.status, Status::InProgress | Status::OnHold | Status::Rework) {
            set_status(conn, &request, RequestStatus::InProgress, Some(actor.id), Some("added to work in progress"))
                .await?;
        }
        support::audit(
            conn,
            Some(work_order.municipality_id),
            Some(actor.id),
            "work_order.request_linked",
            "work_order",
            work_order.id,
            json!({ "request_id": id }),
        )
        .await?;
    }
    Ok(())
}

pub async fn create(state: &AppState, actor: &Actor, body: CreateWorkOrderRequest) -> ApiResult<WorkOrderDetail> {
    actor.require(Permission::ManageWorkOrders)?;
    actor.require_department(body.department_id)?;
    check_plan(body.planned_start, body.planned_end)?;
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    let active: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM departments WHERE id = $1 AND municipality_id = $2 AND active)",
    )
    .bind(body.department_id)
    .bind(scope.municipality)
    .fetch_one(&mut *tx)
    .await?;
    if !active {
        return Err(ApiError::BadRequest("department is not available".into()));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO work_orders (municipality_id, department_id, title, scope, priority, estimated_cost_cents,
            requires_inspection, planned_start, planned_end, created_by)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10) RETURNING id",
    )
    .bind(scope.municipality)
    .bind(body.department_id)
    .bind(body.title.trim())
    .bind(body.scope.trim())
    .bind(body.priority)
    .bind(body.estimated_cost_cents.unwrap_or(0))
    .bind(body.requires_inspection.unwrap_or(true))
    .bind(body.planned_start)
    .bind(body.planned_end)
    .bind(actor.id)
    .fetch_one(&mut *tx)
    .await?;
    let work_order = repo::find(&mut tx, scope, id, false).await?;
    support::audit(
        &mut tx,
        Some(scope.municipality),
        Some(actor.id),
        "work_order.created",
        "work_order",
        id,
        json!({}),
    )
    .await?;
    link_requests(&mut tx, actor, &work_order, &body.request_ids).await?;
    let result = detail(&mut tx, work_order).await?;
    tx.commit().await?;
    Ok(result)
}

pub async fn update(
    state: &AppState,
    actor: &Actor,
    id: Uuid,
    body: UpdateWorkOrderRequest,
) -> ApiResult<WorkOrderDetail> {
    actor.require(Permission::ManageWorkOrders)?;
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    let current = repo::find(&mut tx, scope, id, true).await?;
    if current.version != body.version {
        return Err(ApiError::stale());
    }
    ensure_open(current.status)?;
    check_plan(body.planned_start.or(current.planned_start), body.planned_end.or(current.planned_end))?;
    sqlx::query(
        "UPDATE work_orders SET title = COALESCE($2, title), scope = COALESCE($3, scope),
            priority = COALESCE($4, priority), estimated_cost_cents = COALESCE($5, estimated_cost_cents),
            planned_start = COALESCE($6, planned_start), planned_end = COALESCE($7, planned_end),
            version = version + 1, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(body.title.as_deref().map(str::trim))
    .bind(body.scope.as_deref().map(str::trim))
    .bind(body.priority)
    .bind(body.estimated_cost_cents)
    .bind(body.planned_start)
    .bind(body.planned_end)
    .execute(&mut *tx)
    .await?;
    support::audit(&mut tx, Some(scope.municipality), Some(actor.id), "work_order.updated", "work_order", id,
        json!({ "estimated_cost_before": current.estimated_cost_cents, "estimated_cost_after": body.estimated_cost_cents })).await?;
    let work_order = repo::find(&mut tx, scope, id, false).await?;
    let result = detail(&mut tx, work_order).await?;
    tx.commit().await?;
    Ok(result)
}

async fn move_to(conn: &mut PgConnection, actor: &Actor, current: &WorkOrder, next: Status) -> ApiResult<()> {
    if !current.status.can_transition_to(next) {
        return Err(ApiError::conflict(
            "invalid_transition",
            format!("a {} work order cannot become {next}", current.status),
        ));
    }
    sqlx::query(
        "UPDATE work_orders SET status = $2, version = version + 1, updated_at = now(),
            started_at = COALESCE(started_at, CASE WHEN $2 = 'in_progress' THEN now() END) WHERE id = $1",
    )
    .bind(current.id)
    .bind(next)
    .execute(&mut *conn)
    .await?;
    support::audit(
        conn,
        Some(current.municipality_id),
        Some(actor.id),
        "work_order.status_changed",
        "work_order",
        current.id,
        json!({ "from": current.status, "to": next }),
    )
    .await?;
    Ok(())
}

pub async fn change_status(
    state: &AppState,
    actor: &Actor,
    id: Uuid,
    body: ChangeWorkOrderStatus,
) -> ApiResult<WorkOrderDetail> {
    match body.status {
        Status::Scheduled | Status::Cancelled => actor.require(Permission::ManageWorkOrders)?,
        Status::InProgress | Status::OnHold => actor.require(Permission::UpdateProgress)?,
        _ => return Err(ApiError::conflict("managed_by_workflow", "use completion, inspection or approval endpoints")),
    }
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    let current = repo::find(&mut tx, scope, id, true).await?;
    if current.version != body.version {
        return Err(ApiError::stale());
    }
    if body.status == Status::Scheduled && (current.planned_start.is_none() || current.planned_end.is_none()) {
        return Err(ApiError::conflict("plan_required", "set planned_start and planned_end before scheduling"));
    }
    if body.status == Status::InProgress {
        let staffed: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM assignments WHERE work_order_id = $1 AND status = 'scheduled')",
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
        if !staffed {
            return Err(ApiError::conflict("unassigned", "assign a crew or worker before starting"));
        }
    }
    move_to(&mut tx, actor, &current, body.status).await?;

    let linked = repo::linked_requests(&mut tx, id).await?;
    // The actor may not hold a request-level view (field workers), so the
    // cascade reads linked requests with the work order's own tenancy.
    let tenant = crate::extract::Scope {
        municipality: current.municipality_id,
        department: None,
        citizen: None,
        worker: None,
        inspector: None,
    };
    for item in linked {
        let request = request_repo::find(&mut tx, tenant, item.id, true).await?;
        match body.status {
            Status::InProgress if request.status == RequestStatus::Approved => {
                set_status(&mut tx, &request, RequestStatus::InProgress, Some(actor.id), Some("work started")).await?;
            }
            Status::Cancelled if request.status == RequestStatus::InProgress => {
                set_status(&mut tx, &request, RequestStatus::Approved, Some(actor.id), Some("work order cancelled"))
                    .await?;
            }
            _ => {}
        }
    }
    if body.status == Status::Cancelled {
        repo::release_schedule(&mut tx, id, "cancelled").await?;
        sqlx::query("DELETE FROM work_order_requests WHERE work_order_id = $1").bind(id).execute(&mut *tx).await?;
    }
    let work_order = repo::find(&mut tx, scope, id, false).await?;
    let result = detail(&mut tx, work_order).await?;
    tx.commit().await?;
    Ok(result)
}

pub async fn link(
    state: &AppState,
    actor: &Actor,
    id: Uuid,
    body: LinkWorkOrderRequests,
) -> ApiResult<WorkOrderDetail> {
    actor.require(Permission::ManageWorkOrders)?;
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    let work_order = repo::find(&mut tx, scope, id, true).await?;
    ensure_open(work_order.status)?;
    link_requests(&mut tx, actor, &work_order, &body.request_ids).await?;
    let result = detail(&mut tx, work_order).await?;
    tx.commit().await?;
    Ok(result)
}

/// A task may only be given to an active field worker of the same department.
async fn ensure_assignable(conn: &mut PgConnection, work_order: &WorkOrder, user: Uuid) -> ApiResult<()> {
    let ok: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM users WHERE id = $1 AND department_id = $2 AND role = 'field_worker' AND status = 'active')",
    )
    .bind(user)
    .bind(work_order.department_id)
    .fetch_one(conn)
    .await?;
    if ok {
        Ok(())
    } else {
        Err(ApiError::BadRequest("assignee must be an active field worker of this department".into()))
    }
}

pub async fn add_task(state: &AppState, actor: &Actor, id: Uuid, body: CreateTaskRequest) -> ApiResult<Task> {
    actor.require(Permission::ManageWorkOrders)?;
    let mut tx = state.db.begin().await?;
    let work_order = repo::find(&mut tx, actor.scope()?, id, true).await?;
    ensure_open(work_order.status)?;
    if let Some(user) = body.assigned_user_id {
        ensure_assignable(&mut tx, &work_order, user).await?;
    }
    let task: Task = sqlx::query_as(&format!(
        "INSERT INTO work_order_tasks (work_order_id, title, description, assigned_user_id, estimated_minutes)
         VALUES ($1,$2,$3,$4,$5) RETURNING {}",
        repo::TASK_COLUMNS
    ))
    .bind(id)
    .bind(body.title.trim())
    .bind(body.description.as_deref().unwrap_or(""))
    .bind(body.assigned_user_id)
    .bind(body.estimated_minutes.unwrap_or(0))
    .fetch_one(&mut *tx)
    .await?;
    support::audit(
        &mut tx,
        Some(work_order.municipality_id),
        Some(actor.id),
        "task.created",
        "work_order",
        id,
        json!({ "task_id": task.id, "assigned_user_id": task.assigned_user_id }),
    )
    .await?;
    tx.commit().await?;
    Ok(task)
}

pub async fn update_task(state: &AppState, actor: &Actor, task_id: Uuid, body: UpdateTaskRequest) -> ApiResult<Task> {
    actor.require(Permission::UpdateProgress)?;
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    let work_order_id: Uuid = sqlx::query_scalar("SELECT work_order_id FROM work_order_tasks WHERE id = $1")
        .bind(task_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(ApiError::NotFound("task"))?;
    // Locking the work order first serialises task updates with completion.
    let work_order = repo::find(&mut tx, scope, work_order_id, true).await.map_err(|_| ApiError::NotFound("task"))?;
    ensure_open(work_order.status)?;
    let current: Task =
        sqlx::query_as(&format!("SELECT {} FROM work_order_tasks WHERE id = $1 FOR UPDATE", repo::TASK_COLUMNS))
            .bind(task_id)
            .fetch_one(&mut *tx)
            .await?;
    if actor.role == Role::FieldWorker
        && (current.assigned_user_id != Some(actor.id) || body.assigned_user_id.is_some())
    {
        return Err(ApiError::Forbidden);
    }
    let records_work = body.status.is_some() || body.progress_percent.is_some() || body.minutes_worked.is_some();
    if records_work && !matches!(work_order.status, Status::InProgress | Status::Rework) {
        return Err(ApiError::conflict("not_started", "progress can only be recorded while work is in progress"));
    }
    if let Some(user) = body.assigned_user_id {
        ensure_assignable(&mut tx, &work_order, user).await?;
    }
    let status = body.status.unwrap_or(current.status);
    let percent =
        if status == TaskStatus::Done { 100 } else { body.progress_percent.unwrap_or(current.progress_percent) };
    let task: Task = sqlx::query_as(&format!(
        "UPDATE work_order_tasks SET status = $2, progress_percent = $3,
            actual_minutes = actual_minutes + $4, assigned_user_id = COALESCE($5, assigned_user_id)
         WHERE id = $1 RETURNING {}",
        repo::TASK_COLUMNS
    ))
    .bind(task_id)
    .bind(status)
    .bind(percent)
    .bind(body.minutes_worked.unwrap_or(0))
    .bind(body.assigned_user_id)
    .fetch_one(&mut *tx)
    .await?;

    if let Some(minutes) = body.minutes_worked {
        let worker = task.assigned_user_id.unwrap_or(actor.id);
        let rate: i64 =
            sqlx::query_scalar("SELECT COALESCE((SELECT hourly_rate_cents FROM staff_profiles WHERE user_id = $1), 0)")
                .bind(worker)
                .fetch_one(&mut *tx)
                .await?;
        let amount = finance::labor_cost_cents(minutes, rate)
            .ok_or_else(|| ApiError::BadRequest("labour cost is out of range".into()))?;
        sqlx::query(
            "INSERT INTO expenditures (municipality_id, department_id, work_order_id, category, amount_cents, description, recorded_by)
             VALUES ($1,$2,$3,'labor',$4,$5,$6)",
        )
        .bind(work_order.municipality_id)
        .bind(work_order.department_id)
        .bind(work_order.id)
        .bind(amount)
        .bind(format!("{minutes} minutes on task: {}", task.title))
        .bind(actor.id)
        .execute(&mut *tx)
        .await?;
    }
    if let Some(note) = body.note.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
        repo::add_progress(&mut tx, work_order.id, Some(task_id), actor.id, note).await?;
    }
    support::audit(
        &mut tx,
        Some(work_order.municipality_id),
        Some(actor.id),
        "task.updated",
        "work_order",
        work_order.id,
        json!({ "task_id": task_id, "status": task.status, "assigned_user_id": task.assigned_user_id }),
    )
    .await?;
    tx.commit().await?;
    Ok(task)
}

pub async fn add_progress(
    state: &AppState,
    actor: &Actor,
    id: Uuid,
    body: CreateProgressRequest,
) -> ApiResult<Progress> {
    actor.require(Permission::UpdateProgress)?;
    let mut tx = state.db.begin().await?;
    let work_order = repo::find(&mut tx, actor.scope()?, id, true).await?;
    ensure_open(work_order.status)?;
    if let Some(task) = body.task_id {
        let belongs: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM work_order_tasks WHERE id = $1 AND work_order_id = $2)")
                .bind(task)
                .bind(id)
                .fetch_one(&mut *tx)
                .await?;
        if !belongs {
            return Err(ApiError::BadRequest("task does not belong to this work order".into()));
        }
    }
    let progress = repo::add_progress(&mut tx, id, body.task_id, actor.id, body.note.trim()).await?;
    tx.commit().await?;
    Ok(progress)
}

pub async fn submit_completion(
    state: &AppState,
    actor: &Actor,
    id: Uuid,
    body: SubmitCompletionRequest,
) -> ApiResult<WorkOrderDetail> {
    actor.require(Permission::UpdateProgress)?;
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    let current = repo::find(&mut tx, scope, id, true).await?;
    if current.version != body.version {
        return Err(ApiError::stale());
    }
    let unfinished: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_order_tasks WHERE work_order_id = $1 AND status NOT IN ('done','skipped')",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if unfinished > 0 {
        return Err(ApiError::conflict("tasks_unfinished", format!("{unfinished} task(s) are not finished")));
    }
    move_to(&mut tx, actor, &current, Status::PendingInspection).await?;
    sqlx::query("UPDATE work_orders SET submitted_at = now(), completion_notes = $2 WHERE id = $1")
        .bind(id)
        .bind(body.completion_notes.trim())
        .execute(&mut *tx)
        .await?;
    support::notify_managers(
        &mut tx,
        current.department_id,
        "completion_submitted",
        "Work awaiting approval",
        &current.reference,
        None,
    )
    .await?;
    let work_order = repo::find(&mut tx, scope, id, false).await?;
    let result = detail(&mut tx, work_order).await?;
    tx.commit().await?;
    Ok(result)
}

/// An approver rejects a submission; any open inspection of it is cancelled.
pub async fn request_rework(
    state: &AppState,
    actor: &Actor,
    id: Uuid,
    body: ReworkRequest,
) -> ApiResult<WorkOrderDetail> {
    actor.require(Permission::ApproveCompletion)?;
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    let current = repo::find(&mut tx, scope, id, true).await?;
    if current.version != body.version {
        return Err(ApiError::stale());
    }
    move_to(&mut tx, actor, &current, Status::Rework).await?;
    sqlx::query("UPDATE inspections SET status = 'cancelled' WHERE work_order_id = $1 AND status = 'scheduled'")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    repo::add_progress(&mut tx, id, None, actor.id, &format!("Rework requested: {}", body.reason.trim())).await?;
    let work_order = repo::find(&mut tx, scope, id, false).await?;
    let result = detail(&mut tx, work_order).await?;
    tx.commit().await?;
    Ok(result)
}

/// Completion approval: resolves linked requests and releases the schedule.
pub async fn approve(state: &AppState, actor: &Actor, id: Uuid, version: i32) -> ApiResult<WorkOrderDetail> {
    actor.require(Permission::ApproveCompletion)?;
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    let current = repo::find(&mut tx, scope, id, true).await?;
    if current.version != version {
        return Err(ApiError::stale());
    }
    if current.requires_inspection {
        let passed: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM inspections i JOIN work_orders w ON w.id = i.work_order_id
              WHERE w.id = $1 AND i.status = 'passed' AND i.completed_at >= w.submitted_at)",
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
        if !passed {
            return Err(ApiError::conflict(
                "inspection_required",
                "a passed inspection of this submission is required",
            ));
        }
    }
    move_to(&mut tx, actor, &current, Status::Completed).await?;
    sqlx::query("UPDATE work_orders SET completed_at = now(), approved_by = $2 WHERE id = $1")
        .bind(id)
        .bind(actor.id)
        .execute(&mut *tx)
        .await?;
    for item in repo::linked_requests(&mut tx, id).await? {
        let request = request_repo::find(&mut tx, scope, item.id, true).await?;
        if request.status == RequestStatus::InProgress {
            set_status(
                &mut tx,
                &request,
                RequestStatus::Resolved,
                Some(actor.id),
                Some("work completed; please confirm"),
            )
            .await?;
        }
    }
    repo::release_schedule(&mut tx, id, "completed").await?;
    let work_order = repo::find(&mut tx, scope, id, false).await?;
    let result = detail(&mut tx, work_order).await?;
    tx.commit().await?;
    Ok(result)
}

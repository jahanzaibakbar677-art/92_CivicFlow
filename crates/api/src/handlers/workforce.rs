use super::{created, ok, Created, Reply};
use crate::{
    dto::*,
    error::ApiError,
    extract::{Actor, ApiPath, ValidJson, ValidQuery},
    models::*,
    pagination::{fetch_page, Paged},
    repositories::workforce as repo,
    services::workforce as service,
    state::AppState,
};
use axum::extract::State;
use civicflow_core::Permission;
use uuid::Uuid;

#[utoipa::path(get, path = "/staff", tag = "workforce", params(StaffQuery), responses((status = 200, body = Paged<StaffMember>)))]
pub async fn list_staff(
    State(s): State<AppState>,
    actor: Actor,
    ValidQuery(q): ValidQuery<StaffQuery>,
) -> Reply<Paged<StaffMember>> {
    actor.require(Permission::ViewStaff)?;
    let (municipality, own) = (actor.tenant()?, actor.department_scope());
    let (role, department, skill) = (q.role, q.department_id, q.skill.clone().map(|v| v.to_lowercase()));
    let page = fetch_page(
        &s.db,
        repo::STAFF_COLUMNS,
        move |b| {
            b.push("FROM users u LEFT JOIN staff_profiles p ON p.user_id = u.id WHERE u.role <> 'citizen' AND u.municipality_id = ")
                .push_bind(municipality);
            if let Some(v) = own { b.push(" AND u.department_id = ").push_bind(v); }
            if let Some(v) = role { b.push(" AND u.role = ").push_bind(v); }
            if let Some(v) = department { b.push(" AND u.department_id = ").push_bind(v); }
            if let Some(v) = &skill { b.push(" AND ").push_bind(v.clone()).push(" = ANY(p.skills)"); }
        },
        &[("full_name", "u.full_name"), ("role", "u.role")],
        q.spec(),
    )
    .await?;
    let mut page: Paged<StaffMember> = page;
    for staff in &mut page.data {
        redact(&actor, staff);
    }
    ok(page)
}

fn redact(actor: &Actor, staff: &mut StaffMember) {
    if staff.id != actor.id && !actor.role.can(Permission::ViewFinance) {
        staff.hourly_rate_cents = None;
    }
}

#[utoipa::path(get, path = "/staff/{id}", tag = "workforce", params(("id" = Uuid, Path)), responses((status = 200, body = StaffDetail)))]
pub async fn get_staff(State(s): State<AppState>, actor: Actor, ApiPath(id): ApiPath<Uuid>) -> Reply<StaffDetail> {
    // Anyone on staff may read their own record.
    if actor.id != id {
        actor.require(Permission::ViewStaff)?;
    }
    let department = if actor.id == id { None } else { actor.department_scope() };
    let mut conn = s.db.acquire().await.map_err(ApiError::from)?;
    let mut staff = repo::staff(&mut conn, actor.tenant()?, department, id)
        .await
        .map_err(ApiError::from)?
        .ok_or(ApiError::NotFound("staff member"))?;
    redact(&actor, &mut staff);
    ok(StaffDetail {
        shifts: repo::shifts(&mut conn, id).await.map_err(ApiError::from)?,
        upcoming_time_off: repo::upcoming_time_off(&mut conn, id).await.map_err(ApiError::from)?,
        staff,
    })
}

#[utoipa::path(put, path = "/staff/{id}/profile", tag = "workforce", params(("id" = Uuid, Path)),
    request_body = UpsertStaffProfileRequest, responses((status = 200, body = StaffMember)))]
pub async fn put_profile(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<UpsertStaffProfileRequest>,
) -> Reply<StaffMember> {
    ok(service::upsert_profile(&s, &actor, id, body).await?)
}

#[utoipa::path(put, path = "/staff/{id}/shifts", tag = "workforce", params(("id" = Uuid, Path)), request_body = SetShiftsRequest,
    responses((status = 200, body = Vec<Shift>)))]
pub async fn put_shifts(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<SetShiftsRequest>,
) -> Reply<Vec<Shift>> {
    ok(service::set_shifts(&s, &actor, id, body).await?)
}

#[utoipa::path(post, path = "/staff/{id}/time-off", tag = "workforce", params(("id" = Uuid, Path)), request_body = CreateTimeOffRequest,
    responses((status = 201, body = TimeOff)))]
pub async fn add_time_off(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<CreateTimeOffRequest>,
) -> Created<TimeOff> {
    created(service::add_time_off(&s, &actor, id, body).await?)
}

/// Booked hours for the next seven days and open tasks, per field worker.
#[utoipa::path(get, path = "/workload", tag = "workforce", responses((status = 200, body = Vec<Workload>)))]
pub async fn workload(State(s): State<AppState>, actor: Actor) -> Reply<Vec<Workload>> {
    actor.require(Permission::ViewStaff)?;
    let rows = sqlx::query_as(
        "SELECT u.id AS user_id, u.full_name, u.department_id, COALESCE(p.weekly_capacity_hours, 40) AS weekly_capacity_hours,
            COALESCE((SELECT sum(extract(epoch FROM upper(x.r) - lower(x.r))) / 3600 FROM (
                SELECT sl.period * tstzrange(now(), now() + interval '7 days') AS r FROM assignment_slots sl
                WHERE sl.user_id = u.id AND sl.period && tstzrange(now(), now() + interval '7 days')) x), 0)::float8
              AS scheduled_hours_next_7_days,
            (SELECT count(*) FROM work_order_tasks t JOIN work_orders w ON w.id = t.work_order_id
              WHERE t.assigned_user_id = u.id AND t.status IN ('pending','in_progress')
                AND w.status NOT IN ('completed','cancelled')) AS open_tasks
         FROM users u LEFT JOIN staff_profiles p ON p.user_id = u.id
         WHERE u.municipality_id = $1 AND u.role = 'field_worker' AND u.status = 'active'
           AND ($2::uuid IS NULL OR u.department_id = $2) ORDER BY u.full_name",
    )
    .bind(actor.tenant()?)
    .bind(actor.department_scope())
    .fetch_all(&s.db)
    .await
    .map_err(ApiError::from)?;
    ok(rows)
}

#[utoipa::path(get, path = "/crews", tag = "workforce", responses((status = 200, body = Vec<Crew>)))]
pub async fn list_crews(State(s): State<AppState>, actor: Actor) -> Reply<Vec<Crew>> {
    actor.require(Permission::ViewStaff)?;
    let crews = sqlx::query_as(&format!(
        "SELECT {} FROM crews c WHERE c.municipality_id = $1 AND ($2::uuid IS NULL OR c.department_id = $2) ORDER BY c.name",
        repo::CREW_COLUMNS
    ))
    .bind(actor.tenant()?)
    .bind(actor.department_scope())
    .fetch_all(&s.db)
    .await
    .map_err(ApiError::from)?;
    ok(crews)
}

#[utoipa::path(post, path = "/crews", tag = "workforce", request_body = CreateCrewRequest, responses((status = 201, body = Crew)))]
pub async fn create_crew(
    State(s): State<AppState>,
    actor: Actor,
    ValidJson(body): ValidJson<CreateCrewRequest>,
) -> Created<Crew> {
    created(service::create_crew(&s, &actor, body).await?)
}

#[utoipa::path(put, path = "/crews/{id}/members", tag = "workforce", params(("id" = Uuid, Path)), request_body = SetCrewMembersRequest,
    responses((status = 200, body = Crew)))]
pub async fn set_members(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<SetCrewMembersRequest>,
) -> Reply<Crew> {
    ok(service::set_members(&s, &actor, id, body).await?)
}

/// Assignments; field workers see only their own.
#[utoipa::path(get, path = "/assignments", tag = "workforce", params(AssignmentQuery), responses((status = 200, body = Paged<Assignment>)))]
pub async fn list_assignments(
    State(s): State<AppState>,
    actor: Actor,
    ValidQuery(q): ValidQuery<AssignmentQuery>,
) -> Reply<Paged<Assignment>> {
    actor.require(Permission::ViewWorkOrders)?;
    let scope = actor.scope()?;
    let (user, work_order, from, to) = (q.user_id, q.work_order_id, q.from, q.to);
    let page = fetch_page(
        &s.db,
        repo::ASSIGNMENT_COLUMNS,
        move |b| {
            b.push("FROM assignments a JOIN work_orders w ON w.id = a.work_order_id WHERE a.municipality_id = ")
                .push_bind(scope.municipality);
            if let Some(v) = scope.department {
                b.push(" AND w.department_id = ").push_bind(v);
            }
            for v in [scope.worker, user].into_iter().flatten() {
                b.push(" AND EXISTS (SELECT 1 FROM assignment_slots x WHERE x.assignment_id = a.id AND x.user_id = ")
                    .push_bind(v)
                    .push(")");
            }
            if let Some(v) = scope.inspector {
                b.push(" AND EXISTS (SELECT 1 FROM inspections i WHERE i.work_order_id = w.id AND i.inspector_id = ")
                    .push_bind(v)
                    .push(")");
            }
            if let Some(v) = work_order {
                b.push(" AND a.work_order_id = ").push_bind(v);
            }
            if let Some(v) = from {
                b.push(" AND a.ends_at > ").push_bind(v);
            }
            if let Some(v) = to {
                b.push(" AND a.starts_at < ").push_bind(v);
            }
        },
        &[("starts_at", "a.starts_at"), ("created_at", "a.created_at")],
        q.spec(),
    )
    .await?;
    ok(page)
}

/// Assign a crew or a worker; double booking returns 409.
#[utoipa::path(post, path = "/work-orders/{id}/assignments", tag = "workforce", params(("id" = Uuid, Path)),
    request_body = CreateAssignmentRequest, responses((status = 201, body = Assignment)))]
pub async fn assign(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<CreateAssignmentRequest>,
) -> Created<Assignment> {
    created(service::assign(&s, &actor, id, body).await?)
}

#[utoipa::path(post, path = "/assignments/{id}/cancel", tag = "workforce", params(("id" = Uuid, Path)), responses((status = 200, body = Assignment)))]
pub async fn cancel_assignment(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
) -> Reply<Assignment> {
    ok(service::cancel_assignment(&s, &actor, id).await?)
}

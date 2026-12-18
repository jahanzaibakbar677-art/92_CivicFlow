use crate::{
    dto::*,
    error::{ApiError, ApiResult},
    extract::Actor,
    models::*,
    repositories::{support, work_orders as work_repo, workforce as repo},
    state::AppState,
};
use chrono::{DateTime, Utc};
use civicflow_core::{Permission, Role, WorkOrderStatus};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

/// A staff member the actor is allowed to manage.
async fn managed_staff(conn: &mut PgConnection, actor: &Actor, user: Uuid) -> ApiResult<StaffMember> {
    actor.require(Permission::ManageWorkforce)?;
    repo::staff(conn, actor.tenant()?, actor.department_scope(), user).await?.ok_or(ApiError::NotFound("staff member"))
}

pub async fn upsert_profile(
    state: &AppState,
    actor: &Actor,
    user: Uuid,
    body: UpsertStaffProfileRequest,
) -> ApiResult<StaffMember> {
    let mut tx = state.db.begin().await?;
    managed_staff(&mut tx, actor, user).await?;
    let skills: Vec<String> =
        body.skills.iter().map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty() && s.len() <= 60).collect();
    sqlx::query(
        "INSERT INTO staff_profiles (user_id, job_title, hourly_rate_cents, weekly_capacity_hours, skills)
         VALUES ($1,$2,$3,$4,$5) ON CONFLICT (user_id) DO UPDATE SET job_title = EXCLUDED.job_title,
         hourly_rate_cents = EXCLUDED.hourly_rate_cents, weekly_capacity_hours = EXCLUDED.weekly_capacity_hours,
         skills = EXCLUDED.skills",
    )
    .bind(user)
    .bind(body.job_title.trim())
    .bind(body.hourly_rate_cents)
    .bind(body.weekly_capacity_hours)
    .bind(&skills)
    .execute(&mut *tx)
    .await?;
    support::audit(
        &mut tx,
        actor.municipality_id,
        Some(actor.id),
        "staff.profile_updated",
        "user",
        user,
        json!({ "hourly_rate_cents": body.hourly_rate_cents }),
    )
    .await?;
    let staff = managed_staff(&mut tx, actor, user).await?;
    tx.commit().await?;
    Ok(staff)
}

pub async fn set_shifts(state: &AppState, actor: &Actor, user: Uuid, body: SetShiftsRequest) -> ApiResult<Vec<Shift>> {
    if body.shifts.iter().any(|s| s.end_time <= s.start_time) {
        return Err(ApiError::BadRequest("end_time must be after start_time".into()));
    }
    let mut tx = state.db.begin().await?;
    managed_staff(&mut tx, actor, user).await?;
    sqlx::query("DELETE FROM staff_shifts WHERE user_id = $1").bind(user).execute(&mut *tx).await?;
    for shift in &body.shifts {
        sqlx::query("INSERT INTO staff_shifts (user_id, weekday, start_time, end_time) VALUES ($1,$2,$3,$4)")
            .bind(user)
            .bind(shift.weekday)
            .bind(shift.start_time)
            .bind(shift.end_time)
            .execute(&mut *tx)
            .await?;
    }
    let shifts = repo::shifts(&mut tx, user).await?;
    support::audit(&mut tx, actor.municipality_id, Some(actor.id), "staff.shifts_updated", "user", user, json!({}))
        .await?;
    tx.commit().await?;
    Ok(shifts)
}

/// Serialises scheduling decisions about one person (assignments against time off).
async fn lock_person(conn: &mut PgConnection, user: Uuid) -> sqlx::Result<()> {
    sqlx::query("SELECT 1 FROM users WHERE id = $1 FOR UPDATE").bind(user).execute(conn).await?;
    Ok(())
}

pub async fn add_time_off(
    state: &AppState,
    actor: &Actor,
    user: Uuid,
    body: CreateTimeOffRequest,
) -> ApiResult<TimeOff> {
    if body.ends_at <= body.starts_at {
        return Err(ApiError::BadRequest("ends_at must be after starts_at".into()));
    }
    let mut tx = state.db.begin().await?;
    managed_staff(&mut tx, actor, user).await?;
    lock_person(&mut tx, user).await?;
    let booked: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM assignment_slots WHERE user_id = $1 AND period && tstzrange($2, $3))",
    )
    .bind(user)
    .bind(body.starts_at)
    .bind(body.ends_at)
    .fetch_one(&mut *tx)
    .await?;
    if booked {
        return Err(ApiError::conflict("schedule_conflict", "cancel the overlapping assignments first"));
    }
    let time_off = sqlx::query_as(
        "INSERT INTO staff_time_off (user_id, starts_at, ends_at, reason) VALUES ($1,$2,$3,$4)
         RETURNING id, user_id, starts_at, ends_at, reason",
    )
    .bind(user)
    .bind(body.starts_at)
    .bind(body.ends_at)
    .bind(body.reason.trim())
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(time_off)
}

pub async fn create_crew(state: &AppState, actor: &Actor, body: CreateCrewRequest) -> ApiResult<Crew> {
    actor.require(Permission::ManageWorkforce)?;
    actor.require_department(body.department_id)?;
    let municipality = actor.tenant()?;
    let mut tx = state.db.begin().await?;
    let id: Uuid =
        sqlx::query_scalar("INSERT INTO crews (municipality_id, department_id, name) VALUES ($1,$2,$3) RETURNING id")
            .bind(municipality)
            .bind(body.department_id)
            .bind(body.name.trim())
            .fetch_one(&mut *tx)
            .await?;
    support::audit(&mut tx, Some(municipality), Some(actor.id), "crew.created", "crew", id, json!({})).await?;
    let crew = repo::crew(&mut tx, municipality, id).await?.ok_or(ApiError::NotFound("crew"))?;
    tx.commit().await?;
    Ok(crew)
}

/// A person is available if not on leave and, when shifts are defined, every
/// local day touched is a shift day (and a same-day booking fits the shift).
async fn ensure_available(
    conn: &mut PgConnection,
    municipality: Uuid,
    user: Uuid,
    starts: DateTime<Utc>,
    ends: DateTime<Utc>,
) -> ApiResult<()> {
    let away: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM staff_time_off WHERE user_id = $1 AND tstzrange(starts_at, ends_at) && tstzrange($2, $3))",
    )
    .bind(user)
    .bind(starts)
    .bind(ends)
    .fetch_one(&mut *conn)
    .await?;
    if away {
        return Err(ApiError::conflict("unavailable", "the worker has time off in that period"));
    }
    let outside_shift: bool = sqlx::query_scalar(
        "WITH local AS (
            SELECT $3::timestamptz AT TIME ZONE m.timezone AS s, $4::timestamptz AT TIME ZONE m.timezone AS e
            FROM municipalities m WHERE m.id = $1
         ), days AS (
            SELECT d::date AS day, s, e FROM local,
                 generate_series(s::date, (e - interval '1 microsecond')::date, interval '1 day') d
         )
         SELECT EXISTS(SELECT 1 FROM staff_shifts WHERE user_id = $2) AND EXISTS(
            SELECT 1 FROM days WHERE NOT EXISTS(
               SELECT 1 FROM staff_shifts sh WHERE sh.user_id = $2 AND sh.weekday = extract(isodow FROM days.day)
                 AND (s::date <> e::date OR (sh.start_time <= s::time AND sh.end_time >= e::time))))",
    )
    .bind(municipality)
    .bind(user)
    .bind(starts)
    .bind(ends)
    .fetch_one(conn)
    .await?;
    if outside_shift {
        return Err(ApiError::conflict("outside_shift", "the period is outside the worker's scheduled shifts"));
    }
    Ok(())
}

async fn add_slot(
    conn: &mut PgConnection,
    assignment: Uuid,
    user: Uuid,
    starts: DateTime<Utc>,
    ends: DateTime<Utc>,
) -> ApiResult<()> {
    sqlx::query("INSERT INTO assignment_slots (assignment_id, user_id, period) VALUES ($1, $2, tstzrange($3, $4))")
        .bind(assignment)
        .bind(user)
        .bind(starts)
        .bind(ends)
        .execute(conn)
        .await?;
    Ok(())
}

/// Replaces crew membership and keeps the crew's unfinished assignments in step.
pub async fn set_members(
    state: &AppState,
    actor: &Actor,
    crew_id: Uuid,
    body: SetCrewMembersRequest,
) -> ApiResult<Crew> {
    actor.require(Permission::ManageWorkforce)?;
    let municipality = actor.tenant()?;
    let mut members = body.member_ids.clone();
    members.sort_unstable();
    members.dedup();
    if body.lead_user_id.is_some_and(|lead| !members.contains(&lead)) {
        return Err(ApiError::BadRequest("lead_user_id must be one of member_ids".into()));
    }
    let mut tx = state.db.begin().await?;
    sqlx::query("SELECT 1 FROM crews WHERE id = $1 FOR UPDATE").bind(crew_id).execute(&mut *tx).await?;
    let crew = repo::crew(&mut tx, municipality, crew_id).await?.ok_or(ApiError::NotFound("crew"))?;
    actor.require_department(crew.department_id).map_err(|_| ApiError::NotFound("crew"))?;
    let eligible: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM users WHERE id = ANY($1) AND department_id = $2 AND role = 'field_worker' AND status = 'active'",
    )
    .bind(&members)
    .bind(crew.department_id)
    .fetch_one(&mut *tx)
    .await?;
    if eligible != members.len() as i64 {
        return Err(ApiError::BadRequest("members must be active field workers of the crew's department".into()));
    }
    sqlx::query("DELETE FROM crew_members WHERE crew_id = $1").bind(crew_id).execute(&mut *tx).await?;
    for user in &members {
        sqlx::query("INSERT INTO crew_members (crew_id, user_id, is_lead) VALUES ($1,$2,$3)")
            .bind(crew_id)
            .bind(user)
            .bind(body.lead_user_id == Some(*user))
            .execute(&mut *tx)
            .await?;
    }
    // Departed members keep past slots only.
    sqlx::query(
        "DELETE FROM assignment_slots s USING assignments a WHERE a.id = s.assignment_id AND a.crew_id = $1
           AND a.status = 'scheduled' AND lower(s.period) > now() AND NOT (s.user_id = ANY($2))",
    )
    .bind(crew_id)
    .bind(&members)
    .execute(&mut *tx)
    .await?;
    let upcoming: Vec<(Uuid, DateTime<Utc>, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, starts_at, ends_at FROM assignments WHERE crew_id = $1 AND status = 'scheduled' AND ends_at > now()",
    )
    .bind(crew_id)
    .fetch_all(&mut *tx)
    .await?;
    for (assignment, starts, ends) in upcoming {
        for user in &members {
            let present: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM assignment_slots WHERE assignment_id = $1 AND user_id = $2)",
            )
            .bind(assignment)
            .bind(user)
            .fetch_one(&mut *tx)
            .await?;
            if !present {
                let from = starts.max(Utc::now());
                lock_person(&mut tx, *user).await?;
                ensure_available(&mut tx, municipality, *user, from, ends).await?;
                add_slot(&mut tx, assignment, *user, from, ends).await?;
            }
        }
    }
    support::audit(
        &mut tx,
        Some(municipality),
        Some(actor.id),
        "crew.members_changed",
        "crew",
        crew_id,
        json!({ "members": members }),
    )
    .await?;
    let crew = repo::crew(&mut tx, municipality, crew_id).await?.ok_or(ApiError::NotFound("crew"))?;
    tx.commit().await?;
    Ok(crew)
}

pub async fn assign(
    state: &AppState,
    actor: &Actor,
    work_order_id: Uuid,
    body: CreateAssignmentRequest,
) -> ApiResult<Assignment> {
    actor.require(Permission::ManageWorkforce)?;
    if body.crew_id.is_some() == body.user_id.is_some() {
        return Err(ApiError::BadRequest("supply exactly one of crew_id or user_id".into()));
    }
    if body.ends_at <= body.starts_at || body.ends_at <= Utc::now() {
        return Err(ApiError::BadRequest("the period must end after it starts and in the future".into()));
    }
    if body.ends_at - body.starts_at > chrono::Duration::days(31) {
        return Err(ApiError::BadRequest("an assignment cannot exceed 31 days".into()));
    }
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    let work_order = work_repo::find(&mut tx, scope, work_order_id, true).await?;
    if work_order.status.is_terminal() || work_order.status == WorkOrderStatus::PendingInspection {
        return Err(ApiError::conflict("not_editable", format!("cannot assign to a {} work order", work_order.status)));
    }
    let people: Vec<Uuid> = match (body.crew_id, body.user_id) {
        (Some(crew_id), _) => {
            sqlx::query("SELECT 1 FROM crews WHERE id = $1 FOR UPDATE").bind(crew_id).execute(&mut *tx).await?;
            let crew = repo::crew(&mut tx, scope.municipality, crew_id)
                .await?
                .filter(|c| c.active && c.department_id == work_order.department_id)
                .ok_or_else(|| ApiError::BadRequest("crew is not available to this department".into()))?;
            if crew.member_ids.is_empty() {
                return Err(ApiError::BadRequest("the crew has no members".into()));
            }
            crew.member_ids
        }
        (None, Some(user)) => {
            let staff = repo::staff(&mut tx, scope.municipality, Some(work_order.department_id), user)
                .await?
                .filter(|s| s.role == Role::FieldWorker && s.status == civicflow_core::AccountStatus::Active)
                .ok_or_else(|| ApiError::BadRequest("user must be an active field worker of this department".into()))?;
            vec![staff.id]
        }
        (None, None) => Vec::new(),
    };
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO assignments (municipality_id, work_order_id, crew_id, user_id, starts_at, ends_at, created_by)
         VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING id",
    )
    .bind(scope.municipality)
    .bind(work_order_id)
    .bind(body.crew_id)
    .bind(body.user_id)
    .bind(body.starts_at)
    .bind(body.ends_at)
    .bind(actor.id)
    .fetch_one(&mut *tx)
    .await?;
    for user in &people {
        lock_person(&mut tx, *user).await?;
        ensure_available(&mut tx, scope.municipality, *user, body.starts_at, body.ends_at).await?;
        add_slot(&mut tx, id, *user, body.starts_at, body.ends_at).await?;
        support::notify(&mut tx, *user, "assignment", "New work assignment", &work_order.reference, None).await?;
    }
    support::audit(
        &mut tx,
        Some(scope.municipality),
        Some(actor.id),
        "work_order.assigned",
        "work_order",
        work_order_id,
        json!({ "assignment_id": id, "crew_id": body.crew_id, "user_id": body.user_id }),
    )
    .await?;
    let assignment = sqlx::query_as(&format!("SELECT {} FROM assignments a WHERE a.id = $1", repo::ASSIGNMENT_COLUMNS))
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(assignment)
}

pub async fn cancel_assignment(state: &AppState, actor: &Actor, id: Uuid) -> ApiResult<Assignment> {
    actor.require(Permission::ManageWorkforce)?;
    let scope = actor.scope()?;
    let mut tx = state.db.begin().await?;
    let work_order_id: Uuid =
        sqlx::query_scalar("SELECT work_order_id FROM assignments WHERE id = $1 AND municipality_id = $2")
            .bind(id)
            .bind(scope.municipality)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(ApiError::NotFound("assignment"))?;
    work_repo::find(&mut tx, scope, work_order_id, true).await.map_err(|_| ApiError::NotFound("assignment"))?;
    let changed = sqlx::query("UPDATE assignments SET status = 'cancelled' WHERE id = $1 AND status = 'scheduled'")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    if changed.rows_affected() == 0 {
        return Err(ApiError::conflict("not_editable", "the assignment is no longer scheduled"));
    }
    sqlx::query("DELETE FROM assignment_slots WHERE assignment_id = $1").bind(id).execute(&mut *tx).await?;
    support::audit(
        &mut tx,
        Some(scope.municipality),
        Some(actor.id),
        "work_order.unassigned",
        "work_order",
        work_order_id,
        json!({ "assignment_id": id }),
    )
    .await?;
    let assignment = sqlx::query_as(&format!("SELECT {} FROM assignments a WHERE a.id = $1", repo::ASSIGNMENT_COLUMNS))
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(assignment)
}

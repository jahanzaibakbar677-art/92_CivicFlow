use crate::models::*;
use sqlx::PgConnection;
use uuid::Uuid;

pub const ASSIGNMENT_COLUMNS: &str = "a.id, a.work_order_id, a.crew_id, a.user_id, a.starts_at, a.ends_at, a.status,
    ARRAY(SELECT s.user_id FROM assignment_slots s WHERE s.assignment_id = a.id ORDER BY s.user_id) AS member_ids";

pub const CREW_COLUMNS: &str = "c.id, c.department_id, c.name, c.active,
    ARRAY(SELECT m.user_id FROM crew_members m WHERE m.crew_id = c.id ORDER BY m.user_id) AS member_ids,
    (SELECT m.user_id FROM crew_members m WHERE m.crew_id = c.id AND m.is_lead LIMIT 1) AS lead_user_id";

pub const STAFF_COLUMNS: &str = "u.id, u.full_name, u.email, u.role, u.department_id, u.status,
    COALESCE(p.job_title, '') AS job_title, COALESCE(p.hourly_rate_cents, 0) AS hourly_rate_cents,
    COALESCE(p.weekly_capacity_hours, 40) AS weekly_capacity_hours, COALESCE(p.skills, '{}') AS skills";

pub async fn assignments_for(conn: &mut PgConnection, work_order: Uuid) -> sqlx::Result<Vec<Assignment>> {
    sqlx::query_as(&format!(
        "SELECT {ASSIGNMENT_COLUMNS} FROM assignments a WHERE a.work_order_id = $1 ORDER BY a.starts_at"
    ))
    .bind(work_order)
    .fetch_all(conn)
    .await
}

pub async fn staff(
    conn: &mut PgConnection,
    municipality: Uuid,
    department: Option<Uuid>,
    id: Uuid,
) -> sqlx::Result<Option<StaffMember>> {
    sqlx::query_as(&format!(
        "SELECT {STAFF_COLUMNS} FROM users u LEFT JOIN staff_profiles p ON p.user_id = u.id
         WHERE u.id = $1 AND u.municipality_id = $2 AND u.role <> 'citizen' AND ($3::uuid IS NULL OR u.department_id = $3)"
    ))
    .bind(id)
    .bind(municipality)
    .bind(department)
    .fetch_optional(conn)
    .await
}

pub async fn shifts(conn: &mut PgConnection, user: Uuid) -> sqlx::Result<Vec<Shift>> {
    sqlx::query_as("SELECT weekday, start_time, end_time FROM staff_shifts WHERE user_id = $1 ORDER BY weekday")
        .bind(user)
        .fetch_all(conn)
        .await
}

pub async fn upcoming_time_off(conn: &mut PgConnection, user: Uuid) -> sqlx::Result<Vec<TimeOff>> {
    sqlx::query_as(
        "SELECT id, user_id, starts_at, ends_at, reason FROM staff_time_off
         WHERE user_id = $1 AND ends_at > now() ORDER BY starts_at",
    )
    .bind(user)
    .fetch_all(conn)
    .await
}

pub async fn crew(conn: &mut PgConnection, municipality: Uuid, id: Uuid) -> sqlx::Result<Option<Crew>> {
    sqlx::query_as(&format!("SELECT {CREW_COLUMNS} FROM crews c WHERE c.id = $1 AND c.municipality_id = $2"))
        .bind(id)
        .bind(municipality)
        .fetch_optional(conn)
        .await
}

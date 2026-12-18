//! Audit trail and in-app notifications, written inside the caller's transaction.
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

pub async fn audit(
    conn: &mut PgConnection,
    municipality: Option<Uuid>,
    actor: Option<Uuid>,
    action: &str,
    entity_type: &str,
    entity_id: Uuid,
    details: Value,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO audit_logs (municipality_id, actor_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, $3, $4, $5, $6)",
        municipality,
        actor,
        action,
        entity_type,
        entity_id,
        details
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn notify(
    conn: &mut PgConnection,
    user: Uuid,
    kind: &str,
    title: &str,
    body: &str,
    request: Option<Uuid>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO notifications (user_id, kind, title, body, request_id) VALUES ($1, $2, $3, $4, $5)",
        user,
        kind,
        title,
        body,
        request
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Notifies a department's managers, falling back to municipal administrators.
pub async fn notify_managers(
    conn: &mut PgConnection,
    department: Uuid,
    kind: &str,
    title: &str,
    body: &str,
    request: Option<Uuid>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "WITH managers AS (
            SELECT id FROM users WHERE department_id = $1 AND role = 'department_manager' AND status = 'active'
         ), fallback AS (
            SELECT u.id FROM users u JOIN departments d ON d.municipality_id = u.municipality_id
            WHERE d.id = $1 AND u.role = 'municipal_admin' AND u.status = 'active'
              AND NOT EXISTS (SELECT 1 FROM managers)
         )
         INSERT INTO notifications (user_id, kind, title, body, request_id)
         SELECT id, $2, $3, $4, $5 FROM (SELECT id FROM managers UNION SELECT id FROM fallback) t",
        department,
        kind,
        title,
        body,
        request
    )
    .execute(conn)
    .await?;
    Ok(())
}

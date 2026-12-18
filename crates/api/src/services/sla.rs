//! Escalation of overdue requests, run on a schedule and on demand.
use crate::repositories::support;
use chrono::{DateTime, Utc};
use civicflow_core::sla::escalation_level;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(sqlx::FromRow)]
struct Overdue {
    id: Uuid,
    municipality_id: Uuid,
    department_id: Uuid,
    reference: String,
    created_at: DateTime<Utc>,
    response_due_at: DateTime<Utc>,
    resolution_due_at: DateTime<Utc>,
    first_responded_at: Option<DateTime<Utc>>,
    escalation_level: i32,
}

/// Raises the escalation level of overdue requests and returns how many changed.
/// `municipality = None` covers every municipality with automatic escalation on.
/// `SKIP LOCKED` lets several instances run this without double-notifying.
pub async fn escalate_overdue(db: &PgPool, municipality: Option<Uuid>, now: DateTime<Utc>) -> sqlx::Result<u64> {
    let mut tx = db.begin().await?;
    let rows: Vec<Overdue> = sqlx::query_as(
        "SELECT r.id, r.municipality_id, r.department_id, r.reference, r.created_at, r.response_due_at,
                r.resolution_due_at, r.first_responded_at, r.escalation_level
         FROM service_requests r JOIN municipalities m ON m.id = r.municipality_id
         WHERE r.status NOT IN ('resolved','closed','rejected','cancelled','duplicate')
           AND r.escalation_level < 2
           AND (r.resolution_due_at < $1 OR (r.first_responded_at IS NULL AND r.response_due_at < $1))
           AND (($2::uuid IS NULL AND m.auto_escalation) OR r.municipality_id = $2)
         ORDER BY r.resolution_due_at LIMIT 500 FOR UPDATE OF r SKIP LOCKED",
    )
    .bind(now)
    .bind(municipality)
    .fetch_all(&mut *tx)
    .await?;
    let mut changed = 0;
    for row in rows {
        let missed_response = row.first_responded_at.is_none() && now > row.response_due_at;
        let level = escalation_level(row.created_at, row.resolution_due_at, now).max(i32::from(missed_response));
        if level <= row.escalation_level {
            continue;
        }
        sqlx::query("UPDATE service_requests SET escalation_level = $2, escalated_at = $3 WHERE id = $1")
            .bind(row.id)
            .bind(level)
            .bind(now)
            .execute(&mut *tx)
            .await?;
        let title = format!("Overdue request {} (level {level})", row.reference);
        support::notify_managers(&mut tx, row.department_id, "request_escalated", &title, &row.reference, Some(row.id))
            .await?;
        support::audit(
            &mut tx,
            Some(row.municipality_id),
            None,
            "request.escalated",
            "service_request",
            row.id,
            json!({ "level": level }),
        )
        .await?;
        changed += 1;
    }
    tx.commit().await?;
    Ok(changed)
}

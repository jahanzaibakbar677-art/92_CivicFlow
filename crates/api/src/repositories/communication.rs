use sqlx::PgPool;
use uuid::Uuid;

pub async fn mark_read(db: &PgPool, user: Uuid, only: Option<Uuid>) -> sqlx::Result<u64> {
    let result = sqlx::query!(
        "UPDATE notifications SET read_at = now() WHERE user_id = $1 AND read_at IS NULL AND ($2::uuid IS NULL OR id = $2)",
        user,
        only
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected())
}

pub async fn owns_notification(db: &PgPool, user: Uuid, id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM notifications WHERE id = $1 AND user_id = $2)")
        .bind(id)
        .bind(user)
        .fetch_one(db)
        .await
}

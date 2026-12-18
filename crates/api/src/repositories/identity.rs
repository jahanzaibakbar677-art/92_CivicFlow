use crate::models::User;
use civicflow_core::{AccountStatus, Role};
use sqlx::PgConnection;
use uuid::Uuid;

pub const USER_COLUMNS: &str =
    "id, municipality_id, department_id, email, full_name, phone, address, role, status, created_at";

pub struct NewUser<'a> {
    pub municipality_id: Option<Uuid>,
    pub department_id: Option<Uuid>,
    pub email: &'a str,
    pub password_hash: &'a str,
    pub full_name: &'a str,
    pub phone: Option<&'a str>,
    pub role: Role,
}

pub async fn insert(conn: &mut PgConnection, u: NewUser<'_>) -> sqlx::Result<Uuid> {
    sqlx::query_scalar!(
        "INSERT INTO users (municipality_id, department_id, email, password_hash, full_name, phone, role)
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
        u.municipality_id,
        u.department_id,
        u.email,
        u.password_hash,
        u.full_name,
        u.phone,
        u.role.as_str()
    )
    .fetch_one(conn)
    .await
}

pub async fn get(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<User>> {
    sqlx::query_as!(
        User,
        r#"SELECT id, municipality_id, department_id, email, full_name, phone, address,
                  role AS "role: Role", status AS "status: AccountStatus", created_at
           FROM users WHERE id = $1"#,
        id
    )
    .fetch_optional(conn)
    .await
}

pub struct Credentials {
    pub id: Uuid,
    pub password_hash: String,
    pub token_version: i32,
    pub active: bool,
}

pub async fn credentials_by_email(conn: &mut PgConnection, email: &str) -> sqlx::Result<Option<Credentials>> {
    sqlx::query_as!(
        Credentials,
        r#"SELECT u.id, u.password_hash, u.token_version,
                  (u.status = 'active' AND COALESCE(m.active, TRUE)) AS "active!"
           FROM users u LEFT JOIN municipalities m ON m.id = u.municipality_id
           WHERE lower(u.email) = lower($1)"#,
        email
    )
    .fetch_optional(conn)
    .await
}

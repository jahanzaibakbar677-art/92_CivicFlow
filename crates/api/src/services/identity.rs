use crate::{
    auth,
    dto::*,
    error::{ApiError, ApiResult},
    extract::Actor,
    models::User,
    repositories::{identity as repo, support},
    state::AppState,
};
use civicflow_core::{AccountStatus, Permission, Role};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

/// A valid hash compared against when the email is unknown, so timing does not
/// reveal which accounts exist.
async fn dummy_hash() -> ApiResult<&'static str> {
    static HASH: tokio::sync::OnceCell<String> = tokio::sync::OnceCell::const_new();
    HASH.get_or_try_init(|| auth::hash_password("not-a-real-password".into())).await.map(String::as_str)
}

async fn user(conn: &mut PgConnection, id: Uuid) -> ApiResult<User> {
    repo::get(conn, id).await?.ok_or(ApiError::NotFound("user"))
}

fn session(state: &AppState, user: User, token_version: i32) -> ApiResult<AuthResponse> {
    Ok(AuthResponse {
        access_token: auth::issue_token(
            &state.config.jwt_secret,
            user.id,
            token_version,
            state.config.jwt_ttl_minutes,
        )?,
        token_type: "Bearer",
        expires_in: state.config.jwt_ttl_minutes * 60,
        user,
    })
}

fn email_taken(error: sqlx::Error) -> ApiError {
    match &error {
        sqlx::Error::Database(db) if db.constraint() == Some("users_email_unique") => {
            ApiError::conflict("email_taken", "an account with this email already exists")
        }
        _ => error.into(),
    }
}

/// Public self-registration always creates a citizen.
pub async fn register(state: &AppState, body: RegisterRequest) -> ApiResult<AuthResponse> {
    let hash = auth::hash_password(body.password).await?;
    let mut tx = state.db.begin().await?;
    let municipality: Uuid = sqlx::query_scalar("SELECT id FROM municipalities WHERE code = $1 AND active")
        .bind(&body.municipality_code)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| ApiError::BadRequest("unknown municipality_code".into()))?;
    let id = repo::insert(
        &mut tx,
        repo::NewUser {
            municipality_id: Some(municipality),
            department_id: None,
            email: body.email.trim(),
            password_hash: &hash,
            full_name: body.full_name.trim(),
            phone: body.phone.as_deref(),
            role: Role::Citizen,
        },
    )
    .await
    .map_err(email_taken)?;
    support::audit(&mut tx, Some(municipality), Some(id), "user.registered", "user", id, json!({})).await?;
    let user = user(&mut tx, id).await?;
    tx.commit().await?;
    session(state, user, 0)
}

pub async fn login(state: &AppState, body: LoginRequest) -> ApiResult<AuthResponse> {
    let key = body.email.trim().to_lowercase();
    state.login_limiter.check(&key)?;
    let mut conn = state.db.acquire().await?;
    let found = repo::credentials_by_email(&mut conn, &key).await?;
    let hash = match &found {
        Some(c) => c.password_hash.clone(),
        None => dummy_hash().await?.to_string(),
    };
    let matches = auth::verify_password(body.password, hash).await?;
    match found {
        Some(c) if matches && c.active => {
            state.login_limiter.success(&key);
            let user = user(&mut conn, c.id).await?;
            session(state, user, c.token_version)
        }
        _ => {
            state.login_limiter.failure(&key);
            Err(ApiError::Unauthorized("incorrect email or password"))
        }
    }
}

pub async fn update_profile(state: &AppState, actor: &Actor, body: UpdateProfileRequest) -> ApiResult<User> {
    let mut tx = state.db.begin().await?;
    sqlx::query(
        "UPDATE users SET full_name = COALESCE($2, full_name), phone = COALESCE($3, phone),
            address = COALESCE($4, address), updated_at = now() WHERE id = $1",
    )
    .bind(actor.id)
    .bind(body.full_name.as_deref().map(str::trim))
    .bind(&body.phone)
    .bind(&body.address)
    .execute(&mut *tx)
    .await?;
    let user = user(&mut tx, actor.id).await?;
    tx.commit().await?;
    Ok(user)
}

/// Revokes every existing token and returns a fresh one.
pub async fn change_password(state: &AppState, actor: &Actor, body: ChangePasswordRequest) -> ApiResult<AuthResponse> {
    let mut tx = state.db.begin().await?;
    let current: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1 FOR UPDATE")
        .bind(actor.id)
        .fetch_one(&mut *tx)
        .await?;
    if !auth::verify_password(body.current_password, current).await? {
        return Err(ApiError::BadRequest("current_password is incorrect".into()));
    }
    let hash = auth::hash_password(body.new_password).await?;
    let version: i32 = sqlx::query_scalar(
        "UPDATE users SET password_hash = $2, token_version = token_version + 1, updated_at = now()
         WHERE id = $1 RETURNING token_version",
    )
    .bind(actor.id)
    .bind(hash)
    .fetch_one(&mut *tx)
    .await?;
    support::audit(
        &mut tx,
        actor.municipality_id,
        Some(actor.id),
        "user.password_changed",
        "user",
        actor.id,
        json!({}),
    )
    .await?;
    let user = user(&mut tx, actor.id).await?;
    tx.commit().await?;
    session(state, user, version)
}

fn check_department_rule(role: Role, department: Option<Uuid>) -> ApiResult<()> {
    match (role, department) {
        (Role::DepartmentManager | Role::FieldWorker, None) => {
            Err(ApiError::BadRequest(format!("department_id is required for {role}")))
        }
        (Role::DepartmentManager | Role::FieldWorker | Role::Dispatcher, _) | (_, None) => Ok(()),
        _ => Err(ApiError::BadRequest(format!("department_id is not allowed for {role}"))),
    }
}

pub async fn create_user(state: &AppState, actor: &Actor, body: CreateUserRequest) -> ApiResult<User> {
    actor.require(Permission::ManageUsers)?;
    if !actor.role.may_manage(body.role) {
        return Err(ApiError::Forbidden);
    }
    check_department_rule(body.role, body.department_id)?;
    let municipality = if body.role == Role::PlatformAdmin { None } else { Some(actor.tenant()?) };
    let hash = auth::hash_password(body.password).await?;
    let mut tx = state.db.begin().await?;
    let id = repo::insert(
        &mut tx,
        repo::NewUser {
            municipality_id: municipality,
            department_id: body.department_id,
            email: body.email.trim(),
            password_hash: &hash,
            full_name: body.full_name.trim(),
            phone: None,
            role: body.role,
        },
    )
    .await
    .map_err(email_taken)?;
    support::audit(&mut tx, municipality, Some(actor.id), "user.created", "user", id, json!({ "role": body.role }))
        .await?;
    let user = user(&mut tx, id).await?;
    tx.commit().await?;
    Ok(user)
}

pub async fn get_user(state: &AppState, actor: &Actor, id: Uuid) -> ApiResult<User> {
    actor.require(Permission::ManageUsers)?;
    let mut conn = state.db.acquire().await?;
    let found = user(&mut conn, id).await?;
    if found.municipality_id != Some(actor.tenant()?) {
        return Err(ApiError::NotFound("user"));
    }
    Ok(found)
}

pub async fn update_user(state: &AppState, actor: &Actor, id: Uuid, body: UpdateUserRequest) -> ApiResult<User> {
    actor.require(Permission::ManageUsers)?;
    let municipality = actor.tenant()?;
    let mut tx = state.db.begin().await?;
    sqlx::query("SELECT 1 FROM users WHERE id = $1 FOR UPDATE").bind(id).execute(&mut *tx).await?;
    let current = user(&mut tx, id).await?;
    if current.municipality_id != Some(municipality) {
        return Err(ApiError::NotFound("user"));
    }
    let role = body.role.unwrap_or(current.role);
    if !actor.role.may_manage(current.role) || !actor.role.may_manage(role) || role == Role::PlatformAdmin {
        return Err(ApiError::Forbidden);
    }
    if id == actor.id {
        return Err(ApiError::BadRequest("you cannot change your own role or status".into()));
    }
    let membership_changes = body.role.is_some() || body.department_id.is_some();
    let department = if membership_changes { body.department_id } else { current.department_id };
    check_department_rule(role, department)?;
    let moved = role != current.role || department != current.department_id;
    let leaving = body.status.is_some_and(|s| s != AccountStatus::Active);
    if moved || leaving {
        let booked: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM assignment_slots WHERE user_id = $1 AND upper(period) > now())",
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
        if booked && moved {
            return Err(ApiError::conflict("has_assignments", "cancel the user's upcoming assignments first"));
        }
        if moved {
            sqlx::query("DELETE FROM crew_members WHERE user_id = $1").bind(id).execute(&mut *tx).await?;
        }
    }
    let status = body.status.unwrap_or(current.status);
    sqlx::query(
        "UPDATE users SET role = $2, department_id = $3, status = $4, full_name = COALESCE($5, full_name),
            token_version = token_version + CASE WHEN status <> $4 THEN 1 ELSE 0 END, updated_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(role)
    .bind(department)
    .bind(status)
    .bind(body.full_name.as_deref().map(str::trim))
    .execute(&mut *tx)
    .await?;
    support::audit(
        &mut tx,
        Some(municipality),
        Some(actor.id),
        "user.updated",
        "user",
        id,
        json!({
            "before": { "role": current.role, "department_id": current.department_id, "status": current.status },
            "after": { "role": role, "department_id": department, "status": status }
        }),
    )
    .await?;
    let user = user(&mut tx, id).await?;
    tx.commit().await?;
    Ok(user)
}

use super::{created, ok, Created, Reply};
use crate::{
    dto::*,
    error::ApiError,
    extract::{Actor, ValidJson},
    models::*,
    repositories::{admin as admin_repo, identity as repo},
    services::identity as service,
    state::AppState,
};
use axum::extract::State;
use civicflow_core::Role;

/// Municipalities open for citizen registration.
#[utoipa::path(get, path = "/public/municipalities", tag = "auth", security(()),
    responses((status = 200, body = Vec<PublicMunicipality>)))]
pub async fn public_municipalities(State(s): State<AppState>) -> Reply<Vec<PublicMunicipality>> {
    ok(admin_repo::public_municipalities(&s.db).await?)
}

/// Register a citizen account.
#[utoipa::path(post, path = "/auth/register", tag = "auth", security(()), request_body = RegisterRequest,
    responses((status = 201, body = AuthResponse)))]
pub async fn register(State(s): State<AppState>, ValidJson(body): ValidJson<RegisterRequest>) -> Created<AuthResponse> {
    created(service::register(&s, body).await?)
}

/// Exchange email and password for an access token.
#[utoipa::path(post, path = "/auth/login", tag = "auth", security(()), request_body = LoginRequest,
    responses((status = 200, body = AuthResponse)))]
pub async fn login(State(s): State<AppState>, ValidJson(body): ValidJson<LoginRequest>) -> Reply<AuthResponse> {
    ok(service::login(&s, body).await?)
}

/// Current user and permissions.
#[utoipa::path(get, path = "/auth/me", tag = "auth", responses((status = 200, body = MeResponse)))]
pub async fn me(State(s): State<AppState>, actor: Actor) -> Reply<MeResponse> {
    let mut conn = s.db.acquire().await.map_err(ApiError::from)?;
    let user = repo::get(&mut conn, actor.id).await.map_err(ApiError::from)?.ok_or(ApiError::NotFound("user"))?;
    ok(MeResponse { permissions: user.role.permissions().to_vec(), user })
}

/// Update your own profile.
#[utoipa::path(patch, path = "/auth/me", tag = "auth", request_body = UpdateProfileRequest, responses((status = 200, body = User)))]
pub async fn update_me(
    State(s): State<AppState>,
    actor: Actor,
    ValidJson(body): ValidJson<UpdateProfileRequest>,
) -> Reply<User> {
    ok(service::update_profile(&s, &actor, body).await?)
}

/// Change your password and revoke earlier tokens.
#[utoipa::path(post, path = "/auth/change-password", tag = "auth", request_body = ChangePasswordRequest,
    responses((status = 200, body = AuthResponse)))]
pub async fn change_password(
    State(s): State<AppState>,
    actor: Actor,
    ValidJson(body): ValidJson<ChangePasswordRequest>,
) -> Reply<AuthResponse> {
    ok(service::change_password(&s, &actor, body).await?)
}

/// The role and permission matrix.
#[utoipa::path(get, path = "/roles", tag = "auth", responses((status = 200, body = Vec<RolePermissions>)))]
pub async fn roles(_actor: Actor) -> Reply<Vec<RolePermissions>> {
    ok(Role::ALL.iter().map(|r| RolePermissions { role: *r, permissions: r.permissions().to_vec() }).collect())
}

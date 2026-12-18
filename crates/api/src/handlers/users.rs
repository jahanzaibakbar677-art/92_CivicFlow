use super::{created, ok, Created, Reply};
use crate::{
    dto::*,
    extract::{Actor, ApiPath, ValidJson, ValidQuery},
    models::*,
    pagination::{fetch_page, Paged},
    repositories::identity::USER_COLUMNS,
    services::identity as service,
    state::AppState,
};
use axum::extract::State;
use civicflow_core::Permission;
use uuid::Uuid;

/// List users of the municipality.
#[utoipa::path(get, path = "/users", tag = "users", params(UserQuery), responses((status = 200, body = Paged<User>)))]
pub async fn list(State(s): State<AppState>, actor: Actor, ValidQuery(q): ValidQuery<UserQuery>) -> Reply<Paged<User>> {
    actor.require(Permission::ManageUsers)?;
    let municipality = actor.tenant()?;
    let (role, status, department, search) = (q.role, q.status, q.department_id, q.q.clone().map(|v| format!("%{v}%")));
    let page = fetch_page(
        &s.db,
        USER_COLUMNS,
        move |b| {
            b.push("FROM users WHERE municipality_id = ").push_bind(municipality);
            if let Some(v) = role {
                b.push(" AND role = ").push_bind(v);
            }
            if let Some(v) = status {
                b.push(" AND status = ").push_bind(v);
            }
            if let Some(v) = department {
                b.push(" AND department_id = ").push_bind(v);
            }
            if let Some(v) = &search {
                b.push(" AND (full_name ILIKE ")
                    .push_bind(v.clone())
                    .push(" OR email ILIKE ")
                    .push_bind(v.clone())
                    .push(")");
            }
        },
        &[("created_at", "created_at"), ("full_name", "full_name"), ("email", "email"), ("role", "role")],
        q.spec(),
    )
    .await?;
    ok(page)
}

/// Create a staff or citizen account.
#[utoipa::path(post, path = "/users", tag = "users", request_body = CreateUserRequest, responses((status = 201, body = User)))]
pub async fn create(
    State(s): State<AppState>,
    actor: Actor,
    ValidJson(body): ValidJson<CreateUserRequest>,
) -> Created<User> {
    created(service::create_user(&s, &actor, body).await?)
}

#[utoipa::path(get, path = "/users/{id}", tag = "users", params(("id" = Uuid, Path)), responses((status = 200, body = User)))]
pub async fn get(State(s): State<AppState>, actor: Actor, ApiPath(id): ApiPath<Uuid>) -> Reply<User> {
    ok(service::get_user(&s, &actor, id).await?)
}

/// Change role, department, status or name.
#[utoipa::path(patch, path = "/users/{id}", tag = "users", params(("id" = Uuid, Path)), request_body = UpdateUserRequest,
    responses((status = 200, body = User)))]
pub async fn update(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<UpdateUserRequest>,
) -> Reply<User> {
    ok(service::update_user(&s, &actor, id, body).await?)
}

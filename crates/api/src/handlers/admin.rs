use super::{created, ok, Created, Reply};
use crate::{
    dto::*,
    error::ApiError,
    extract::{Actor, ApiPath, ValidJson},
    models::*,
    repositories::admin as repo,
    services::admin as service,
    state::AppState,
};
use axum::{extract::State, http::StatusCode};
use civicflow_core::enums::Role;
use civicflow_core::Permission;
use uuid::Uuid;

/// All municipalities (platform administrators).
#[utoipa::path(get, path = "/municipalities", tag = "administration", responses((status = 200, body = Vec<Municipality>)))]
pub async fn list_municipalities(State(s): State<AppState>, actor: Actor) -> Reply<Vec<Municipality>> {
    actor.require(Permission::ManageMunicipalities)?;
    ok(repo::municipalities(&s.db).await.map_err(ApiError::from)?)
}

#[utoipa::path(post, path = "/municipalities", tag = "administration", request_body = CreateMunicipalityRequest,
    responses((status = 201, body = Municipality)))]
pub async fn create_municipality(
    State(s): State<AppState>,
    actor: Actor,
    ValidJson(body): ValidJson<CreateMunicipalityRequest>,
) -> Created<Municipality> {
    created(service::create_municipality(&s, &actor, body).await?)
}

/// The current municipality's profile and settings.
#[utoipa::path(get, path = "/municipality", tag = "administration", responses((status = 200, body = Municipality)))]
pub async fn get_municipality(State(s): State<AppState>, actor: Actor) -> Reply<Municipality> {
    ok(repo::municipality(&s.db, actor.tenant()?).await.map_err(ApiError::from)?)
}

#[utoipa::path(patch, path = "/municipality", tag = "administration", request_body = UpdateMunicipalityRequest,
    responses((status = 200, body = Municipality)))]
pub async fn update_municipality(
    State(s): State<AppState>,
    actor: Actor,
    ValidJson(body): ValidJson<UpdateMunicipalityRequest>,
) -> Reply<Municipality> {
    ok(service::update_municipality(&s, &actor, body).await?)
}

#[utoipa::path(get, path = "/departments", tag = "administration", responses((status = 200, body = Vec<Department>)))]
pub async fn list_departments(State(s): State<AppState>, actor: Actor) -> Reply<Vec<Department>> {
    ok(repo::departments(&s.db, actor.tenant()?).await.map_err(ApiError::from)?)
}

#[utoipa::path(post, path = "/departments", tag = "administration", request_body = CreateDepartmentRequest,
    responses((status = 201, body = Department)))]
pub async fn create_department(
    State(s): State<AppState>,
    actor: Actor,
    ValidJson(body): ValidJson<CreateDepartmentRequest>,
) -> Created<Department> {
    created(service::create_department(&s, &actor, body).await?)
}

#[utoipa::path(patch, path = "/departments/{id}", tag = "administration", params(("id" = Uuid, Path)),
    request_body = UpdateDepartmentRequest, responses((status = 200, body = Department)))]
pub async fn update_department(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<UpdateDepartmentRequest>,
) -> Reply<Department> {
    ok(service::update_department(&s, &actor, id, body).await?)
}

#[utoipa::path(get, path = "/categories", tag = "administration", responses((status = 200, body = Vec<Category>)))]
pub async fn list_categories(State(s): State<AppState>, actor: Actor) -> Reply<Vec<Category>> {
    let mut categories = repo::categories(&s.db, actor.tenant()?).await.map_err(ApiError::from)?;
    // Retired categories stay visible to staff, who still handle old requests filed under them.
    if actor.role == Role::Citizen {
        categories.retain(|c| c.active);
    }
    ok(categories)
}

#[utoipa::path(post, path = "/categories", tag = "administration", request_body = CreateCategoryRequest,
    responses((status = 201, body = Category)))]
pub async fn create_category(
    State(s): State<AppState>,
    actor: Actor,
    ValidJson(body): ValidJson<CreateCategoryRequest>,
) -> Created<Category> {
    created(service::create_category(&s, &actor, body).await?)
}

#[utoipa::path(patch, path = "/categories/{id}", tag = "administration", params(("id" = Uuid, Path)),
    request_body = UpdateCategoryRequest, responses((status = 200, body = Category)))]
pub async fn update_category(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
    ValidJson(body): ValidJson<UpdateCategoryRequest>,
) -> Reply<Category> {
    ok(service::update_category(&s, &actor, id, body).await?)
}

#[utoipa::path(get, path = "/coverage-areas", tag = "administration", responses((status = 200, body = Vec<CoverageArea>)))]
pub async fn list_coverage(State(s): State<AppState>, actor: Actor) -> Reply<Vec<CoverageArea>> {
    ok(repo::coverage_areas(&s.db, actor.tenant()?).await.map_err(ApiError::from)?)
}

#[utoipa::path(post, path = "/coverage-areas", tag = "administration", request_body = CreateCoverageAreaRequest,
    responses((status = 201, body = CoverageArea)))]
pub async fn create_coverage(
    State(s): State<AppState>,
    actor: Actor,
    ValidJson(body): ValidJson<CreateCoverageAreaRequest>,
) -> Created<CoverageArea> {
    created(service::create_coverage_area(&s, &actor, body).await?)
}

#[utoipa::path(delete, path = "/coverage-areas/{id}", tag = "administration", params(("id" = Uuid, Path)), responses((status = 204)))]
pub async fn delete_coverage(
    State(s): State<AppState>,
    actor: Actor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<StatusCode, ApiError> {
    service::delete_coverage_area(&s, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

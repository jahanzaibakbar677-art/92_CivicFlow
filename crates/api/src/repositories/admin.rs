use crate::models::*;
use sqlx::PgPool;
use uuid::Uuid;

pub const MUNICIPALITY_COLUMNS: &str = "id, code, name, region, timezone, contact_email, active,
    duplicate_radius_m, duplicate_window_days, auto_escalation";
pub const DEPARTMENT_COLUMNS: &str = "id, municipality_id, code, name, description, active";
pub const CATEGORY_COLUMNS: &str = "id, municipality_id, department_id, code, name, default_priority,
    sla_response_hours, sla_resolution_hours, active";
pub const COVERAGE_COLUMNS: &str = "id, department_id, name, min_lat, max_lat, min_lng, max_lng";

pub async fn municipalities(db: &PgPool) -> sqlx::Result<Vec<Municipality>> {
    sqlx::query_as(&format!("SELECT {MUNICIPALITY_COLUMNS} FROM municipalities ORDER BY name")).fetch_all(db).await
}

pub async fn public_municipalities(db: &PgPool) -> sqlx::Result<Vec<PublicMunicipality>> {
    sqlx::query_as!(PublicMunicipality, "SELECT code, name, region FROM municipalities WHERE active ORDER BY name")
        .fetch_all(db)
        .await
}

pub async fn municipality(db: &PgPool, id: Uuid) -> sqlx::Result<Municipality> {
    sqlx::query_as(&format!("SELECT {MUNICIPALITY_COLUMNS} FROM municipalities WHERE id = $1"))
        .bind(id)
        .fetch_one(db)
        .await
}

pub async fn departments(db: &PgPool, municipality: Uuid) -> sqlx::Result<Vec<Department>> {
    sqlx::query_as!(
        Department,
        "SELECT id, municipality_id, code, name, description, active FROM departments
         WHERE municipality_id = $1 ORDER BY name",
        municipality
    )
    .fetch_all(db)
    .await
}

pub async fn categories(db: &PgPool, municipality: Uuid) -> sqlx::Result<Vec<Category>> {
    sqlx::query_as(&format!(
        "SELECT {CATEGORY_COLUMNS} FROM service_categories WHERE municipality_id = $1 ORDER BY name"
    ))
    .bind(municipality)
    .fetch_all(db)
    .await
}

pub async fn coverage_areas(db: &PgPool, municipality: Uuid) -> sqlx::Result<Vec<CoverageArea>> {
    sqlx::query_as(&format!("SELECT {COVERAGE_COLUMNS} FROM coverage_areas WHERE municipality_id = $1 ORDER BY name"))
        .bind(municipality)
        .fetch_all(db)
        .await
}

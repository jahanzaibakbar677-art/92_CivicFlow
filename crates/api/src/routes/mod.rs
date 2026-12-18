//! Router assembly. The OpenAPI document is derived from the registered handlers.
use crate::{error::ErrorBody, handlers::*, middleware, state::AppState};
use axum::{response::IntoResponse, Router};
use utoipa::{
    openapi::{
        security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
        ContentBuilder, Ref, ResponseBuilder,
    },
    Modify, OpenApi,
};
use utoipa_axum::{router::OpenApiRouter, routes};
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    info(title = "CivicFlow API", description = "Municipal service request and public works management."),
    components(schemas(ErrorBody)),
    security(("bearer" = [])),
    modifiers(&Conventions)
)]
struct ApiDoc;

struct Conventions;

impl Modify for Conventions {
    fn modify(&self, doc: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = doc.components.as_mut() {
            components.add_security_scheme(
                "bearer",
                SecurityScheme::Http(HttpBuilder::new().scheme(HttpAuthScheme::Bearer).bearer_format("JWT").build()),
            );
        }
    }
}

/// Every operation shares one error shape.
fn document_errors(doc: &mut utoipa::openapi::OpenApi) {
    let error = ResponseBuilder::new()
        .description("Error")
        .content("application/json", ContentBuilder::new().schema(Some(Ref::from_schema_name("ErrorBody"))).build())
        .build();
    for item in doc.paths.paths.values_mut() {
        for operation in
            [&mut item.get, &mut item.post, &mut item.put, &mut item.patch, &mut item.delete].into_iter().flatten()
        {
            operation.responses.responses.insert("default".into(), error.clone().into());
        }
    }
}

fn api() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(auth::public_municipalities))
        .routes(routes!(auth::register))
        .routes(routes!(auth::login))
        .routes(routes!(auth::me, auth::update_me))
        .routes(routes!(auth::change_password))
        .routes(routes!(auth::roles))
        .routes(routes!(users::list, users::create))
        .routes(routes!(users::get, users::update))
        .routes(routes!(admin::list_municipalities, admin::create_municipality))
        .routes(routes!(admin::get_municipality, admin::update_municipality))
        .routes(routes!(admin::list_departments, admin::create_department))
        .routes(routes!(admin::update_department))
        .routes(routes!(admin::list_categories, admin::create_category))
        .routes(routes!(admin::update_category))
        .routes(routes!(admin::list_coverage, admin::create_coverage))
        .routes(routes!(admin::delete_coverage))
        .routes(routes!(requests::list, requests::create))
        .routes(routes!(requests::get, requests::update))
        .routes(routes!(requests::cancel))
        .routes(routes!(requests::triage))
        .routes(routes!(requests::change_status))
        .routes(routes!(requests::history))
        .routes(routes!(requests::comments, requests::add_comment))
        .routes(routes!(requests::attachments, requests::add_attachment))
        .routes(routes!(requests::duplicates))
        .routes(routes!(requests::links, requests::add_link))
        .routes(routes!(requests::resolution))
        .routes(routes!(requests::escalate))
        .routes(routes!(work_orders::list, work_orders::create))
        .routes(routes!(work_orders::get, work_orders::update))
        .routes(routes!(work_orders::change_status))
        .routes(routes!(work_orders::link_requests))
        .routes(routes!(work_orders::add_task))
        .routes(routes!(work_orders::update_task))
        .routes(routes!(work_orders::progress, work_orders::add_progress))
        .routes(routes!(work_orders::submit_completion))
        .routes(routes!(work_orders::approve))
        .routes(routes!(work_orders::rework))
        .routes(routes!(work_orders::history))
        .routes(routes!(workforce::list_staff))
        .routes(routes!(workforce::get_staff))
        .routes(routes!(workforce::put_profile))
        .routes(routes!(workforce::put_shifts))
        .routes(routes!(workforce::add_time_off))
        .routes(routes!(workforce::workload))
        .routes(routes!(workforce::list_crews, workforce::create_crew))
        .routes(routes!(workforce::set_members))
        .routes(routes!(workforce::list_assignments))
        .routes(routes!(workforce::assign))
        .routes(routes!(workforce::cancel_assignment))
        .routes(routes!(resources::list_equipment, resources::create_equipment))
        .routes(routes!(resources::update_equipment))
        .routes(routes!(resources::maintenance, resources::add_maintenance))
        .routes(routes!(resources::bookings))
        .routes(routes!(resources::book))
        .routes(routes!(resources::list_materials, resources::create_material))
        .routes(routes!(resources::update_material))
        .routes(routes!(resources::resource_lines, resources::set_requirements))
        .routes(routes!(resources::record_usage))
        .routes(routes!(quality::list))
        .routes(routes!(quality::get))
        .routes(routes!(quality::schedule))
        .routes(routes!(quality::record_result))
        .routes(routes!(quality::cancel))
        .routes(routes!(quality::defects))
        .routes(routes!(finance::budgets, finance::put_budget))
        .routes(routes!(finance::expenditures, finance::add_expenditure))
        .routes(routes!(finance::costs))
        .routes(routes!(insight::requests))
        .routes(routes!(insight::performance))
        .routes(routes!(insight::departments))
        .routes(routes!(insight::work_orders))
        .routes(routes!(insight::satisfaction))
        .routes(routes!(insight::geography))
        .routes(routes!(insight::audit_logs))
        .routes(routes!(insight::notifications))
        .routes(routes!(insight::mark_read))
        .routes(routes!(insight::mark_all_read))
        .routes(routes!(insight::updates, insight::publish_update))
}

fn assemble() -> (Router<AppState>, utoipa::openapi::OpenApi) {
    let (router, mut doc) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(health::live))
        .routes(routes!(health::ready))
        .nest("/api/v1", api())
        .split_for_parts();
    document_errors(&mut doc);
    (router, doc)
}

pub fn openapi() -> utoipa::openapi::OpenApi {
    assemble().1
}

pub fn build(state: AppState) -> Router {
    let (mut router, doc) = assemble();
    if state.config.enable_docs {
        router = router.merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", doc));
    }
    let router = router
        .fallback(|| async { crate::error::ApiError::NotFound("route").into_response() })
        .with_state(state.clone());
    middleware::apply(router, &state.config)
}

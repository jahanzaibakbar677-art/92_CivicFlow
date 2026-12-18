//! Demo data for two municipalities (to show tenant isolation) and the
//! platform administrator bootstrap. Safe to run more than once.
use crate::{
    auth,
    config::Config,
    dto::*,
    extract::Actor,
    repositories::identity as users,
    services::{admin, finance, requests, resources, work_orders, workforce},
    state::AppState,
};
use anyhow::{bail, Context};
use chrono::{Datelike, Duration, Utc};
use civicflow_core::*;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn platform_admin(db: &PgPool, email: &str, password: String) -> anyhow::Result<()> {
    if password.len() < 12 {
        bail!("ADMIN_PASSWORD must be at least 12 characters");
    }
    let hash = auth::hash_password(password).await?;
    let mut conn = db.acquire().await?;
    users::insert(
        &mut conn,
        users::NewUser {
            municipality_id: None,
            department_id: None,
            email,
            password_hash: &hash,
            full_name: "Platform Administrator",
            phone: None,
            role: Role::PlatformAdmin,
        },
    )
    .await
    .context("could not create the administrator (does the email already exist?)")?;
    tracing::info!(email, "platform administrator created");
    Ok(())
}

async fn user(
    db: &PgPool,
    municipality: Option<Uuid>,
    department: Option<Uuid>,
    email: &str,
    name: &str,
    role: Role,
    hash: &str,
) -> anyhow::Result<Actor> {
    let mut conn = db.acquire().await?;
    let id = users::insert(
        &mut conn,
        users::NewUser {
            municipality_id: municipality,
            department_id: department,
            email,
            password_hash: hash,
            full_name: name,
            phone: None,
            role,
        },
    )
    .await?;
    Ok(Actor { id, role, department_id: department, municipality_id: municipality })
}

pub async fn demo(db: &PgPool, password: String) -> anyhow::Result<()> {
    if password.len() < 10 {
        bail!("SEED_PASSWORD must be at least 10 characters");
    }
    let seeded: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM municipalities WHERE code = 'RIVERTON')").fetch_one(db).await?;
    if seeded {
        tracing::info!("demo data already present");
        return Ok(());
    }
    let hash = auth::hash_password(password).await?;
    // Services only read the pool and configuration; no tokens are issued here.
    let state = AppState::new(
        db.clone(),
        Config {
            database_url: String::new(),
            jwt_secret: String::new(),
            jwt_ttl_minutes: 0,
            bind_addr: ([127, 0, 0, 1], 0).into(),
            cors_allowed_origins: Vec::new(),
            database_max_connections: 1,
            run_migrations: false,
            escalation_interval_seconds: 0,
            log_json: false,
            production: false,
            enable_docs: false,
        },
    );
    let platform =
        user(db, None, None, "platform@civicflow.example", "Priya Platform", Role::PlatformAdmin, &hash).await?;
    seed_municipality(&state, &platform, &hash, "RIVERTON", "Riverton City", "riverton", (31.5204, 74.3587)).await?;
    seed_municipality(&state, &platform, &hash, "LAKESIDE", "Lakeside Town", "lakeside", (33.6844, 73.0479)).await?;
    tracing::info!("demo data created");
    Ok(())
}

async fn seed_municipality(
    state: &AppState,
    platform: &Actor,
    hash: &str,
    code: &str,
    name: &str,
    domain: &str,
    centre: (f64, f64),
) -> anyhow::Result<()> {
    let db = &state.db;
    let municipality = admin::create_municipality(
        state,
        platform,
        CreateMunicipalityRequest {
            code: code.into(),
            name: name.into(),
            region: Some("Punjab".into()),
            timezone: Some("Asia/Karachi".into()),
            contact_email: format!("info@{domain}.example"),
        },
    )
    .await?;
    let m = Some(municipality.id);
    let email = |who: &str| format!("{who}@{domain}.example");
    let boss = user(db, m, None, &email("admin"), "Amina Admin", Role::MunicipalAdmin, hash).await?;

    let mut departments = Vec::new();
    for (dept_code, dept_name) in
        [("ROADS", "Roads and Drainage"), ("UTIL", "Water and Lighting"), ("SAN", "Sanitation and Parks")]
    {
        departments.push(
            admin::create_department(
                state,
                &boss,
                CreateDepartmentRequest { code: dept_code.into(), name: dept_name.into(), description: None },
            )
            .await?,
        );
    }
    let (roads, util, san) = (departments[0].id, departments[1].id, departments[2].id);
    let mut categories = Vec::new();
    for (cat_code, cat_name, department, priority, response, resolution) in [
        ("ROAD", "Road damage", roads, Priority::Medium, 24, 168),
        ("LIGHT", "Street lighting", util, Priority::Medium, 24, 96),
        ("WASTE", "Waste collection", san, Priority::Medium, 12, 48),
        ("WATER", "Water leaks", util, Priority::High, 8, 48),
        ("DRAIN", "Drainage", roads, Priority::High, 12, 72),
        ("PARKS", "Public spaces", san, Priority::Low, 48, 240),
        ("OTHER", "Other civic issues", san, Priority::Low, 48, 240),
    ] {
        categories.push(
            admin::create_category(
                state,
                &boss,
                CreateCategoryRequest {
                    department_id: department,
                    code: cat_code.into(),
                    name: cat_name.into(),
                    default_priority: priority,
                    sla_response_hours: response,
                    sla_resolution_hours: resolution,
                },
            )
            .await?,
        );
    }
    admin::create_coverage_area(
        state,
        &boss,
        CreateCoverageAreaRequest {
            department_id: roads,
            name: "Central district".into(),
            min_lat: centre.0 - 0.05,
            max_lat: centre.0 + 0.05,
            min_lng: centre.1 - 0.05,
            max_lng: centre.1 + 0.05,
        },
    )
    .await?;

    let manager =
        user(db, m, Some(roads), &email("manager.roads"), "Rafiq Roads", Role::DepartmentManager, hash).await?;
    user(db, m, Some(util), &email("manager.utilities"), "Uzma Utilities", Role::DepartmentManager, hash).await?;
    let dispatcher = user(db, m, None, &email("dispatcher"), "Danish Dispatcher", Role::Dispatcher, hash).await?;
    let worker = user(db, m, Some(roads), &email("worker"), "Waqas Worker", Role::FieldWorker, hash).await?;
    let worker2 = user(db, m, Some(roads), &email("worker2"), "Wajiha Worker", Role::FieldWorker, hash).await?;
    user(db, m, None, &email("inspector"), "Iqra Inspector", Role::Inspector, hash).await?;
    user(db, m, None, &email("auditor"), "Adil Auditor", Role::Auditor, hash).await?;
    let citizen = user(db, m, None, &email("citizen"), "Sana Citizen", Role::Citizen, hash).await?;
    let neighbour = user(db, m, None, &email("citizen2"), "Bilal Citizen", Role::Citizen, hash).await?;

    for (person, rate) in [(&worker, 1_500), (&worker2, 1_400)] {
        workforce::upsert_profile(
            state,
            &manager,
            person.id,
            UpsertStaffProfileRequest {
                job_title: "Road crew technician".into(),
                hourly_rate_cents: rate,
                weekly_capacity_hours: 48,
                skills: vec!["asphalt".into(), "drainage".into()],
            },
        )
        .await?;
    }
    let crew = workforce::create_crew(
        state,
        &manager,
        CreateCrewRequest { department_id: roads, name: "Roads crew A".into() },
    )
    .await?;
    workforce::set_members(
        state,
        &manager,
        crew.id,
        SetCrewMembersRequest { member_ids: vec![worker.id, worker2.id], lead_user_id: Some(worker.id) },
    )
    .await?;
    resources::create_equipment(
        state,
        &manager,
        CreateEquipmentRequest {
            department_id: roads,
            asset_tag: "RD-ROLLER-01".into(),
            name: "Compact road roller".into(),
            kind: "roller".into(),
        },
    )
    .await?;
    let asphalt = resources::create_material(
        state,
        &boss,
        CreateMaterialRequest {
            sku: "ASPH-25".into(),
            name: "Cold mix asphalt".into(),
            unit: "bag".into(),
            unit_cost_cents: 1_200,
            stock_quantity: 200,
        },
    )
    .await?;
    for department in [roads, util, san] {
        finance::upsert_budget(
            state,
            &boss,
            UpsertBudgetRequest {
                department_id: department,
                fiscal_year: Utc::now().year(),
                allocated_cents: 50_000_000,
            },
        )
        .await?;
    }

    let mut first = None;
    for (index, (category, who, title, description)) in [
        (0, &citizen, "Deep pothole on Mall Road", "A deep pothole in the left lane is damaging vehicles."),
        (1, &citizen, "Street light out near school", "The light outside the primary school has been off for a week."),
        (3, &neighbour, "Water leaking from main pipe", "Clean water is running across the pavement since morning."),
        (2, &neighbour, "Garbage not collected", "Bins on our street have not been emptied this week."),
    ]
    .into_iter()
    .enumerate()
    {
        let offset = index as f64 * 0.004;
        let (detail, _) = requests::create(
            state,
            who,
            CreateServiceRequest {
                category_id: categories[category].id,
                title: title.into(),
                description: description.into(),
                address: format!("{} Mall Road", 10 + index),
                latitude: Some(centre.0 + offset),
                longitude: Some(centre.1 + offset),
                severity: None,
            },
            None,
        )
        .await?;
        first.get_or_insert(detail.request);
    }
    let first = first.context("no request was seeded")?;
    let approved = requests::change_status(
        state,
        &dispatcher,
        first.id,
        ChangeRequestStatus { version: first.version, status: RequestStatus::Approved, note: None, duplicate_of: None },
    )
    .await?;
    let start = Utc::now() + Duration::days(1);
    let order = work_orders::create(
        state,
        &manager,
        CreateWorkOrderRequest {
            department_id: roads,
            title: "Patch Mall Road pothole".into(),
            scope: "Cut, fill and compact the damaged section.".into(),
            priority: Priority::High,
            estimated_cost_cents: Some(25_000),
            planned_start: Some(start),
            planned_end: Some(start + Duration::hours(4)),
            requires_inspection: Some(true),
            request_ids: vec![approved.request.id],
        },
    )
    .await?;
    work_orders::add_task(
        state,
        &manager,
        order.work_order.id,
        CreateTaskRequest {
            title: "Fill and compact".into(),
            description: None,
            assigned_user_id: Some(worker.id),
            estimated_minutes: Some(180),
        },
    )
    .await?;
    resources::set_requirements(
        state,
        &manager,
        order.work_order.id,
        SetRequirementsRequest { items: vec![RequirementInput { material_id: asphalt.id, estimated_quantity: 8 }] },
    )
    .await?;
    workforce::assign(
        state,
        &manager,
        order.work_order.id,
        CreateAssignmentRequest {
            crew_id: Some(crew.id),
            user_id: None,
            starts_at: start,
            ends_at: start + Duration::hours(4),
        },
    )
    .await?;
    Ok(())
}

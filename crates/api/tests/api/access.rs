//! Role-based authorisation and municipality/department isolation.
use crate::harness::*;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn citizens_only_reach_their_own_requests(db: PgPool) {
    let app = App::new(db).await;
    let (sana, bilal) = (app.token("citizen@riverton").await, app.token("citizen2@riverton").await);
    let mine = app.request_by_title("Deep pothole").await;
    app.get(&sana, &format!("/requests/{mine}")).await.expect(200);
    for path in ["", "/history", "/comments", "/attachments"] {
        app.get(&bilal, &format!("/requests/{mine}{path}")).await.expect(404);
    }
    app.post(&bilal, &format!("/requests/{mine}/comments"), json!({ "body": "hi" })).await.expect(404);
    app.post(&bilal, &format!("/requests/{mine}/cancel"), json!({ "version": 1 })).await.expect(404);

    let list = app.get(&bilal, "/requests?per_page=100").await.expect(200);
    assert_eq!(list["pagination"]["total"], 2);
    let bilal_id = json!(app.user_id("citizen2@riverton.example").await);
    assert!(list["data"].as_array().expect("data").iter().all(|r| r["citizen_id"] == bilal_id));

    for path in
        ["/users", "/staff", "/audit-logs", "/work-orders", "/budgets", "/analytics/requests", "/crews", "/inspections"]
    {
        app.get(&sana, path).await.expect(403);
    }
    app.get(&sana, &format!("/requests/{mine}/duplicates")).await.expect(403);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn municipalities_are_isolated(db: PgPool) {
    let app = App::new(db).await;
    let outsider = app.token("admin@lakeside").await;
    let request = app.request_by_title("Deep pothole").await;
    let work_order = app.seeded_work_order().await;
    app.get(&outsider, &format!("/requests/{request}")).await.expect(404);
    app.get(&outsider, &format!("/work-orders/{work_order}")).await.expect(404);
    app.get(&outsider, &format!("/work-orders/{work_order}/costs")).await.expect(404);
    let worker = app.user_id("worker@riverton.example").await;
    app.get(&outsider, &format!("/users/{worker}")).await.expect(404);
    app.get(&outsider, &format!("/staff/{worker}")).await.expect(404);
    app.patch(&outsider, &format!("/users/{worker}"), json!({ "status": "suspended" })).await.expect(404);

    // A forged header does not move an ordinary user into another tenant.
    let riverton = app.id("SELECT id FROM municipalities WHERE code = $1", "RIVERTON").await.to_string();
    let seen = app
        .send("GET", &format!("/api/v1/requests/{request}"), Some(&outsider), &[("x-municipality-id", &riverton)], None)
        .await;
    seen.expect(404);

    // Another tenant's ids cannot be referenced when creating records.
    let road = app.category("ROAD").await;
    let foreign_citizen = app.token("citizen@lakeside").await;
    let body = json!({ "category_id": road, "title": "x", "description": "y", "address": "z" });
    app.post(&foreign_citizen, "/requests", body).await.expect(400);
    let roads = app.department("ROADS").await;
    app.put(&outsider, "/budgets", json!({ "department_id": roads, "fiscal_year": 2027, "allocated_cents": 1 }))
        .await
        .expect(400);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn platform_admin_selects_a_municipality(db: PgPool) {
    let app = App::new(db).await;
    let platform = app.token("platform@civicflow").await;
    app.get(&platform, "/requests").await.expect(400);
    assert_eq!(app.get(&platform, "/municipalities").await.expect(200).as_array().map(Vec::len), Some(2));
    let lakeside = app.id("SELECT id FROM municipalities WHERE code = $1", "LAKESIDE").await.to_string();
    let list = app
        .send("GET", "/api/v1/requests", Some(&platform), &[("x-municipality-id", &lakeside)], None)
        .await
        .expect(200);
    assert_eq!(list["pagination"]["total"], 4);
    let admin = app.token("admin@riverton").await;
    app.get(&admin, "/municipalities").await.expect(403);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn departments_limit_managers(db: PgPool) {
    let app = App::new(db).await;
    let utilities = app.token("manager.utilities@riverton").await;
    let pothole = app.request_by_title("Deep pothole").await;
    let work_order = app.seeded_work_order().await;
    app.get(&utilities, &format!("/requests/{pothole}")).await.expect(404);
    app.get(&utilities, &format!("/work-orders/{work_order}")).await.expect(404);
    app.post(&utilities, &format!("/requests/{pothole}/triage"), json!({ "version": 2, "priority": "low" }))
        .await
        .expect(404);
    let list = app.get(&utilities, "/requests").await.expect(200);
    assert_eq!(list["pagination"]["total"], 2, "utilities sees light and water only");
    let body = json!({ "department_id": app.department("ROADS").await, "title": "t", "scope": "s", "priority": "low", "request_ids": [] });
    app.post(&utilities, "/work-orders", body).await.expect(403);
    let lines = app.get(&utilities, "/budgets").await.expect(200);
    assert_eq!(lines.as_array().map(Vec::len), Some(1));

    // A manager cannot push a request into another department.
    let roads = app.token("manager.roads@riverton").await;
    let util_id = app.department("UTIL").await;
    app.post(&roads, &format!("/requests/{pothole}/triage"), json!({ "version": 2, "department_id": util_id }))
        .await
        .expect(403);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn field_workers_and_inspectors_see_assigned_work_only(db: PgPool) {
    let app = App::new(db).await;
    let worker = app.token("worker@riverton").await;
    let seeded = app.seeded_work_order().await;
    let other = app.new_work_order("Unassigned job", true, &[]).await;
    app.get(&worker, &format!("/work-orders/{seeded}")).await.expect(200);
    app.get(&worker, &format!("/work-orders/{other}")).await.expect(404);
    app.post(&worker, &format!("/work-orders/{other}/progress"), json!({ "note": "x" })).await.expect(404);
    assert_eq!(app.get(&worker, "/work-orders").await.expect(200)["pagination"]["total"], 1);
    assert_eq!(app.get(&worker, "/requests").await.expect(200)["pagination"]["total"], 1);
    app.get(&worker, "/budgets").await.expect(403);
    let manager_only = json!({ "version": 1, "status": "cancelled" });
    app.post(&worker, &format!("/work-orders/{seeded}/status"), manager_only).await.expect(403);

    let inspector = app.token("inspector@riverton").await;
    app.get(&inspector, &format!("/work-orders/{seeded}")).await.expect(404);
    assert_eq!(app.get(&inspector, "/requests").await.expect(200)["pagination"]["total"], 0);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn auditors_are_read_only_and_admins_cannot_escalate(db: PgPool) {
    let app = App::new(db).await;
    let auditor = app.token("auditor@riverton").await;
    for path in
        ["/requests", "/work-orders", "/audit-logs", "/budgets", "/analytics/performance", "/staff", "/expenditures"]
    {
        app.get(&auditor, path).await.expect(200);
    }
    let work_order = app.seeded_work_order().await;
    app.get(&auditor, &format!("/work-orders/{work_order}/history")).await.expect(200);
    let roads = app.department("ROADS").await;
    app.put(&auditor, "/budgets", json!({ "department_id": roads, "fiscal_year": 2027, "allocated_cents": 1 }))
        .await
        .expect(403);
    app.post(&auditor, "/notifications/read-all", json!({})).await.expect(403);
    app.patch(&auditor, "/auth/me", json!({ "full_name": "x" })).await.expect(403);

    let admin = app.token("admin@riverton").await;
    for role in ["platform_admin", "municipal_admin"] {
        let body = json!({ "email": format!("{role}@x.example"), "password": "a-long-password", "full_name": "x", "role": role });
        app.post(&admin, "/users", body).await.expect(403);
    }
    let missing_department =
        json!({ "email": "w@x.example", "password": "a-long-password", "full_name": "x", "role": "field_worker" });
    app.post(&admin, "/users", missing_department).await.expect(400);
    let own = app.user_id("admin@riverton.example").await;
    app.patch(&admin, &format!("/users/{own}"), json!({ "status": "deactivated" })).await.expect(403);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn audit_log_is_append_only(db: PgPool) {
    let app = App::new(db).await;
    assert!(sqlx::query("UPDATE audit_logs SET action = 'x'").execute(&app.db).await.is_err());
    assert!(sqlx::query("DELETE FROM audit_logs").execute(&app.db).await.is_err());
}

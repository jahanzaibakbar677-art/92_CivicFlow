//! Reference data, user administration and the remaining record operations.
use crate::harness::*;
use serde_json::{json, Value};
use sqlx::PgPool;

fn len(value: Value) -> usize {
    value.as_array().map(Vec::len).expect("array")
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn municipality_departments_categories_and_coverage(db: PgPool) {
    let app = App::new(db).await;
    let admin = app.token("admin@riverton").await;
    let platform = app.token("platform@civicflow").await;

    let public = app.send("GET", "/api/v1/public/municipalities", None, &[], None).await.expect(200);
    assert_eq!(len(public), 2);
    let town = json!({ "code": "HILLTOP", "name": "Hilltop", "contact_email": "info@hilltop.example" });
    app.post(&admin, "/municipalities", town.clone()).await.expect(403);
    app.post(&platform, "/municipalities", town.clone()).await.expect(201);
    app.post(&platform, "/municipalities", town).await.expect(409);

    assert_eq!(app.get(&admin, "/municipality").await.expect(200)["code"], "RIVERTON");
    let settings = app
        .patch(&admin, "/municipality", json!({ "duplicate_radius_m": 300, "auto_escalation": false }))
        .await
        .expect(200);
    assert_eq!(settings["duplicate_radius_m"], 300);
    assert_eq!(settings["auto_escalation"], false);
    app.patch(&admin, "/municipality", json!({ "duplicate_radius_m": -1 })).await.expect(422);

    let parks = app.post(&admin, "/departments", json!({ "code": "PARKS", "name": "Parks" })).await.expect(201);
    let parks_id = uuid(&parks["id"]);
    let renamed = app
        .patch(&admin, &format!("/departments/{parks_id}"), json!({ "name": "Parks and Gardens" }))
        .await
        .expect(200);
    assert_eq!(renamed["name"], "Parks and Gardens");
    assert_eq!(len(app.get(&admin, "/departments").await.expect(200)), 4);

    let category = json!({ "code": "TREES", "name": "Trees", "department_id": parks_id, "default_priority": "low",
        "sla_response_hours": 24, "sla_resolution_hours": 240 });
    let created = app.post(&admin, "/categories", category).await.expect(201);
    let path = format!("/categories/{}", uuid(&created["id"]));
    assert_eq!(app.patch(&admin, &path, json!({ "active": false })).await.expect(200)["active"], false);
    let citizen = app.token("citizen@riverton").await;
    let visible = app.get(&citizen, "/categories").await.expect(200);
    assert!(visible.as_array().expect("array").iter().all(|c| c["code"] != "TREES"), "{visible}");
    app.post(&citizen, "/departments", json!({ "code": "SPARE", "name": "Spare" })).await.expect(403);

    let area = json!({ "department_id": parks_id, "name": "North", "min_lat": 31.0, "max_lat": 32.0, "min_lng": 74.0, "max_lng": 75.0 });
    let area = app.post(&admin, "/coverage-areas", area).await.expect(201);
    assert_eq!(len(app.get(&admin, "/coverage-areas").await.expect(200)), 2);
    let path = format!("/api/v1/coverage-areas/{}", uuid(&area["id"]));
    app.send("DELETE", &path, Some(&admin), &[], None).await.expect(204);
    app.send("DELETE", &path, Some(&admin), &[], None).await.expect(404);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn users_roles_staff_and_crews(db: PgPool) {
    let app = App::new(db).await;
    let admin = app.token("admin@riverton").await;
    let manager = app.token("manager.roads@riverton").await;
    assert_eq!(len(app.get(&admin, "/roles").await.expect(200)), 8);
    let roads = app.department("ROADS").await;
    let body = json!({ "email": "hand@riverton.example", "password": "a-long-password", "full_name": "New Hand",
        "role": "field_worker", "department_id": roads });
    let user = app.post(&admin, "/users", body).await.expect(201);
    let id = uuid(&user["id"]);
    assert_eq!(app.get(&admin, &format!("/users/{id}")).await.expect(200)["role"], "field_worker");
    let found = app.get(&admin, "/users?role=field_worker&q=New").await.expect(200);
    assert_eq!(found["pagination"]["total"], 1);
    let profile = json!({ "job_title": "Labourer", "hourly_rate_cents": 1000, "weekly_capacity_hours": 40, "skills": ["paving"] });
    let staff = app.put(&manager, &format!("/staff/{id}/profile"), profile).await.expect(200);
    assert_eq!(staff["skills"], json!(["paving"]));
    app.post(&manager, "/crews", json!({ "department_id": roads, "name": "Night crew" })).await.expect(201);
    assert_eq!(len(app.get(&manager, "/crews").await.expect(200)), 2);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn work_order_records_resources_and_budgets(db: PgPool) {
    let app = App::new(db).await;
    let manager = app.token("manager.roads@riverton").await;
    let admin = app.token("admin@riverton").await;
    let roads = app.department("ROADS").await;
    let wo = app.new_work_order("Footpath", true, &[]).await;
    let base = format!("/work-orders/{wo}");

    let edited = app
        .patch(&manager, &base, json!({ "version": 1, "title": "Footpath repair", "estimated_cost_cents": 20000 }))
        .await
        .expect(200);
    assert_eq!(edited["title"], "Footpath repair");
    assert_eq!(app.patch(&manager, &base, json!({ "version": 1, "title": "x" })).await.code(), "stale_version");
    let request = app.approved_request("Loose slabs").await;
    let linked = app.post(&manager, &format!("{base}/requests"), json!({ "request_ids": [request] })).await.expect(200);
    assert_eq!(len(linked["requests"].clone()), 1);
    let task = app
        .post(&manager, &format!("{base}/tasks"), json!({ "title": "Relay slabs", "estimated_minutes": 60 }))
        .await
        .expect(201);
    app.post(&manager, &format!("{base}/progress"), json!({ "note": "Surveyed", "task_id": task["id"] }))
        .await
        .expect(201);
    assert_eq!(len(app.get(&manager, &format!("{base}/progress")).await.expect(200)), 1);

    let materials = app.get(&manager, "/materials").await.expect(200);
    let material = materials["data"][0]["id"].clone();
    app.put(
        &manager,
        &format!("{base}/materials"),
        json!({ "items": [{ "material_id": material, "estimated_quantity": 3 }] }),
    )
    .await
    .expect(200);
    let lines = app.get(&manager, &format!("{base}/materials")).await.expect(200);
    assert_eq!(lines[0]["estimated_quantity"], 3);

    let equipment = json!({ "department_id": roads, "asset_tag": "MIX-1", "name": "Mixer", "kind": "mixer" });
    let mixer = app.post(&manager, "/equipment", equipment.clone()).await.expect(201);
    app.post(&manager, "/equipment", equipment).await.expect(409);
    assert_eq!(app.get(&manager, "/equipment").await.expect(200)["pagination"]["total"], 2);
    assert_eq!(len(app.get(&manager, &format!("/equipment/{}/maintenance", uuid(&mixer["id"]))).await.expect(200)), 0);

    let budget = json!({ "department_id": roads, "fiscal_year": 2031, "allocated_cents": 1000 });
    app.put(&admin, "/budgets", budget).await.expect(200);
    let spend = json!({ "department_id": roads, "work_order_id": wo, "category": "contractor", "amount_cents": 700, "description": "Hire" });
    app.post(&manager, "/expenditures", spend).await.expect(201);
    let costs = app.get(&manager, &format!("{base}/costs")).await.expect(200);
    assert_eq!(costs["actual_other_cost_cents"], 700, "{costs}");
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn inspections_links_attachments_and_notifications(db: PgPool) {
    let app = App::new(db).await;
    let manager = app.token("manager.roads@riverton").await;
    let inspector = app.token("inspector@riverton").await;
    let dispatcher = app.token("dispatcher@riverton").await;
    let wo = app.new_work_order("Drain cover", true, &[]).await;
    let base = format!("/work-orders/{wo}");
    let body = json!({ "inspector_id": app.user_id("inspector@riverton.example").await, "scheduled_at": at(3, 9),
        "items": [{ "label": "Level", "required": true }] });
    let worker = app.user_id("worker2@riverton.example").await;
    app.post(
        &manager,
        &format!("{base}/assignments"),
        json!({ "user_id": worker, "starts_at": at(5, 8), "ends_at": at(5, 9) }),
    )
    .await
    .expect(201);
    app.post(&manager, &format!("{base}/status"), json!({ "version": 1, "status": "scheduled" })).await.expect(200);
    app.post(&manager, &format!("{base}/status"), json!({ "version": 2, "status": "in_progress" })).await.expect(200);
    app.post(&manager, &format!("{base}/submit-completion"), json!({ "version": 3, "completion_notes": "ok" }))
        .await
        .expect(200);
    let scheduled = app.post(&manager, &format!("{base}/inspections"), body.clone()).await.expect(201);
    app.post(&manager, &format!("{base}/inspections"), body).await.expect(409);
    let path = format!("/inspections/{}", uuid(&scheduled["id"]));
    assert_eq!(app.get(&inspector, &path).await.expect(200)["status"], "scheduled");
    assert_eq!(app.get(&inspector, "/inspections").await.expect(200)["pagination"]["total"], 1);
    let cancelled = app.post(&manager, &format!("{path}/cancel"), json!({})).await.expect(200);
    assert_eq!(cancelled["status"], "cancelled");

    let (a, b) = (app.request_by_title("Deep pothole").await, app.request_by_title("Garbage").await);
    app.post(&dispatcher, &format!("/requests/{a}/links"), json!({ "related_request_id": b, "link_type": "related" }))
        .await
        .expect(201);
    app.post(&dispatcher, &format!("/requests/{a}/links"), json!({ "related_request_id": a, "link_type": "related" }))
        .await
        .expect(400);
    assert_eq!(len(app.get(&dispatcher, &format!("/requests/{a}/attachments")).await.expect(200)), 0);

    let citizen = app.token("citizen@riverton").await;
    app.post(&dispatcher, &format!("/requests/{a}/comments"), json!({ "body": "We are on it" })).await.expect(201);
    let inbox = app.get(&citizen, "/notifications?unread=true").await.expect(200);
    let id = uuid(&inbox["data"][0]["id"]);
    app.post(&dispatcher, &format!("/notifications/{id}/read"), json!({})).await.expect(404);
    let read = app.post(&citizen, &format!("/notifications/{id}/read"), json!({})).await;
    assert!(read.status.is_success(), "{}", read.body);
}

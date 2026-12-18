//! Work orders from approval to citizen confirmation, with resources and money.
use crate::harness::*;
use chrono::{Datelike, Utc};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

async fn version(app: &App, token: &str, work_order: Uuid) -> i64 {
    app.get(token, &format!("/work-orders/{work_order}")).await.expect(200)["version"].as_i64().expect("version")
}

async fn inspect(app: &App, work_order: Uuid, result: &str) -> Value {
    let manager = app.token("manager.roads@riverton").await;
    let inspector = app.token("inspector@riverton").await;
    let body = json!({ "inspector_id": app.user_id("inspector@riverton.example").await, "scheduled_at": at(3, 9),
        "items": [{ "label": "Surface level", "required": true }, { "label": "Site cleared", "required": false }] });
    let scheduled = app.post(&manager, &format!("/work-orders/{work_order}/inspections"), body).await.expect(201);
    let items = &scheduled["items"];
    let results = json!({ "summary": "checked", "defects": [], "items": [
        { "item_id": items[0]["id"], "result": result }, { "item_id": items[1]["id"], "result": "pass" } ] });
    app.post(&inspector, &format!("/inspections/{}/results", uuid(&scheduled["id"])), results).await.expect(200)
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn full_lifecycle_with_rework_costs_and_feedback(db: PgPool) {
    let app = App::new(db).await;
    let manager = app.token("manager.roads@riverton").await;
    let worker = app.token("worker@riverton").await;
    let citizen = app.token("citizen@riverton").await;
    let admin = app.token("admin@riverton").await;
    let request = app.request_by_title("Deep pothole").await;
    let wo = app.seeded_work_order().await;
    let base = format!("/work-orders/{wo}");
    let task = uuid(&app.get(&manager, &base).await.expect(200)["tasks"][0]["id"]);
    let asphalt = app.id("SELECT id FROM materials WHERE sku = $1 ORDER BY id LIMIT 1", "ASPH-25").await;
    let asphalt: Uuid = sqlx::query_scalar("SELECT material_id FROM material_requirements WHERE work_order_id = $1")
        .bind(wo)
        .fetch_one(&app.db)
        .await
        .unwrap_or(asphalt);

    // Usage and progress are refused before work starts.
    app.post(&worker, &format!("{base}/material-usage"), json!({ "material_id": asphalt, "quantity": 1 }))
        .await
        .expect(409);
    app.patch(&worker, &format!("/tasks/{task}"), json!({ "status": "in_progress" })).await.expect(409);
    app.post(&manager, &format!("{base}/status"), json!({ "version": 1, "status": "completed" })).await.expect(409);

    app.post(&manager, &format!("{base}/status"), json!({ "version": 1, "status": "scheduled" })).await.expect(200);
    app.post(&worker, &format!("{base}/status"), json!({ "version": 2, "status": "in_progress" })).await.expect(200);
    assert_eq!(app.get(&citizen, &format!("/requests/{request}")).await.expect(200)["status"], "in_progress");

    let early = app
        .post(&worker, &format!("{base}/submit-completion"), json!({ "version": 3, "completion_notes": "done" }))
        .await;
    assert_eq!(early.code(), "tasks_unfinished");

    let lines = app
        .post(&worker, &format!("{base}/material-usage"), json!({ "material_id": asphalt, "quantity": 10 }))
        .await
        .expect(201);
    assert_eq!(lines[0]["estimated_quantity"], 8);
    assert_eq!(lines[0]["actual_quantity"], 10);
    // 120 minutes at 1500 cents per hour.
    app.patch(
        &worker,
        &format!("/tasks/{task}"),
        json!({ "status": "done", "minutes_worked": 120, "note": "compacted" }),
    )
    .await
    .expect(200);
    app.post(&worker, &format!("{base}/submit-completion"), json!({ "version": 3, "completion_notes": "done" }))
        .await
        .expect(200);

    let blocked = app.post(&manager, &format!("{base}/approve"), json!({ "version": 4 })).await;
    assert_eq!(blocked.code(), "inspection_required");
    let failed = inspect(&app, wo, "fail").await;
    assert_eq!(failed["status"], "failed");
    assert_eq!(failed["defects"][0]["status"], "open");
    assert_eq!(app.get(&manager, &base).await.expect(200)["status"], "rework");

    let v = version(&app, &manager, wo).await;
    app.post(&worker, &format!("{base}/status"), json!({ "version": v, "status": "in_progress" })).await.expect(200);
    app.post(&worker, &format!("{base}/submit-completion"), json!({ "version": v + 1, "completion_notes": "redone" }))
        .await
        .expect(200);
    assert_eq!(inspect(&app, wo, "pass").await["status"], "passed");
    let defects = app.get(&manager, &format!("{base}/defects")).await.expect(200);
    assert_eq!(defects[0]["status"], "resolved");
    app.post(&worker, &format!("{base}/approve"), json!({ "version": v + 2 })).await.expect(403);
    let done = app.post(&manager, &format!("{base}/approve"), json!({ "version": v + 2 })).await.expect(200);
    assert_eq!(done["status"], "completed");
    assert_eq!(done["assignments"][0]["status"], "completed");

    // Costs: 10 x 1200 material + 3000 labour against a 25000 estimate.
    let costs = app.get(&manager, &format!("{base}/costs")).await.expect(200);
    assert_eq!(costs["actual_material_cost_cents"], 12_000);
    assert_eq!(costs["actual_labor_cost_cents"], 3_000);
    assert_eq!(costs["planned_material_cost_cents"], 9_600);
    assert_eq!(costs["variance_cents"], -10_000);
    let stock: i64 = sqlx::query_scalar("SELECT stock_quantity FROM materials WHERE id = $1")
        .bind(asphalt)
        .fetch_one(&app.db)
        .await
        .expect("stock");
    assert_eq!(stock, 190);

    let year = Utc::now().year();
    let budgets = app.get(&manager, &format!("/budgets?fiscal_year={year}")).await.expect(200);
    assert_eq!(budgets[0]["spent_cents"], 15_000);
    assert_eq!(budgets[0]["remaining_cents"], 49_985_000);
    assert_eq!(budgets[0]["utilization_percent"], 0.03);
    assert_eq!(budgets[0]["committed_cents"], 0);

    assert_eq!(app.get(&citizen, &format!("/requests/{request}")).await.expect(200)["status"], "resolved");
    let closed = app
        .post(
            &citizen,
            &format!("/requests/{request}/resolution"),
            json!({ "confirmed": true, "rating": 4, "comment": "Good" }),
        )
        .await
        .expect(200);
    assert_eq!(closed["status"], "closed");
    assert_eq!(closed["feedback"]["rating"], 4);
    assert_eq!(closed["resolution_sla"], "met");

    let performance = app.get(&admin, "/analytics/performance").await.expect(200);
    assert_eq!(performance["resolved_count"], 1);
    assert_eq!(performance["resolution_sla_compliance_percent"], 100.0);
    let work = app.get(&admin, "/analytics/work-orders").await.expect(200);
    assert_eq!(work["completion_rate_percent"], 100.0);
    assert_eq!(app.get(&admin, "/analytics/satisfaction").await.expect(200)["average_rating"], 4.0);
    let breakdown = app.get(&admin, "/analytics/requests").await.expect(200);
    assert_eq!(breakdown["total"], 4);
    let load = app.get(&admin, "/analytics/departments").await.expect(200);
    assert_eq!(load.as_array().map(Vec::len), Some(3));

    let history = app.get(&manager, &format!("{base}/history")).await.expect(200);
    let actions: Vec<&str> = history.as_array().expect("list").iter().filter_map(|e| e["action"].as_str()).collect();
    for expected in [
        "work_order.created",
        "work_order.assigned",
        "material.used",
        "inspection.completed",
        "work_order.status_changed",
    ] {
        assert!(actions.contains(&expected), "missing {expected} in {actions:?}");
    }
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn grouped_requests_reopen_and_get_new_work(db: PgPool) {
    let app = App::new(db).await;
    let manager = app.token("manager.roads@riverton").await;
    let citizen = app.token("citizen@riverton").await;
    let (a, b) = (app.approved_request("Crack one").await, app.approved_request("Crack two").await);
    let wo = app.new_work_order("Resurface", false, &[a, b]).await;
    let taken = app
        .post(
            &manager,
            "/work-orders",
            json!({ "department_id": app.department("ROADS").await,
        "title": "again", "scope": "s", "priority": "low", "request_ids": [a] }),
        )
        .await;
    assert_eq!(taken.code(), "has_work_order");
    let unapproved = app.request_by_title("Street light").await;
    app.post(&manager, &format!("/work-orders/{wo}/requests"), json!({ "request_ids": [unapproved] }))
        .await
        .expect(404);

    let base = format!("/work-orders/{wo}");
    let worker_id = app.user_id("worker2@riverton.example").await;
    app.post(
        &manager,
        &format!("{base}/assignments"),
        json!({ "user_id": worker_id, "starts_at": at(5, 8), "ends_at": at(5, 12) }),
    )
    .await
    .expect(201);
    app.post(&manager, &format!("{base}/status"), json!({ "version": 1, "status": "scheduled" })).await.expect(200);
    app.post(&manager, &format!("{base}/status"), json!({ "version": 2, "status": "in_progress" })).await.expect(200);
    app.post(&manager, &format!("{base}/submit-completion"), json!({ "version": 3, "completion_notes": "ok" }))
        .await
        .expect(200);
    app.post(&manager, &format!("{base}/approve"), json!({ "version": 4 })).await.expect(200);

    app.post(&citizen, &format!("/requests/{a}/resolution"), json!({ "confirmed": false })).await.expect(400);
    let reopened = app
        .post(&citizen, &format!("/requests/{a}/resolution"), json!({ "confirmed": false, "comment": "Still cracked" }))
        .await
        .expect(200);
    assert_eq!(reopened["status"], "under_review");
    assert!(reopened["work_order_id"].is_null());
    assert!(reopened["resolved_at"].is_null());
    let v = reopened["version"].as_i64().expect("version");
    app.post(&manager, &format!("/requests/{a}/status"), json!({ "version": v, "status": "approved" }))
        .await
        .expect(200);
    app.new_work_order("Second visit", false, &[a]).await;
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn cancelling_work_returns_requests_and_frees_people(db: PgPool) {
    let app = App::new(db).await;
    let manager = app.token("manager.roads@riverton").await;
    let request = app.request_by_title("Deep pothole").await;
    let wo = app.seeded_work_order().await;
    app.post(&manager, &format!("/work-orders/{wo}/status"), json!({ "version": 1, "status": "cancelled" }))
        .await
        .expect(200);
    let after = app.get(&manager, &format!("/requests/{request}")).await.expect(200);
    assert_eq!(after["status"], "approved");
    assert!(after["work_order_id"].is_null());
    let slots: i64 = sqlx::query_scalar("SELECT count(*) FROM assignment_slots s JOIN assignments a ON a.id = s.assignment_id WHERE a.work_order_id = $1")
        .bind(wo).fetch_one(&app.db).await.expect("count");
    assert_eq!(slots, 0);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn equipment_maintenance_materials_and_updates(db: PgPool) {
    let app = App::new(db).await;
    let manager = app.token("manager.roads@riverton").await;
    let admin = app.token("admin@riverton").await;
    let roller = app
        .id(
            "SELECT e.id FROM equipment e JOIN municipalities m ON m.id = e.municipality_id WHERE m.code = $1",
            "RIVERTON",
        )
        .await;
    app.post(
        &manager,
        &format!("/equipment/{roller}/maintenance"),
        json!({ "performed_on": Utc::now().date_naive(), "description": "Service", "cost_cents": 5000 }),
    )
    .await
    .expect(201);
    let spend = app.get(&manager, "/expenditures?category=equipment").await.expect(200);
    assert_eq!(spend["data"][0]["amount_cents"], 5000);
    app.patch(&manager, &format!("/equipment/{roller}"), json!({ "status": "maintenance" })).await.expect(200);
    let wo = app.seeded_work_order().await;
    let booking = app
        .post(
            &manager,
            &format!("/work-orders/{wo}/equipment-bookings"),
            json!({ "equipment_id": roller, "starts_at": at(4, 8), "ends_at": at(4, 9) }),
        )
        .await;
    assert_eq!(booking.code(), "unavailable");

    let material = app
        .post(
            &admin,
            "/materials",
            json!({ "sku": "PIPE", "name": "Pipe", "unit": "m", "unit_cost_cents": 100, "stock_quantity": 5 }),
        )
        .await
        .expect(201);
    let id = uuid(&material["id"]);
    assert_eq!(
        app.patch(&admin, &format!("/materials/{id}"), json!({ "restock_quantity": 10 })).await.expect(200)
            ["stock_quantity"],
        15
    );
    let roads = app.department("ROADS").await;
    let manual_labor = json!({ "department_id": roads, "category": "labor", "amount_cents": 1, "description": "x" });
    app.post(&manager, "/expenditures", manual_labor).await.expect(400);

    app.post(
        &manager,
        "/department-updates",
        json!({ "department_id": roads, "title": "Road closure", "body": "Mall Road closed Friday" }),
    )
    .await
    .expect(201);
    let citizen = app.token("citizen@riverton").await;
    assert_eq!(app.get(&citizen, "/department-updates").await.expect(200)["pagination"]["total"], 1);
    let inbox = app.get(&citizen, "/notifications?unread=true").await.expect(200);
    assert!(inbox["data"].as_array().expect("data").iter().any(|n| n["kind"] == "department_update"));
    let marked = app.post(&citizen, "/notifications/read-all", json!({})).await.expect(200);
    assert!(marked["count"].as_u64().expect("count") >= 1);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn approver_can_send_work_back_and_pay_rates_are_restricted(db: PgPool) {
    let app = App::new(db).await;
    let manager = app.token("manager.roads@riverton").await;
    let dispatcher = app.token("dispatcher@riverton").await;
    let wo = app.new_work_order("Sign repair", false, &[]).await;
    let base = format!("/work-orders/{wo}");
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
    app.post(&dispatcher, &format!("{base}/rework"), json!({ "version": 4, "reason": "crooked" })).await.expect(403);
    let back =
        app.post(&manager, &format!("{base}/rework"), json!({ "version": 4, "reason": "crooked" })).await.expect(200);
    assert_eq!(back["status"], "rework");

    let path = format!("/staff/{worker}");
    assert_eq!(app.get(&manager, &path).await.expect(200)["hourly_rate_cents"], 1400);
    assert!(app.get(&dispatcher, &path).await.expect(200)["hourly_rate_cents"].is_null());
    let own = app.token("worker2@riverton").await;
    assert_eq!(app.get(&own, &path).await.expect(200)["hourly_rate_cents"], 1400);
}

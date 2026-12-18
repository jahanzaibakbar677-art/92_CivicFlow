//! Citizen submissions, triage, duplicates, comments, SLA and search.
use crate::harness::*;
use chrono::{DateTime, Duration, Utc};
use serde_json::{json, Value};
use sqlx::PgPool;

fn time(value: &Value) -> DateTime<Utc> {
    value.as_str().and_then(|v| v.parse().ok()).expect("timestamp")
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn creation_sets_priority_deadlines_and_history(db: PgPool) {
    let app = App::new(db).await;
    let citizen = app.token("citizen@riverton").await;
    let body = json!({ "category_id": app.category("ROAD").await, "title": "Collapsed road", "description": "Large hole",
        "address": "1 High Street", "severity": "critical" });
    let created = app.post(&citizen, "/requests", body).await.expect(201);
    assert_eq!(created["status"], "submitted");
    assert_eq!(created["priority"], "urgent");
    assert_eq!(created["response_sla"], "on_track");
    // ROAD is 168 h to resolve at medium priority; urgent is a quarter of that.
    assert_eq!(time(&created["resolution_due_at"]) - time(&created["created_at"]), Duration::hours(42));
    assert!(created["possible_duplicates"].as_array().expect("list").is_empty());
    let id = uuid(&created["id"]);
    let history = app.get(&citizen, &format!("/requests/{id}/history")).await.expect(200);
    assert_eq!(history[0]["to_status"], "submitted");
    assert!(history[0]["changed_by"].is_null());

    let manager = app.token("manager.roads@riverton").await;
    let inbox = app.get(&manager, "/notifications?unread=true").await.expect(200);
    assert!(inbox["data"].as_array().expect("data").iter().any(|n| n["request_id"] == created["id"]));
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn resubmissions_do_not_create_duplicates(db: PgPool) {
    let app = App::new(db).await;
    let citizen = app.token("citizen@riverton").await;
    let body = json!({ "category_id": app.category("ROAD").await, "title": "Broken kerb", "description": "d", "address": "2 Low Street" });
    let send = |key: &'static str, body: Value| {
        let (app, citizen) = (app.clone(), citizen.clone());
        async move { app.send("POST", "/api/v1/requests", Some(&citizen), &[("idempotency-key", key)], Some(body)).await }
    };
    let first = send("k-1", body.clone()).await.expect(201);
    let replay = send("k-1", body.clone()).await.expect(200);
    assert_eq!(first["id"], replay["id"]);
    let repeat = app.post(&citizen, "/requests", body).await;
    assert_eq!(repeat.code(), "duplicate_submission");
    repeat.expect(409);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn invalid_requests_are_rejected(db: PgPool) {
    let app = App::new(db).await;
    let citizen = app.token("citizen@riverton").await;
    let road = app.category("ROAD").await;
    let base = json!({ "category_id": road, "title": "t", "description": "d", "address": "a" });
    let with = |key: &str, value: Value| {
        let mut body = base.clone();
        body[key] = value;
        body
    };
    app.post(&citizen, "/requests", with("title", json!("   "))).await.expect(422);
    app.post(&citizen, "/requests", with("latitude", json!(31.0))).await.expect(400);
    app.post(&citizen, "/requests", with("longitude", json!(500.0))).await.expect(422);
    app.post(&citizen, "/requests", with("severity", json!("apocalyptic"))).await.expect(400);
    app.post(&citizen, "/requests", with("status", json!("approved"))).await.expect(400);
    app.post(&citizen, "/requests", with("category_id", json!("not-a-uuid"))).await.expect(400);
    app.get(&citizen, "/requests/not-a-uuid").await.expect(400);
    app.get(&citizen, "/requests?sort=password").await.expect(400);
    app.get(&citizen, "/requests?near_lat=1").await.expect(400);
    // Staff accounts do not file citizen requests.
    let dispatcher = app.token("dispatcher@riverton").await;
    app.post(&dispatcher, "/requests", base.clone()).await.expect(403);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn information_request_round_trip_and_comment_visibility(db: PgPool) {
    let app = App::new(db).await;
    let citizen = app.token("citizen@riverton").await;
    let dispatcher = app.token("dispatcher@riverton").await;
    let id = app.request_by_title("Street light").await;
    let path = format!("/requests/{id}");
    app.post(&dispatcher, &format!("{path}/status"), json!({ "version": 1, "status": "info_requested" }))
        .await
        .expect(400);
    app.post(
        &dispatcher,
        &format!("{path}/status"),
        json!({ "version": 1, "status": "info_requested", "note": "Which pole?" }),
    )
    .await
    .expect(200);
    app.post(&dispatcher, &format!("{path}/comments"), json!({ "body": "internal only", "internal": true }))
        .await
        .expect(201);
    let reply = app
        .post(&citizen, &format!("{path}/comments"), json!({ "body": "Pole 14", "internal": true }))
        .await
        .expect(201);
    assert_eq!(reply["internal"], false);
    assert_eq!(app.get(&citizen, &path).await.expect(200)["status"], "under_review");

    let visible = app.get(&citizen, &format!("{path}/comments")).await.expect(200);
    assert_eq!(visible.as_array().map(Vec::len), Some(1));
    let all = app.get(&dispatcher, &format!("{path}/comments")).await.expect(200);
    assert_eq!(all.as_array().map(Vec::len), Some(2));
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn citizen_edits_use_optimistic_locking(db: PgPool) {
    let app = App::new(db).await;
    let citizen = app.token("citizen@riverton").await;
    let id = app.request_by_title("Street light").await;
    let path = format!("/requests/{id}");
    let edited = app.patch(&citizen, &path, json!({ "version": 1, "title": "Street light out" })).await.expect(200);
    assert_eq!(edited["version"], 2);
    let stale = app.patch(&citizen, &path, json!({ "version": 1, "title": "again" })).await;
    assert_eq!(stale.code(), "stale_version");
    app.post(&citizen, &format!("{path}/cancel"), json!({ "version": 2 })).await.expect(200);
    app.patch(&citizen, &path, json!({ "version": 3, "title": "too late" })).await.expect(409);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn triage_reprioritises_and_reroutes(db: PgPool) {
    let app = App::new(db).await;
    let dispatcher = app.token("dispatcher@riverton").await;
    let id = app.request_by_title("Garbage").await;
    let water = app.category("WATER").await;
    let out = app
        .post(
            &dispatcher,
            &format!("/requests/{id}/triage"),
            json!({ "version": 1, "category_id": water, "priority": "urgent" }),
        )
        .await
        .expect(200);
    assert_eq!(out["status"], "under_review");
    assert_eq!(uuid(&out["department_id"]), app.department("UTIL").await);
    // WATER: 48 h, urgent quarters it.
    assert_eq!(time(&out["resolution_due_at"]) - time(&out["created_at"]), Duration::hours(12));
    assert!(!out["first_responded_at"].is_null());
    app.post(&dispatcher, &format!("/requests/{id}/status"), json!({ "version": 2, "status": "resolved" }))
        .await
        .expect(409);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn related_reports_are_detected_and_can_be_closed_as_duplicates(db: PgPool) {
    let app = App::new(db).await;
    let neighbour = app.token("citizen2@riverton").await;
    let dispatcher = app.token("dispatcher@riverton").await;
    let original = app.request_by_title("Deep pothole").await;
    let body = json!({ "category_id": app.category("ROAD").await, "title": "Deep pothole on Mall Road",
        "description": "Pothole damaging cars in the left lane", "address": "10 Mall Road",
        "latitude": 31.5205, "longitude": 74.3588 });
    let report = uuid(&app.post(&neighbour, "/requests", body).await.expect(201)["id"]);
    let candidates = app.get(&dispatcher, &format!("/requests/{report}/duplicates")).await.expect(200);
    assert_eq!(uuid(&candidates[0]["id"]), original);
    assert!(candidates[0]["distance_m"].as_f64().expect("distance") < 50.0);

    let closed = app
        .post(
            &dispatcher,
            &format!("/requests/{report}/status"),
            json!({ "version": 1, "status": "duplicate", "duplicate_of": original }),
        )
        .await
        .expect(200);
    assert_eq!(closed["status"], "duplicate");
    let links = app.get(&dispatcher, &format!("/requests/{original}/links")).await.expect(200);
    assert_eq!(links[0]["link_type"], "duplicate");
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn filtering_pagination_and_geography(db: PgPool) {
    let app = App::new(db).await;
    let admin = app.token("admin@riverton").await;
    let page = app.get(&admin, "/requests?per_page=3&page=2&order=asc").await.expect(200);
    assert_eq!(page["pagination"], json!({ "page": 2, "per_page": 3, "total": 4, "total_pages": 2 }));
    assert_eq!(page["data"].as_array().map(Vec::len), Some(1));
    let total = |value: Value| value["pagination"]["total"].as_i64().expect("total");
    assert_eq!(total(app.get(&admin, "/requests?status=approved").await.expect(200)), 1);
    assert_eq!(total(app.get(&admin, "/requests?q=garbage").await.expect(200)), 1);
    // Seeded points are about 590 m apart.
    assert_eq!(total(app.get(&admin, "/requests?near_lat=31.5204&near_lng=74.3587&radius_m=700").await.expect(200)), 2);
    assert_eq!(total(app.get(&admin, "/requests?min_lat=31.52&max_lat=31.521").await.expect(200)), 1);
    let cells = app.get(&admin, "/analytics/geography").await.expect(200);
    let counted: i64 = cells.as_array().expect("cells").iter().filter_map(|c| c["total"].as_i64()).sum();
    assert_eq!(counted, 4);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn attachments_are_metadata_with_safe_names(db: PgPool) {
    let app = App::new(db).await;
    let citizen = app.token("citizen@riverton").await;
    let id = app.request_by_title("Deep pothole").await;
    let path = format!("/requests/{id}/attachments");
    let ok = json!({ "file_name": "hole.jpg", "content_type": "image/jpeg", "size_bytes": 1000, "storage_key": "uploads/abc.jpg" });
    app.post(&citizen, &path, ok.clone()).await.expect(201);
    for (field, value) in
        [("content_type", json!("text/html")), ("storage_key", json!("../etc/passwd")), ("size_bytes", json!(0))]
    {
        let mut bad = ok.clone();
        bad[field] = value;
        let response = app.post(&citizen, &path, bad).await;
        assert!(response.status.is_client_error(), "{field}");
    }
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn overdue_requests_escalate_once_per_level(db: PgPool) {
    let app = App::new(db).await;
    let admin = app.token("admin@riverton").await;
    let id = app.request_by_title("Water leaking").await;
    // Age the record: due 1 hour ago on a 100 hour window.
    sqlx::query("UPDATE service_requests SET created_at = now() - interval '101 hours',
                 response_due_at = now() - interval '90 hours', resolution_due_at = now() - interval '1 hour' WHERE id = $1")
        .bind(id)
        .execute(&app.db)
        .await
        .expect("age");
    assert_eq!(app.post(&admin, "/requests/escalate-overdue", json!({})).await.expect(200)["count"], 1);
    assert_eq!(app.post(&admin, "/requests/escalate-overdue", json!({})).await.expect(200)["count"], 0);
    let detail = app.get(&admin, &format!("/requests/{id}")).await.expect(200);
    assert_eq!(detail["escalation_level"], 1);
    assert_eq!(detail["resolution_sla"], "breached");
    assert_eq!(app.get(&admin, "/requests?overdue=true").await.expect(200)["pagination"]["total"], 1);
    assert_eq!(app.get(&admin, "/analytics/performance").await.expect(200)["open_overdue_count"], 1);
    let manager = app.token("manager.utilities@riverton").await;
    let inbox = app.get(&manager, "/notifications").await.expect(200);
    assert!(inbox["data"].as_array().expect("data").iter().any(|n| n["kind"] == "request_escalated"));
}

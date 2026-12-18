//! Crew scheduling, availability and conflict prevention.
use crate::harness::*;
use chrono::Datelike;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

async fn assign(app: &App, work_order: Uuid, body: Value) -> Response {
    let manager = app.token("manager.roads@riverton").await;
    app.post(&manager, &format!("/work-orders/{work_order}/assignments"), body).await
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn people_cannot_be_double_booked(db: PgPool) {
    let app = App::new(db).await;
    let wo = app.new_work_order("Job", true, &[]).await;
    let worker = app.user_id("worker@riverton.example").await;
    let slot = |from, to| json!({ "user_id": worker, "starts_at": at(6, from), "ends_at": at(6, to) });
    let first = assign(&app, wo, slot(8, 12)).await.expect(201);
    let clash = assign(&app, wo, slot(11, 13)).await;
    assert_eq!(clash.code(), "schedule_conflict");
    // Back-to-back bookings are fine.
    assign(&app, wo, slot(12, 14)).await.expect(201);
    // The crew containing the same worker clashes too, and leaves nothing behind.
    let crew = app
        .id("SELECT c.id FROM crews c JOIN municipalities m ON m.id = c.municipality_id WHERE m.code = $1", "RIVERTON")
        .await;
    let crew_body = json!({ "crew_id": crew, "starts_at": at(6, 9), "ends_at": at(6, 10) });
    assign(&app, wo, crew_body.clone()).await.expect(409);
    let manager = app.token("manager.roads@riverton").await;
    app.post(&manager, &format!("/assignments/{}/cancel", uuid(&first["id"])), json!({})).await.expect(200);
    assign(&app, wo, crew_body).await.expect(201);

    assign(&app, wo, json!({ "user_id": worker, "crew_id": crew, "starts_at": at(7, 8), "ends_at": at(7, 9) }))
        .await
        .expect(400);
    assign(&app, wo, slot(14, 14)).await.expect(400);
    let outsider = app.user_id("citizen@riverton.example").await;
    assign(&app, wo, json!({ "user_id": outsider, "starts_at": at(7, 8), "ends_at": at(7, 9) })).await.expect(400);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn time_off_and_shifts_are_respected(db: PgPool) {
    let app = App::new(db).await;
    let manager = app.token("manager.roads@riverton").await;
    let wo = app.new_work_order("Job", true, &[]).await;
    let worker = app.user_id("worker@riverton.example").await;
    app.post(
        &manager,
        &format!("/staff/{worker}/time-off"),
        json!({ "starts_at": at(8, 0), "ends_at": at(9, 0), "reason": "leave" }),
    )
    .await
    .expect(201);
    let body = |day, from, to| json!({ "user_id": worker, "starts_at": at(day, from), "ends_at": at(day, to) });
    assert_eq!(assign(&app, wo, body(8, 5, 6)).await.code(), "unavailable");

    // Karachi is UTC+5: a 09:00-17:00 shift is 04:00-12:00 UTC.
    let weekday = at(10, 0).weekday().number_from_monday();
    app.put(
        &manager,
        &format!("/staff/{worker}/shifts"),
        json!({ "shifts": [{ "weekday": weekday, "start_time": "09:00:00", "end_time": "17:00:00" }] }),
    )
    .await
    .expect(200);
    assert_eq!(assign(&app, wo, body(10, 2, 3)).await.code(), "outside_shift");
    assert_eq!(assign(&app, wo, body(11, 5, 6)).await.code(), "outside_shift");
    assign(&app, wo, body(10, 4, 12)).await.expect(201);
    let booked = app
        .post(
            &manager,
            &format!("/staff/{worker}/time-off"),
            json!({ "starts_at": at(10, 5), "ends_at": at(10, 6), "reason": "x" }),
        )
        .await;
    assert_eq!(booked.code(), "schedule_conflict");

    let detail = app.get(&manager, &format!("/staff/{worker}")).await.expect(200);
    assert_eq!(detail["shifts"].as_array().map(Vec::len), Some(1));
    let workload = app.get(&manager, "/workload").await.expect(200);
    assert!(workload.as_array().expect("list").iter().any(|w| w["open_tasks"] == 1));
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn crew_membership_changes_update_upcoming_slots(db: PgPool) {
    let app = App::new(db).await;
    let manager = app.token("manager.roads@riverton").await;
    let crew = app
        .id("SELECT c.id FROM crews c JOIN municipalities m ON m.id = c.municipality_id WHERE m.code = $1", "RIVERTON")
        .await;
    let (w1, w2) = (app.user_id("worker@riverton.example").await, app.user_id("worker2@riverton.example").await);
    let set = |members: Vec<Uuid>| json!({ "member_ids": members });
    app.put(&manager, &format!("/crews/{crew}/members"), set(vec![w1])).await.expect(200);
    let list = app.get(&manager, "/assignments").await.expect(200);
    assert_eq!(list["data"][0]["member_ids"], json!([w1]));
    app.put(&manager, &format!("/crews/{crew}/members"), set(vec![w1, w2])).await.expect(200);
    let list = app.get(&manager, "/assignments").await.expect(200);
    assert_eq!(list["data"][0]["member_ids"].as_array().map(Vec::len), Some(2));
    let utilities_staff = app.user_id("manager.utilities@riverton.example").await;
    app.put(&manager, &format!("/crews/{crew}/members"), set(vec![utilities_staff])).await.expect(400);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn equipment_cannot_be_double_booked(db: PgPool) {
    let app = App::new(db).await;
    let manager = app.token("manager.roads@riverton").await;
    let wo = app.new_work_order("Job", true, &[]).await;
    let roller = app
        .id(
            "SELECT e.id FROM equipment e JOIN municipalities m ON m.id = e.municipality_id WHERE m.code = $1",
            "RIVERTON",
        )
        .await;
    let path = format!("/work-orders/{wo}/equipment-bookings");
    let body = |from, to| json!({ "equipment_id": roller, "starts_at": at(6, from), "ends_at": at(6, to) });
    app.post(&manager, &path, body(8, 12)).await.expect(201);
    assert_eq!(app.post(&manager, &path, body(9, 10)).await.code(), "schedule_conflict");
    app.post(&manager, &path, body(12, 13)).await.expect(201);
    app.patch(&manager, &format!("/equipment/{roller}"), json!({ "status": "retired" })).await.expect(409);
    let bookings = app.get(&manager, &format!("/equipment/{roller}/bookings")).await.expect(200);
    assert_eq!(bookings.as_array().map(Vec::len), Some(2));
}

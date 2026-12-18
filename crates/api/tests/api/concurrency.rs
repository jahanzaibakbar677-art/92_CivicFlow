//! Races that must have exactly one winner.
use crate::harness::*;
use serde_json::json;
use sqlx::PgPool;

fn statuses(a: &Response, b: &Response) -> Vec<u16> {
    let mut s = vec![a.status.as_u16(), b.status.as_u16()];
    s.sort_unstable();
    s
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn two_dispatchers_cannot_book_the_same_worker(db: PgPool) {
    let app = App::new(db).await;
    let manager = app.token("manager.roads@riverton").await;
    let dispatcher = app.token("dispatcher@riverton").await;
    let (one, two) = (app.new_work_order("One", true, &[]).await, app.new_work_order("Two", true, &[]).await);
    let body =
        json!({ "user_id": app.user_id("worker@riverton.example").await, "starts_at": at(6, 8), "ends_at": at(6, 12) });
    let (p1, p2) = (format!("/work-orders/{one}/assignments"), format!("/work-orders/{two}/assignments"));
    let (a, b) = tokio::join!(app.post(&manager, &p1, body.clone()), app.post(&dispatcher, &p2, body.clone()));
    assert_eq!(statuses(&a, &b), [201, 409], "{} / {}", a.body, b.body);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn simultaneous_triage_with_one_version_has_one_winner(db: PgPool) {
    let app = App::new(db).await;
    let dispatcher = app.token("dispatcher@riverton").await;
    let admin = app.token("admin@riverton").await;
    let id = app.request_by_title("Garbage").await;
    let path = format!("/requests/{id}/triage");
    let (a, b) = tokio::join!(
        app.post(&dispatcher, &path, json!({ "version": 1, "priority": "high" })),
        app.post(&admin, &path, json!({ "version": 1, "priority": "urgent" }))
    );
    assert_eq!(statuses(&a, &b), [200, 409], "{} / {}", a.body, b.body);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn double_clicked_submissions_create_one_request(db: PgPool) {
    let app = App::new(db).await;
    let citizen = app.token("citizen@riverton").await;
    let body =
        json!({ "category_id": app.category("ROAD").await, "title": "Twice", "description": "d", "address": "a" });
    let send =
        || app.send("POST", "/api/v1/requests", Some(&citizen), &[("idempotency-key", "same")], Some(body.clone()));
    let (a, b) = tokio::join!(send(), send());
    assert_eq!(statuses(&a, &b), [200, 201], "{} / {}", a.body, b.body);
    assert_eq!(a.body["id"], b.body["id"]);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn stock_cannot_be_oversold(db: PgPool) {
    let app = App::new(db).await;
    let manager = app.token("manager.roads@riverton").await;
    let admin = app.token("admin@riverton").await;
    let material = app
        .post(
            &admin,
            "/materials",
            json!({ "sku": "SCARCE", "name": "Scarce", "unit": "x", "unit_cost_cents": 1, "stock_quantity": 10 }),
        )
        .await
        .expect(201);
    let (one, two) = (app.new_work_order("One", true, &[]).await, app.new_work_order("Two", true, &[]).await);
    let worker = app.user_id("worker@riverton.example").await;
    for (wo, day) in [(one, 6), (two, 7)] {
        let base = format!("/work-orders/{wo}");
        app.post(
            &manager,
            &format!("{base}/assignments"),
            json!({ "user_id": worker, "starts_at": at(day, 8), "ends_at": at(day, 9) }),
        )
        .await
        .expect(201);
        app.post(&manager, &format!("{base}/status"), json!({ "version": 1, "status": "scheduled" })).await.expect(200);
        app.post(&manager, &format!("{base}/status"), json!({ "version": 2, "status": "in_progress" }))
            .await
            .expect(200);
    }
    let body = json!({ "material_id": material["id"], "quantity": 7 });
    let (p1, p2) = (format!("/work-orders/{one}/material-usage"), format!("/work-orders/{two}/material-usage"));
    let (a, b) = tokio::join!(app.post(&manager, &p1, body.clone()), app.post(&manager, &p2, body.clone()));
    assert_eq!(statuses(&a, &b), [201, 409], "{} / {}", a.body, b.body);
    let stock: i64 = sqlx::query_scalar("SELECT stock_quantity FROM materials WHERE sku = 'SCARCE'")
        .fetch_one(&app.db)
        .await
        .expect("stock");
    assert_eq!(stock, 3);
}

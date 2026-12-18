use crate::harness::*;
use civicflow_api::auth::issue_token;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

fn registration(email: &str, password: &str) -> serde_json::Value {
    json!({ "municipality_code": "RIVERTON", "email": email, "password": password, "full_name": "New Citizen" })
}

async fn login(app: &App, email: &str, password: &str) -> Response {
    app.send("POST", "/api/v1/auth/login", None, &[], Some(json!({ "email": email, "password": password }))).await
}

async fn register(app: &App, body: serde_json::Value) -> Response {
    app.send("POST", "/api/v1/auth/register", None, &[], Some(body)).await
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn register_login_and_profile(db: PgPool) {
    let app = App::new(db).await;
    let created = register(&app, registration("new@person.example", "a-long-password")).await.expect(201);
    assert_eq!(created["user"]["role"], "citizen");
    assert!(created["user"].get("password_hash").is_none());

    let session = login(&app, "NEW@person.example", "a-long-password").await.expect(200);
    let token = session["access_token"].as_str().expect("token");
    let me = app.get(token, "/auth/me").await.expect(200);
    assert_eq!(me["user"]["email"], "new@person.example");
    assert!(me["permissions"].as_array().expect("list").contains(&json!("create_request")));

    let updated = app.patch(token, "/auth/me", json!({ "address": "5 Canal Road" })).await.expect(200);
    assert_eq!(updated["address"], "5 Canal Road");

    let again = register(&app, registration("New@Person.example", "a-long-password")).await;
    assert_eq!(again.code(), "email_taken");
    again.expect(409);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn invalid_input_is_rejected_without_echoing_secrets(db: PgPool) {
    let app = App::new(db).await;
    let body = register(&app, registration("x@y.example", "short")).await.expect(422);
    assert!(body["error"]["details"]["password"].is_array());
    assert!(!body.to_string().contains("short\""), "{body}");

    // A citizen cannot smuggle a role in.
    let mut sneaky = registration("s@y.example", "a-long-password");
    sneaky["role"] = json!("municipal_admin");
    register(&app, sneaky).await.expect(400);

    let mut unknown = registration("u@y.example", "a-long-password");
    unknown["municipality_code"] = json!("NOPE");
    register(&app, unknown).await.expect(400);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn bad_credentials_are_uniform_and_throttled(db: PgPool) {
    let app = App::new(db).await;
    let wrong = login(&app, "citizen@riverton.example", "nope").await.expect(401);
    let unknown = login(&app, "ghost@riverton.example", "nope").await.expect(401);
    assert_eq!(wrong["error"]["message"], unknown["error"]["message"]);
    for _ in 0..7 {
        login(&app, "citizen@riverton.example", "nope").await.expect(401);
    }
    login(&app, "citizen@riverton.example", PASSWORD).await.expect(429);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn tokens_are_validated_and_revocable(db: PgPool) {
    let app = App::new(db).await;
    app.send("GET", "/api/v1/auth/me", None, &[], None).await.expect(401);
    app.get("garbage", "/auth/me").await.expect(401);
    let citizen_id = app.user_id("citizen@riverton.example").await;
    let expired = issue_token(SECRET, citizen_id, 0, -10).expect("token");
    app.get(&expired, "/auth/me").await.expect(401);
    let forged = issue_token("some-other-secret-0123456789abcdefgh", citizen_id, 0, 10).expect("token");
    app.get(&forged, "/auth/me").await.expect(401);
    let orphan = issue_token(SECRET, Uuid::new_v4(), 0, 10).expect("token");
    app.get(&orphan, "/auth/me").await.expect(401);

    let old = app.token("citizen@riverton").await;
    let changed = app
        .post(
            &old,
            "/auth/change-password",
            json!({ "current_password": PASSWORD, "new_password": "another-long-password" }),
        )
        .await
        .expect(200);
    app.get(&old, "/auth/me").await.expect(401);
    app.get(changed["access_token"].as_str().expect("token"), "/auth/me").await.expect(200);

    let admin = app.token("admin@riverton").await;
    let neighbour = app.token("citizen2@riverton").await;
    let neighbour_id = app.user_id("citizen2@riverton.example").await;
    app.patch(&admin, &format!("/users/{neighbour_id}"), json!({ "status": "suspended" })).await.expect(200);
    app.get(&neighbour, "/auth/me").await.expect(401);
    login(&app, "citizen2@riverton.example", PASSWORD).await.expect(401);
}

#[sqlx::test(migrator = "civicflow_api::MIGRATOR")]
async fn health_docs_and_unknown_routes(db: PgPool) {
    let app = App::new(db).await;
    app.send("GET", "/health/live", None, &[], None).await.expect(200);
    app.send("GET", "/health/ready", None, &[], None).await.expect(200);
    let doc = app.send("GET", "/api-docs/openapi.json", None, &[], None).await.expect(200);
    assert!(doc["paths"]["/api/v1/requests"]["post"].is_object());
    assert!(doc["components"]["securitySchemes"]["bearer"].is_object());
    let missing = app.send("GET", "/api/v1/nothing", None, &[], None).await.expect(404);
    assert_eq!(missing["error"]["code"], "not_found");
}

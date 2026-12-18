use axum::{
    body::Body,
    http::{Request, StatusCode},
    Router,
};
use chrono::{DateTime, Duration, Utc};
use civicflow_api::{auth::issue_token, config::Config, routes, seed, state::AppState};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

pub const PASSWORD: &str = "Test-Password-123";
pub const SECRET: &str = "integration-test-secret-0123456789abcdef";

#[derive(Clone)]
pub struct App {
    pub router: Router,
    pub db: PgPool,
}

pub fn config() -> Config {
    Config {
        database_url: String::new(),
        jwt_secret: SECRET.into(),
        jwt_ttl_minutes: 30,
        bind_addr: ([127, 0, 0, 1], 0).into(),
        cors_allowed_origins: vec!["http://localhost:5173".into()],
        database_max_connections: 5,
        run_migrations: false,
        escalation_interval_seconds: 0,
        log_json: false,
        production: false,
        enable_docs: true,
    }
}

pub struct Response {
    pub status: StatusCode,
    pub body: Value,
}

impl Response {
    #[track_caller]
    pub fn expect(self, status: u16) -> Value {
        assert_eq!(self.status.as_u16(), status, "unexpected status, body: {}", self.body);
        self.body
    }

    pub fn code(&self) -> &str {
        self.body["error"]["code"].as_str().unwrap_or_default()
    }
}

impl App {
    pub async fn new(db: PgPool) -> App {
        seed::demo(&db, PASSWORD.into()).await.expect("seed");
        App { router: routes::build(AppState::new(db.clone(), config())), db }
    }

    pub async fn send(
        &self,
        method: &str,
        path: &str,
        token: Option<&str>,
        headers: &[(&str, &str)],
        body: Option<Value>,
    ) -> Response {
        let mut request = Request::builder().method(method).uri(path);
        if let Some(token) = token {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let body = match body {
            Some(value) => {
                request = request.header("content-type", "application/json");
                Body::from(value.to_string())
            }
            None => Body::empty(),
        };
        let response = self.router.clone().oneshot(request.body(body).expect("request")).await.expect("response");
        let status = response.status();
        let bytes = response.into_body().collect().await.expect("body").to_bytes();
        Response { status, body: serde_json::from_slice(&bytes).unwrap_or(Value::Null) }
    }

    pub async fn get(&self, token: &str, path: &str) -> Response {
        self.send("GET", &format!("/api/v1{path}"), Some(token), &[], None).await
    }
    pub async fn post(&self, token: &str, path: &str, body: Value) -> Response {
        self.send("POST", &format!("/api/v1{path}"), Some(token), &[], Some(body)).await
    }
    pub async fn put(&self, token: &str, path: &str, body: Value) -> Response {
        self.send("PUT", &format!("/api/v1{path}"), Some(token), &[], Some(body)).await
    }
    pub async fn patch(&self, token: &str, path: &str, body: Value) -> Response {
        self.send("PATCH", &format!("/api/v1{path}"), Some(token), &[], Some(body)).await
    }

    pub async fn id(&self, sql: &str, arg: &str) -> Uuid {
        sqlx::query_scalar(sql).bind(arg).fetch_one(&self.db).await.expect(arg)
    }
    pub async fn user_id(&self, email: &str) -> Uuid {
        self.id("SELECT id FROM users WHERE email = $1", email).await
    }
    /// A token for a seeded account, e.g. `token("citizen@riverton")`.
    pub async fn token(&self, who: &str) -> String {
        let id = self.user_id(&format!("{who}.example")).await;
        issue_token(SECRET, id, 0, 30).expect("token")
    }
    pub async fn department(&self, code: &str) -> Uuid {
        self.id("SELECT d.id FROM departments d JOIN municipalities m ON m.id = d.municipality_id WHERE m.code = 'RIVERTON' AND d.code = $1", code).await
    }
    pub async fn category(&self, code: &str) -> Uuid {
        self.id("SELECT c.id FROM service_categories c JOIN municipalities m ON m.id = c.municipality_id WHERE m.code = 'RIVERTON' AND c.code = $1", code).await
    }
    pub async fn request_by_title(&self, title_prefix: &str) -> Uuid {
        self.id("SELECT r.id FROM service_requests r JOIN municipalities m ON m.id = r.municipality_id WHERE m.code = 'RIVERTON' AND r.title LIKE $1 || '%'", title_prefix).await
    }
    /// The work order the demo data creates in Riverton.
    pub async fn seeded_work_order(&self) -> Uuid {
        self.id(
            "SELECT w.id FROM work_orders w JOIN municipalities m ON m.id = w.municipality_id WHERE m.code = $1",
            "RIVERTON",
        )
        .await
    }

    /// Files a new road request and returns its body.
    pub async fn new_request(&self, token: &str, title: &str, address: &str) -> Value {
        let body = json!({ "category_id": self.category("ROAD").await, "title": title,
            "description": format!("{title}: surface is broken and dangerous"), "address": address });
        self.post(token, "/requests", body).await.expect(201)
    }

    /// Files and approves a road request.
    pub async fn approved_request(&self, title: &str) -> Uuid {
        let citizen = self.token("citizen@riverton").await;
        let dispatcher = self.token("dispatcher@riverton").await;
        let created = self.new_request(&citizen, title, &format!("{title} street")).await;
        let id = uuid(&created["id"]);
        self.post(&dispatcher, &format!("/requests/{id}/status"), json!({ "version": 1, "status": "approved" }))
            .await
            .expect(200);
        id
    }

    /// A work order in the roads department without any requests.
    pub async fn new_work_order(&self, title: &str, requires_inspection: bool, requests: &[Uuid]) -> Uuid {
        let manager = self.token("manager.roads@riverton").await;
        let body = json!({ "department_id": self.department("ROADS").await, "title": title, "scope": "Repair",
            "priority": "medium", "estimated_cost_cents": 10000, "requires_inspection": requires_inspection,
            "planned_start": at(2, 0), "planned_end": at(2, 4), "request_ids": requests });
        uuid(&self.post(&manager, "/work-orders", body).await.expect(201)["id"])
    }
}

pub fn uuid(value: &Value) -> Uuid {
    value.as_str().and_then(|v| Uuid::parse_str(v).ok()).expect("uuid")
}

/// A fixed point `days` ahead at `hour`:00 UTC.
pub fn at(days: i64, hour: i64) -> DateTime<Utc> {
    let midnight = Utc::now().date_naive().and_hms_opt(0, 0, 0).expect("midnight").and_utc();
    midnight + Duration::days(days) + Duration::hours(hour)
}

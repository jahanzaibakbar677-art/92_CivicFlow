//! Database rows. These double as response bodies; secrets never appear here.
use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use civicflow_core::*;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

macro_rules! rows {
    ($($(#[$meta:meta])* $name:ident { $($(#[$fmeta:meta])* $field:ident : $ty:ty),+ $(,)? })+) => {$(
        $(#[$meta])*
        #[derive(Debug, Clone, Serialize, sqlx::FromRow, utoipa::ToSchema)]
        pub struct $name { $($(#[$fmeta])* pub $field: $ty),+ }
    )+};
}

rows! {
    User {
        id: Uuid, municipality_id: Option<Uuid>, department_id: Option<Uuid>, email: String,
        full_name: String, phone: Option<String>, address: Option<String>, role: Role,
        status: AccountStatus, created_at: DateTime<Utc>,
    }
    Municipality {
        id: Uuid, code: String, name: String, region: String, timezone: String, contact_email: String,
        active: bool, duplicate_radius_m: i32, duplicate_window_days: i32, auto_escalation: bool,
    }
    PublicMunicipality { code: String, name: String, region: String }
    Department { id: Uuid, municipality_id: Uuid, code: String, name: String, description: String, active: bool }
    Category {
        id: Uuid, municipality_id: Uuid, department_id: Uuid, code: String, name: String,
        default_priority: Priority, sla_response_hours: i32, sla_resolution_hours: i32, active: bool,
    }
    CoverageArea {
        id: Uuid, department_id: Uuid, name: String,
        min_lat: f64, max_lat: f64, min_lng: f64, max_lng: f64,
    }
    ServiceRequest {
        id: Uuid, municipality_id: Uuid, reference: String, citizen_id: Uuid, category_id: Uuid,
        department_id: Uuid, title: String, description: String, address: String,
        latitude: Option<f64>, longitude: Option<f64>, priority: Priority, severity: Severity,
        status: RequestStatus, response_due_at: DateTime<Utc>, resolution_due_at: DateTime<Utc>,
        first_responded_at: Option<DateTime<Utc>>, resolved_at: Option<DateTime<Utc>>,
        escalation_level: i32, version: i32, created_at: DateTime<Utc>, updated_at: DateTime<Utc>,
    }
    StatusChange {
        id: i64, from_status: Option<RequestStatus>, to_status: RequestStatus,
        changed_by: Option<Uuid>, note: Option<String>, created_at: DateTime<Utc>,
    }
    Comment {
        id: Uuid, request_id: Uuid, author_id: Uuid, author_name: String, author_role: Role,
        body: String, internal: bool, created_at: DateTime<Utc>,
    }
    Attachment {
        id: Uuid, request_id: Uuid, uploaded_by: Uuid, file_name: String, content_type: String,
        size_bytes: i64, storage_key: String, created_at: DateTime<Utc>,
    }
    RequestLink { request_id: Uuid, related_request_id: Uuid, link_type: LinkType, created_at: DateTime<Utc> }
    Feedback { request_id: Uuid, rating: i32, comment: Option<String>, created_at: DateTime<Utc> }
    DuplicateCandidate {
        id: Uuid, reference: String, title: String, address: String, status: RequestStatus,
        /// Trigram similarity of title and description, 0 to 1.
        similarity: f32,
        distance_m: Option<f64>,
        created_at: DateTime<Utc>,
    }
    WorkOrder {
        id: Uuid, municipality_id: Uuid, department_id: Uuid, reference: String, title: String,
        scope: String, priority: Priority, status: WorkOrderStatus, estimated_cost_cents: i64,
        requires_inspection: bool, planned_start: Option<DateTime<Utc>>, planned_end: Option<DateTime<Utc>>,
        started_at: Option<DateTime<Utc>>, submitted_at: Option<DateTime<Utc>>,
        completed_at: Option<DateTime<Utc>>, completion_notes: Option<String>, approved_by: Option<Uuid>,
        version: i32, created_at: DateTime<Utc>,
    }
    LinkedRequest { id: Uuid, reference: String, title: String, status: RequestStatus }
    Task {
        id: Uuid, work_order_id: Uuid, title: String, description: String, status: TaskStatus,
        assigned_user_id: Option<Uuid>, progress_percent: i32, estimated_minutes: i32, actual_minutes: i32,
    }
    Progress {
        id: i64, task_id: Option<Uuid>, author_id: Uuid, author_name: String, note: String,
        created_at: DateTime<Utc>,
    }
    Assignment {
        id: Uuid, work_order_id: Uuid, crew_id: Option<Uuid>, user_id: Option<Uuid>,
        starts_at: DateTime<Utc>, ends_at: DateTime<Utc>, status: String, member_ids: Vec<Uuid>,
    }
    StaffMember {
        id: Uuid, full_name: String, email: String, role: Role, department_id: Option<Uuid>,
        status: AccountStatus, job_title: String,
        /// Null unless you may view finance data or the record is your own.
        hourly_rate_cents: Option<i64>,
        weekly_capacity_hours: i32, skills: Vec<String>,
    }
    Shift {
        /// ISO weekday, 1 = Monday.
        weekday: i16,
        start_time: NaiveTime,
        end_time: NaiveTime,
    }
    TimeOff { id: Uuid, user_id: Uuid, starts_at: DateTime<Utc>, ends_at: DateTime<Utc>, reason: String }
    Workload {
        user_id: Uuid, full_name: String, department_id: Option<Uuid>, weekly_capacity_hours: i32,
        scheduled_hours_next_7_days: f64, open_tasks: i64,
    }
    Crew {
        id: Uuid, department_id: Uuid, name: String, active: bool,
        member_ids: Vec<Uuid>, lead_user_id: Option<Uuid>,
    }
    Equipment { id: Uuid, department_id: Uuid, asset_tag: String, name: String, kind: String, status: EquipmentStatus }
    Maintenance { id: Uuid, equipment_id: Uuid, performed_on: NaiveDate, description: String, cost_cents: i64 }
    Booking {
        id: Uuid, equipment_id: Uuid, work_order_id: Uuid,
        starts_at: DateTime<Utc>, ends_at: DateTime<Utc>,
    }
    Material { id: Uuid, sku: String, name: String, unit: String, unit_cost_cents: i64, stock_quantity: i64 }
    ResourceLine {
        material_id: Uuid, sku: String, name: String, unit: String,
        estimated_quantity: i64, actual_quantity: i64, estimated_cost_cents: i64, actual_cost_cents: i64,
    }
    Inspection {
        id: Uuid, work_order_id: Uuid, inspector_id: Uuid, scheduled_at: DateTime<Utc>,
        status: InspectionStatus, summary: Option<String>, completed_at: Option<DateTime<Utc>>,
    }
    InspectionItem {
        id: Uuid, position: i32, label: String, required: bool, result: ItemResult, note: Option<String>,
    }
    Defect {
        id: Uuid, inspection_id: Uuid, work_order_id: Uuid, description: String, severity: Severity,
        status: String, created_at: DateTime<Utc>, resolved_at: Option<DateTime<Utc>>,
    }
    Budget { id: Uuid, department_id: Uuid, fiscal_year: i32, allocated_cents: i64 }
    Expenditure {
        id: Uuid, department_id: Uuid, work_order_id: Option<Uuid>, category: ExpenseCategory,
        amount_cents: i64, description: String, incurred_on: NaiveDate, recorded_by: Uuid,
    }
    Notification {
        id: Uuid, kind: String, title: String, body: String, request_id: Option<Uuid>,
        read_at: Option<DateTime<Utc>>, created_at: DateTime<Utc>,
    }
    DepartmentUpdate {
        id: Uuid, department_id: Uuid, title: String, body: String, published_by: Uuid,
        created_at: DateTime<Utc>,
    }
    AuditEntry {
        id: i64, actor_id: Option<Uuid>, action: String, entity_type: String, entity_id: Option<Uuid>,
        #[schema(value_type = Object)] details: Value, created_at: DateTime<Utc>,
    }
}

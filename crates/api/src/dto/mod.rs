//! Request bodies, query strings and composite responses.
use crate::{models::*, pagination::ListSpec};
use chrono::{DateTime, NaiveDate, Utc};
use civicflow_core::{sla::SlaState, *};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::{Validate, ValidationError};

/// Lets one custom validator cover `String` and `Option<String>`. The derive
/// cannot see through the `Option` once the type passes through `bodies!`.
pub trait Text {
    fn text(&self) -> Option<&str>;
}

impl Text for String {
    fn text(&self) -> Option<&str> {
        Some(self)
    }
}

impl Text for Option<String> {
    fn text(&self) -> Option<&str> {
        self.as_deref()
    }
}

pub fn not_blank<T: Text>(value: &T) -> Result<(), ValidationError> {
    match value.text() {
        Some(v) if v.trim().is_empty() => Err(ValidationError::new("blank")),
        _ => Ok(()),
    }
}

fn code_format<T: Text>(value: &T) -> Result<(), ValidationError> {
    let ok = value.text().is_none_or(|v| {
        (2..=20).contains(&v.len()) && v.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-')
    });
    if ok {
        Ok(())
    } else {
        Err(ValidationError::new("code_format"))
    }
}

/// Request body: deserialisable, validated, documented; unknown fields rejected.
macro_rules! bodies {
    ($($(#[$meta:meta])* $name:ident { $($(#[$fmeta:meta])* $field:ident : $ty:ty),* $(,)? })+) => {$(
        $(#[$meta])*
        #[derive(Debug, Serialize, Deserialize, Validate, utoipa::ToSchema)]
        #[serde(deny_unknown_fields)]
        pub struct $name { $($(#[$fmeta])* pub $field: $ty),* }
    )+};
}

/// Query string for a list endpoint: paging and sorting plus its filters.
macro_rules! list_queries {
    ($($name:ident { $($(#[$fmeta:meta])* $field:ident : $ty:ty),* $(,)? })+) => {$(
        #[derive(Debug, Deserialize, Validate, utoipa::IntoParams)]
        #[into_params(parameter_in = Query)]
        pub struct $name {
            pub page: Option<u32>,
            /// 1 to 100, default 20.
            pub per_page: Option<u32>,
            pub sort: Option<String>,
            /// `asc` or `desc` (default).
            pub order: Option<String>,
            $($(#[$fmeta])* pub $field: $ty),*
        }
        impl $name {
            pub fn spec(&self) -> ListSpec<'_> {
                ListSpec { page: self.page, per_page: self.per_page, sort: self.sort.as_deref(), order: self.order.as_deref() }
            }
        }
    )+};
}

list_queries! {
    PageQuery {}
    UserQuery { role: Option<Role>, status: Option<AccountStatus>, department_id: Option<Uuid>, q: Option<String> }
    RequestQuery {
        status: Option<RequestStatus>, priority: Option<Priority>, severity: Option<Severity>,
        category_id: Option<Uuid>, department_id: Option<Uuid>,
        /// Case-insensitive text search over reference, title and address.
        q: Option<String>,
        /// Unsettled and past the resolution deadline.
        overdue: Option<bool>,
        min_lat: Option<f64>, max_lat: Option<f64>, min_lng: Option<f64>, max_lng: Option<f64>,
        /// With `near_lng` and `radius_m`: only requests within the radius.
        near_lat: Option<f64>, near_lng: Option<f64>, radius_m: Option<f64>,
    }
    WorkOrderQuery { status: Option<WorkOrderStatus>, department_id: Option<Uuid>, q: Option<String> }
    StaffQuery { role: Option<Role>, department_id: Option<Uuid>, skill: Option<String> }
    AssignmentQuery { user_id: Option<Uuid>, work_order_id: Option<Uuid>, from: Option<DateTime<Utc>>, to: Option<DateTime<Utc>> }
    EquipmentQuery { status: Option<EquipmentStatus>, department_id: Option<Uuid> }
    InspectionQuery { status: Option<InspectionStatus>, work_order_id: Option<Uuid> }
    ExpenditureQuery { department_id: Option<Uuid>, work_order_id: Option<Uuid>, category: Option<ExpenseCategory>, fiscal_year: Option<i32> }
    NotificationQuery { unread: Option<bool> }
    AuditQuery { entity_type: Option<String>, entity_id: Option<Uuid>, actor_id: Option<Uuid>, action: Option<String> }
}

#[derive(Debug, Deserialize, Validate, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PeriodQuery {
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub fiscal_year: Option<i32>,
}

bodies! {
    // ---- authentication and users
    RegisterRequest {
        #[validate(custom(function = code_format))] municipality_code: String,
        #[validate(email, length(max = 254))] email: String,
        #[validate(length(min = 10, max = 128))] password: String,
        #[validate(length(max = 120), custom(function = not_blank))] full_name: String,
        #[validate(length(max = 30))] phone: Option<String>,
    }
    LoginRequest {
        #[validate(length(min = 1, max = 254))] email: String,
        #[validate(length(min = 1, max = 128))] password: String,
    }
    UpdateProfileRequest {
        #[validate(length(max = 120), custom(function = not_blank))] full_name: Option<String>,
        #[validate(length(max = 30))] phone: Option<String>,
        #[validate(length(max = 250))] address: Option<String>,
    }
    ChangePasswordRequest {
        #[validate(length(min = 1, max = 128))] current_password: String,
        #[validate(length(min = 10, max = 128))] new_password: String,
    }
    CreateUserRequest {
        #[validate(email, length(max = 254))] email: String,
        #[validate(length(min = 10, max = 128))] password: String,
        #[validate(length(max = 120), custom(function = not_blank))] full_name: String,
        role: Role,
        department_id: Option<Uuid>,
    }
    /// `department_id` is replaced whenever `role` or `department_id` is supplied.
    UpdateUserRequest {
        role: Option<Role>,
        department_id: Option<Uuid>,
        status: Option<AccountStatus>,
        #[validate(length(max = 120), custom(function = not_blank))] full_name: Option<String>,
    }
    // ---- administration
    CreateMunicipalityRequest {
        #[validate(custom(function = code_format))] code: String,
        #[validate(length(max = 120), custom(function = not_blank))] name: String,
        #[validate(length(max = 120))] region: Option<String>,
        #[validate(length(max = 60))] timezone: Option<String>,
        #[validate(email)] contact_email: String,
    }
    UpdateMunicipalityRequest {
        #[validate(length(max = 120), custom(function = not_blank))] name: Option<String>,
        #[validate(email)] contact_email: Option<String>,
        #[validate(range(min = 10, max = 5000))] duplicate_radius_m: Option<i32>,
        #[validate(range(min = 1, max = 365))] duplicate_window_days: Option<i32>,
        auto_escalation: Option<bool>,
    }
    CreateDepartmentRequest {
        #[validate(custom(function = code_format))] code: String,
        #[validate(length(max = 120), custom(function = not_blank))] name: String,
        #[validate(length(max = 500))] description: Option<String>,
    }
    UpdateDepartmentRequest {
        #[validate(length(max = 120), custom(function = not_blank))] name: Option<String>,
        #[validate(length(max = 500))] description: Option<String>,
        active: Option<bool>,
    }
    CreateCategoryRequest {
        department_id: Uuid,
        #[validate(custom(function = code_format))] code: String,
        #[validate(length(max = 120), custom(function = not_blank))] name: String,
        default_priority: Priority,
        #[validate(range(min = 1, max = 8760))] sla_response_hours: i32,
        #[validate(range(min = 1, max = 8760))] sla_resolution_hours: i32,
    }
    UpdateCategoryRequest {
        department_id: Option<Uuid>,
        #[validate(length(max = 120), custom(function = not_blank))] name: Option<String>,
        default_priority: Option<Priority>,
        #[validate(range(min = 1, max = 8760))] sla_response_hours: Option<i32>,
        #[validate(range(min = 1, max = 8760))] sla_resolution_hours: Option<i32>,
        active: Option<bool>,
    }
    CreateCoverageAreaRequest {
        department_id: Uuid,
        #[validate(length(max = 120), custom(function = not_blank))] name: String,
        #[validate(range(min = -90.0, max = 90.0))] min_lat: f64,
        #[validate(range(min = -90.0, max = 90.0))] max_lat: f64,
        #[validate(range(min = -180.0, max = 180.0))] min_lng: f64,
        #[validate(range(min = -180.0, max = 180.0))] max_lng: f64,
    }
    // ---- service requests
    CreateServiceRequest {
        category_id: Uuid,
        #[validate(length(max = 150), custom(function = not_blank))] title: String,
        #[validate(length(max = 4000), custom(function = not_blank))] description: String,
        #[validate(length(max = 300), custom(function = not_blank))] address: String,
        #[validate(range(min = -90.0, max = 90.0))] latitude: Option<f64>,
        #[validate(range(min = -180.0, max = 180.0))] longitude: Option<f64>,
        severity: Option<Severity>,
    }
    UpdateServiceRequest {
        version: i32,
        #[validate(length(max = 150), custom(function = not_blank))] title: Option<String>,
        #[validate(length(max = 4000), custom(function = not_blank))] description: Option<String>,
        #[validate(length(max = 300), custom(function = not_blank))] address: Option<String>,
        #[validate(range(min = -90.0, max = 90.0))] latitude: Option<f64>,
        #[validate(range(min = -180.0, max = 180.0))] longitude: Option<f64>,
    }
    TriageRequest {
        version: i32,
        category_id: Option<Uuid>,
        department_id: Option<Uuid>,
        priority: Option<Priority>,
        severity: Option<Severity>,
    }
    ChangeRequestStatus {
        version: i32,
        status: RequestStatus,
        /// Required for `rejected` and `info_requested`; shown to the citizen.
        #[validate(length(max = 1000))] note: Option<String>,
        /// Required for `duplicate`.
        duplicate_of: Option<Uuid>,
    }
    VersionedRequest { version: i32 }
    CreateCommentRequest {
        #[validate(length(max = 2000), custom(function = not_blank))] body: String,
        /// Staff-only note; ignored visibility is never granted to citizens.
        internal: Option<bool>,
    }
    CreateAttachmentRequest {
        #[validate(length(max = 200), custom(function = not_blank))] file_name: String,
        content_type: String,
        #[validate(range(min = 1, max = 26_214_400))] size_bytes: i64,
        #[validate(length(max = 300), custom(function = not_blank))] storage_key: String,
    }
    LinkRequestsRequest { related_request_id: Uuid, link_type: LinkType }
    /// `confirmed: false` reopens the request for review.
    ResolutionRequest {
        confirmed: bool,
        #[validate(range(min = 1, max = 5))] rating: Option<i32>,
        #[validate(length(max = 1000))] comment: Option<String>,
    }
    // ---- work orders
    CreateWorkOrderRequest {
        department_id: Uuid,
        #[validate(length(max = 150), custom(function = not_blank))] title: String,
        #[validate(length(max = 4000), custom(function = not_blank))] scope: String,
        priority: Priority,
        #[validate(range(min = 0))] estimated_cost_cents: Option<i64>,
        planned_start: Option<DateTime<Utc>>,
        planned_end: Option<DateTime<Utc>>,
        /// Defaults to true.
        requires_inspection: Option<bool>,
        /// Approved requests of the same department.
        #[validate(length(max = 50))] request_ids: Vec<Uuid>,
    }
    UpdateWorkOrderRequest {
        version: i32,
        #[validate(length(max = 150), custom(function = not_blank))] title: Option<String>,
        #[validate(length(max = 4000), custom(function = not_blank))] scope: Option<String>,
        priority: Option<Priority>,
        #[validate(range(min = 0))] estimated_cost_cents: Option<i64>,
        planned_start: Option<DateTime<Utc>>,
        planned_end: Option<DateTime<Utc>>,
    }
    /// Allowed targets: `scheduled`, `in_progress`, `on_hold`, `cancelled`.
    ChangeWorkOrderStatus { version: i32, status: WorkOrderStatus }
    LinkWorkOrderRequests { #[validate(length(min = 1, max = 50))] request_ids: Vec<Uuid> }
    CreateTaskRequest {
        #[validate(length(max = 150), custom(function = not_blank))] title: String,
        #[validate(length(max = 2000))] description: Option<String>,
        assigned_user_id: Option<Uuid>,
        #[validate(range(min = 0, max = 100_000))] estimated_minutes: Option<i32>,
    }
    /// Field workers may change only `status`, `progress_percent`, `minutes_worked` and `note`
    /// on tasks assigned to them.
    UpdateTaskRequest {
        status: Option<TaskStatus>,
        #[validate(range(min = 0, max = 100))] progress_percent: Option<i32>,
        /// Added to the task's actual time and charged as labour.
        #[validate(range(min = 1, max = 1440))] minutes_worked: Option<i32>,
        assigned_user_id: Option<Uuid>,
        #[validate(length(max = 2000))] note: Option<String>,
    }
    CreateProgressRequest {
        #[validate(length(max = 2000), custom(function = not_blank))] note: String,
        task_id: Option<Uuid>,
    }
    ReworkRequest {
        version: i32,
        #[validate(length(max = 2000), custom(function = not_blank))] reason: String,
    }
    SubmitCompletionRequest {
        version: i32,
        #[validate(length(max = 4000), custom(function = not_blank))] completion_notes: String,
    }
    // ---- workforce
    UpsertStaffProfileRequest {
        #[validate(length(max = 120))] job_title: String,
        #[validate(range(min = 0, max = 10_000_000))] hourly_rate_cents: i64,
        #[validate(range(min = 1, max = 84))] weekly_capacity_hours: i32,
        #[validate(length(max = 30))] skills: Vec<String>,
    }
    ShiftInput {
        #[validate(range(min = 1, max = 7))] weekday: i16,
        /// `HH:MM:SS`, in the municipality's local time.
        #[schema(value_type = String)] start_time: chrono::NaiveTime,
        #[schema(value_type = String)] end_time: chrono::NaiveTime,
    }
    SetShiftsRequest { #[validate(length(max = 7), nested)] shifts: Vec<ShiftInput> }
    CreateTimeOffRequest {
        starts_at: DateTime<Utc>,
        ends_at: DateTime<Utc>,
        #[validate(length(max = 300), custom(function = not_blank))] reason: String,
    }
    CreateCrewRequest {
        department_id: Uuid,
        #[validate(length(max = 80), custom(function = not_blank))] name: String,
    }
    SetCrewMembersRequest {
        #[validate(length(max = 30))] member_ids: Vec<Uuid>,
        lead_user_id: Option<Uuid>,
    }
    /// Exactly one of `crew_id` and `user_id`.
    CreateAssignmentRequest {
        crew_id: Option<Uuid>,
        user_id: Option<Uuid>,
        starts_at: DateTime<Utc>,
        ends_at: DateTime<Utc>,
    }
    // ---- equipment and materials
    CreateEquipmentRequest {
        department_id: Uuid,
        #[validate(length(max = 40), custom(function = not_blank))] asset_tag: String,
        #[validate(length(max = 120), custom(function = not_blank))] name: String,
        #[validate(length(max = 60), custom(function = not_blank))] kind: String,
    }
    UpdateEquipmentRequest {
        #[validate(length(max = 120), custom(function = not_blank))] name: Option<String>,
        status: Option<EquipmentStatus>,
    }
    CreateMaintenanceRequest {
        performed_on: NaiveDate,
        #[validate(length(max = 1000), custom(function = not_blank))] description: String,
        #[validate(range(min = 0, max = 1_000_000_000))] cost_cents: i64,
    }
    CreateBookingRequest { equipment_id: Uuid, starts_at: DateTime<Utc>, ends_at: DateTime<Utc> }
    CreateMaterialRequest {
        #[validate(length(max = 40), custom(function = not_blank))] sku: String,
        #[validate(length(max = 120), custom(function = not_blank))] name: String,
        #[validate(length(max = 20), custom(function = not_blank))] unit: String,
        #[validate(range(min = 0, max = 1_000_000_000))] unit_cost_cents: i64,
        #[validate(range(min = 0, max = 1_000_000_000))] stock_quantity: i64,
    }
    UpdateMaterialRequest {
        #[validate(range(min = 0, max = 1_000_000_000))] unit_cost_cents: Option<i64>,
        /// Added to current stock.
        #[validate(range(min = 1, max = 1_000_000_000))] restock_quantity: Option<i64>,
    }
    RequirementInput {
        material_id: Uuid,
        #[validate(range(min = 1, max = 1_000_000))] estimated_quantity: i64,
    }
    SetRequirementsRequest { #[validate(length(max = 100), nested)] items: Vec<RequirementInput> }
    RecordUsageRequest {
        material_id: Uuid,
        #[validate(range(min = 1, max = 1_000_000))] quantity: i64,
    }
    // ---- inspections
    ChecklistInput {
        #[validate(length(max = 200), custom(function = not_blank))] label: String,
        required: bool,
    }
    ScheduleInspectionRequest {
        inspector_id: Uuid,
        scheduled_at: DateTime<Utc>,
        #[validate(length(min = 1, max = 50), nested)] items: Vec<ChecklistInput>,
    }
    ItemResultInput {
        item_id: Uuid,
        result: ItemResult,
        #[validate(length(max = 1000))] note: Option<String>,
    }
    DefectInput {
        #[validate(length(max = 1000), custom(function = not_blank))] description: String,
        severity: Severity,
    }
    /// The inspection fails if any item fails or any defect is reported.
    InspectionResultRequest {
        #[validate(length(max = 2000), custom(function = not_blank))] summary: String,
        #[validate(length(max = 50), nested)] items: Vec<ItemResultInput>,
        #[validate(length(max = 50), nested)] defects: Vec<DefectInput>,
    }
    // ---- communication and finance
    CreateDepartmentUpdateRequest {
        department_id: Uuid,
        #[validate(length(max = 150), custom(function = not_blank))] title: String,
        #[validate(length(max = 4000), custom(function = not_blank))] body: String,
    }
    UpsertBudgetRequest {
        department_id: Uuid,
        #[validate(range(min = 2000, max = 2100))] fiscal_year: i32,
        #[validate(range(min = 0))] allocated_cents: i64,
    }
    CreateExpenditureRequest {
        department_id: Uuid,
        work_order_id: Option<Uuid>,
        category: ExpenseCategory,
        #[validate(range(min = 1, max = 100_000_000_000_i64))] amount_cents: i64,
        #[validate(length(max = 500), custom(function = not_blank))] description: String,
        incurred_on: Option<NaiveDate>,
    }
}

// ---- composite responses

#[derive(Serialize, utoipa::ToSchema)]
pub struct AuthResponse {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
    pub user: User,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct MeResponse {
    pub user: User,
    pub permissions: Vec<Permission>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct RolePermissions {
    pub role: Role,
    pub permissions: Vec<Permission>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct RequestDetail {
    #[serde(flatten)]
    pub request: ServiceRequest,
    pub response_sla: SlaState,
    pub resolution_sla: SlaState,
    pub work_order_id: Option<Uuid>,
    pub feedback: Option<Feedback>,
    /// Filled on creation: open requests that may describe the same problem.
    pub possible_duplicates: Vec<DuplicateCandidate>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct WorkOrderDetail {
    #[serde(flatten)]
    pub work_order: WorkOrder,
    pub requests: Vec<LinkedRequest>,
    pub tasks: Vec<Task>,
    pub assignments: Vec<Assignment>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct StaffDetail {
    #[serde(flatten)]
    pub staff: StaffMember,
    pub shifts: Vec<Shift>,
    pub upcoming_time_off: Vec<TimeOff>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct InspectionDetail {
    #[serde(flatten)]
    pub inspection: Inspection,
    pub items: Vec<InspectionItem>,
    pub defects: Vec<Defect>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct CostSummary {
    pub estimated_cost_cents: i64,
    pub planned_material_cost_cents: i64,
    pub actual_material_cost_cents: i64,
    pub actual_labor_cost_cents: i64,
    pub actual_other_cost_cents: i64,
    pub actual_total_cents: i64,
    /// Actual minus estimate; positive means over budget.
    pub variance_cents: i64,
    pub materials: Vec<ResourceLine>,
}

#[derive(Serialize, sqlx::FromRow, utoipa::ToSchema)]
pub struct BudgetLine {
    pub department_id: Uuid,
    pub department_name: String,
    pub fiscal_year: i32,
    pub allocated_cents: i64,
    pub spent_cents: i64,
    /// Estimated cost of work orders that are not yet completed or cancelled.
    pub committed_cents: i64,
    #[sqlx(default)]
    pub remaining_cents: i64,
    #[sqlx(default)]
    pub utilization_percent: Option<f64>,
}

#[derive(Serialize, sqlx::FromRow, utoipa::ToSchema)]
pub struct CountRow {
    pub key: String,
    pub label: String,
    pub count: i64,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct RequestBreakdown {
    pub total: i64,
    pub by_status: Vec<CountRow>,
    pub by_category: Vec<CountRow>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct PerformanceStats {
    pub resolved_count: i64,
    pub average_resolution_hours: Option<f64>,
    pub open_overdue_count: i64,
    pub resolved_within_sla: i64,
    pub resolution_sla_compliance_percent: Option<f64>,
}

#[derive(Serialize, sqlx::FromRow, utoipa::ToSchema)]
pub struct DepartmentLoad {
    pub department_id: Uuid,
    pub department_name: String,
    pub open_requests: i64,
    pub overdue_requests: i64,
    pub open_work_orders: i64,
    pub active_field_workers: i64,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct WorkOrderStats {
    pub total: i64,
    pub completed: i64,
    pub cancelled: i64,
    /// Completed as a share of work orders that were not cancelled.
    pub completion_rate_percent: Option<f64>,
    pub by_status: Vec<CountRow>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct SatisfactionStats {
    pub responses: i64,
    pub average_rating: Option<f64>,
    pub by_rating: Vec<CountRow>,
}

#[derive(Serialize, sqlx::FromRow, utoipa::ToSchema)]
pub struct GeoCell {
    /// Cell centre, rounded to two decimal places (about 1 km).
    pub latitude: f64,
    pub longitude: f64,
    pub total: i64,
    pub open: i64,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct HealthResponse {
    pub status: &'static str,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct CountResponse {
    pub count: u64,
}

# CivicFlow API reference

Generated from `docs/openapi.json` (also served at `/api-docs/openapi.json`, with Swagger UI at `/docs`). Base path: `/api/v1`.

## Conventions

- Auth: `Authorization: Bearer <access_token>` on everything except health, register, login and the public municipality list.
- Platform administrators select a tenant with `X-Municipality-Id: <uuid>`.
- Lists marked `Paged<T>` return `{ data: T[], pagination: { page, per_page, total, total_pages } }`; `per_page` is 1-100 (default 20).
- Money is integer cents. Timestamps are RFC 3339 UTC.
- Unknown JSON fields are rejected.
- Updates that carry `version` return `409 stale_version` if the record changed; reload and retry.
- Errors: `{ "error": { "code", "message", "details"? } }`. 400 bad_request, 401 unauthorized, 403 forbidden, 404 not_found (also for records outside your scope), 409 (specific code), 422 validation_failed, 429 too_many_requests, 500 internal_error.
- `POST /requests` accepts an `Idempotency-Key` header: a replay returns the original with 200 instead of 201.

## Endpoints

The permission column is the role permission checked by the backend (matrix in HANDOFF.md). Record scope (municipality, department, ownership, assignment) applies on top. `signed in` means any authenticated user, filtered by scope.

### administration

| Method and path | Permission | Query | Request body | Success |
|---|---|---|---|---|
| `GET /categories` | signed in |  |  | 200 Category[] |
| `POST /categories` | manage_departments |  | CreateCategoryRequest | 201 Category |
| `PATCH /categories/{id}` | manage_departments |  | UpdateCategoryRequest | 200 Category |
| `GET /coverage-areas` | signed in |  |  | 200 CoverageArea[] |
| `POST /coverage-areas` | manage_departments |  | CreateCoverageAreaRequest | 201 CoverageArea |
| `DELETE /coverage-areas/{id}` | manage_departments |  |  | 204 |
| `GET /departments` | signed in |  |  | 200 Department[] |
| `POST /departments` | manage_departments |  | CreateDepartmentRequest | 201 Department |
| `PATCH /departments/{id}` | manage_departments |  | UpdateDepartmentRequest | 200 Department |
| `GET /municipalities` | manage_municipalities |  |  | 200 Municipality[] |
| `POST /municipalities` | manage_municipalities |  | CreateMunicipalityRequest | 201 Municipality |
| `GET /municipality` | signed in |  |  | 200 Municipality |
| `PATCH /municipality` | manage_admin_settings |  | UpdateMunicipalityRequest | 200 Municipality |

### analytics

| Method and path | Permission | Query | Request body | Success |
|---|---|---|---|---|
| `GET /analytics/departments` | view_analytics | from, to, fiscal_year |  | 200 DepartmentLoad[] |
| `GET /analytics/geography` | view_analytics | from, to, fiscal_year |  | 200 GeoCell[] |
| `GET /analytics/performance` | view_analytics | from, to, fiscal_year |  | 200 PerformanceStats |
| `GET /analytics/requests` | view_analytics | from, to, fiscal_year |  | 200 RequestBreakdown |
| `GET /analytics/satisfaction` | view_analytics | from, to, fiscal_year |  | 200 SatisfactionStats |
| `GET /analytics/work-orders` | view_analytics | from, to, fiscal_year |  | 200 WorkOrderStats |

### audit

| Method and path | Permission | Query | Request body | Success |
|---|---|---|---|---|
| `GET /audit-logs` | view_audit | page, per_page, sort, order, entity_type, entity_id, actor_id, action |  | 200 Paged<AuditEntry> |

### auth

| Method and path | Permission | Query | Request body | Success |
|---|---|---|---|---|
| `POST /auth/change-password` | signed in |  | ChangePasswordRequest | 200 AuthResponse |
| `POST /auth/login` | public |  | LoginRequest | 200 AuthResponse |
| `GET /auth/me` | signed in |  |  | 200 MeResponse |
| `PATCH /auth/me` | signed in |  | UpdateProfileRequest | 200 User |
| `POST /auth/register` | public |  | RegisterRequest | 201 AuthResponse |
| `GET /public/municipalities` | public |  |  | 200 PublicMunicipality[] |
| `GET /roles` | signed in |  |  | 200 RolePermissions[] |

### communication

| Method and path | Permission | Query | Request body | Success |
|---|---|---|---|---|
| `GET /department-updates` | signed in | page, per_page, sort, order |  | 200 Paged<DepartmentUpdate> |
| `POST /department-updates` | publish_updates |  | CreateDepartmentUpdateRequest | 201 DepartmentUpdate |
| `GET /notifications` | signed in | page, per_page, sort, order, unread |  | 200 Paged<Notification> |
| `POST /notifications/read-all` | signed in |  |  | 200 CountResponse |
| `POST /notifications/{id}/read` | signed in |  |  | 200 CountResponse |

### finance

| Method and path | Permission | Query | Request body | Success |
|---|---|---|---|---|
| `GET /budgets` | view_finance | from, to, fiscal_year |  | 200 BudgetLine[] |
| `PUT /budgets` | manage_budgets |  | UpsertBudgetRequest | 200 Budget |
| `GET /expenditures` | view_finance | page, per_page, sort, order, department_id, work_order_id, category, fiscal_year |  | 200 Paged<Expenditure> |
| `POST /expenditures` | record_expenditure |  | CreateExpenditureRequest | 201 Expenditure |
| `GET /work-orders/{id}/costs` | view_finance |  |  | 200 CostSummary |

### health

| Method and path | Permission | Query | Request body | Success |
|---|---|---|---|---|
| `GET /health/live` | public |  |  | 200 HealthResponse |
| `GET /health/ready` | public |  |  | 200 HealthResponse |

### inspections

| Method and path | Permission | Query | Request body | Success |
|---|---|---|---|---|
| `GET /inspections` | view_inspections | page, per_page, sort, order, status, work_order_id |  | 200 Paged<Inspection> |
| `GET /inspections/{id}` | view_inspections |  |  | 200 InspectionDetail |
| `POST /inspections/{id}/cancel` | schedule_inspections |  |  | 200 InspectionDetail |
| `POST /inspections/{id}/results` | perform_inspections |  | InspectionResultRequest | 200 InspectionDetail |
| `GET /work-orders/{id}/defects` | view_work_orders |  |  | 200 Defect[] |
| `POST /work-orders/{id}/inspections` | schedule_inspections |  | ScheduleInspectionRequest | 201 InspectionDetail |

### requests

| Method and path | Permission | Query | Request body | Success |
|---|---|---|---|---|
| `GET /requests` | view_requests | page, per_page, sort, order, status, priority, severity, category_id, department_id, q, overdue, min_lat, max_lat, min_lng, max_lng, near_lat, near_lng, radius_m |  | 200 Paged<ServiceRequest> |
| `POST /requests` | create_request |  | CreateServiceRequest | 200 RequestDetail; 201 RequestDetail |
| `GET /requests/{id}` | view_requests |  |  | 200 RequestDetail |
| `PATCH /requests/{id}` | citizen (own request) |  | UpdateServiceRequest | 200 RequestDetail |
| `GET /requests/{id}/attachments` | view_requests |  |  | 200 Attachment[] |
| `POST /requests/{id}/attachments` | comment_requests |  | CreateAttachmentRequest | 201 Attachment |
| `POST /requests/{id}/cancel` | citizen (own request) |  | VersionedRequest | 200 RequestDetail |
| `GET /requests/{id}/comments` | view_requests |  |  | 200 Comment[] |
| `POST /requests/{id}/comments` | comment_requests |  | CreateCommentRequest | 201 Comment |
| `GET /requests/{id}/history` | view_requests |  |  | 200 StatusChange[] |
| `POST /requests/{id}/resolution` | submit_feedback |  | ResolutionRequest | 200 RequestDetail |

### resources

| Method and path | Permission | Query | Request body | Success |
|---|---|---|---|---|
| `GET /equipment` | view_resources | page, per_page, sort, order, status, department_id |  | 200 Paged<Equipment> |
| `POST /equipment` | manage_resources |  | CreateEquipmentRequest | 201 Equipment |
| `PATCH /equipment/{id}` | manage_resources |  | UpdateEquipmentRequest | 200 Equipment |
| `GET /equipment/{id}/bookings` | view_resources |  |  | 200 Booking[] |
| `GET /equipment/{id}/maintenance` | view_resources |  |  | 200 Maintenance[] |
| `POST /equipment/{id}/maintenance` | manage_resources |  | CreateMaintenanceRequest | 201 Maintenance |
| `GET /materials` | view_resources | page, per_page, sort, order |  | 200 Paged<Material> |
| `POST /materials` | manage_resources |  | CreateMaterialRequest | 201 Material |
| `PATCH /materials/{id}` | manage_resources |  | UpdateMaterialRequest | 200 Material |
| `POST /work-orders/{id}/equipment-bookings` | manage_work_orders |  | CreateBookingRequest | 201 Booking |
| `POST /work-orders/{id}/material-usage` | record_usage |  | RecordUsageRequest | 201 ResourceLine[] |
| `GET /work-orders/{id}/materials` | view_resources |  |  | 200 ResourceLine[] |
| `PUT /work-orders/{id}/materials` | manage_work_orders |  | SetRequirementsRequest | 200 ResourceLine[] |

### triage

| Method and path | Permission | Query | Request body | Success |
|---|---|---|---|---|
| `POST /requests/escalate-overdue` | manage_admin_settings |  |  | 200 CountResponse |
| `GET /requests/{id}/duplicates` | view_requests + triage_requests |  |  | 200 DuplicateCandidate[] |
| `GET /requests/{id}/links` | view_requests + triage_requests |  |  | 200 RequestLink[] |
| `POST /requests/{id}/links` | triage_requests |  | LinkRequestsRequest | 201 RequestLink |
| `POST /requests/{id}/status` | triage_requests |  | ChangeRequestStatus | 200 RequestDetail |
| `POST /requests/{id}/triage` | triage_requests |  | TriageRequest | 200 RequestDetail |

### users

| Method and path | Permission | Query | Request body | Success |
|---|---|---|---|---|
| `GET /users` | manage_users | page, per_page, sort, order, role, status, department_id, q |  | 200 Paged<User> |
| `POST /users` | manage_users |  | CreateUserRequest | 201 User |
| `GET /users/{id}` | manage_users |  |  | 200 User |
| `PATCH /users/{id}` | manage_users |  | UpdateUserRequest | 200 User |

### work orders

| Method and path | Permission | Query | Request body | Success |
|---|---|---|---|---|
| `PATCH /tasks/{id}` | update_progress |  | UpdateTaskRequest | 200 Task |
| `GET /work-orders` | view_work_orders | page, per_page, sort, order, status, department_id, q |  | 200 Paged<WorkOrder> |
| `POST /work-orders` | manage_work_orders |  | CreateWorkOrderRequest | 201 WorkOrderDetail |
| `GET /work-orders/{id}` | view_work_orders |  |  | 200 WorkOrderDetail |
| `PATCH /work-orders/{id}` | manage_work_orders |  | UpdateWorkOrderRequest | 200 WorkOrderDetail |
| `POST /work-orders/{id}/approve` | approve_completion |  | VersionedRequest | 200 WorkOrderDetail |
| `GET /work-orders/{id}/history` | view_work_orders + (manage_work_orders or view_audit) |  |  | 200 AuditEntry[] |
| `GET /work-orders/{id}/progress` | view_work_orders |  |  | 200 Progress[] |
| `POST /work-orders/{id}/progress` | update_progress |  | CreateProgressRequest | 201 Progress |
| `POST /work-orders/{id}/requests` | manage_work_orders |  | LinkWorkOrderRequests | 200 WorkOrderDetail |
| `POST /work-orders/{id}/rework` | approve_completion |  | ReworkRequest | 200 WorkOrderDetail |
| `POST /work-orders/{id}/status` | manage_work_orders (scheduled, cancelled) / update_progress (in_progress, on_hold) |  | ChangeWorkOrderStatus | 200 WorkOrderDetail |
| `POST /work-orders/{id}/submit-completion` | update_progress |  | SubmitCompletionRequest | 200 WorkOrderDetail |
| `POST /work-orders/{id}/tasks` | manage_work_orders |  | CreateTaskRequest | 201 Task |

### workforce

| Method and path | Permission | Query | Request body | Success |
|---|---|---|---|---|
| `GET /assignments` | view_work_orders | page, per_page, sort, order, user_id, work_order_id, from, to |  | 200 Paged<Assignment> |
| `POST /assignments/{id}/cancel` | manage_workforce |  |  | 200 Assignment |
| `GET /crews` | view_staff |  |  | 200 Crew[] |
| `POST /crews` | manage_workforce |  | CreateCrewRequest | 201 Crew |
| `PUT /crews/{id}/members` | manage_workforce |  | SetCrewMembersRequest | 200 Crew |
| `GET /staff` | view_staff (pay rate needs view_finance) | page, per_page, sort, order, role, department_id, skill |  | 200 Paged<StaffMember> |
| `GET /staff/{id}` | own record, or view_staff (pay rate needs view_finance) |  |  | 200 StaffDetail |
| `PUT /staff/{id}/profile` | manage_workforce |  | UpsertStaffProfileRequest | 200 StaffMember |
| `PUT /staff/{id}/shifts` | manage_workforce |  | SetShiftsRequest | 200 Shift[] |
| `POST /staff/{id}/time-off` | manage_workforce |  | CreateTimeOffRequest | 201 TimeOff |
| `POST /work-orders/{id}/assignments` | manage_workforce |  | CreateAssignmentRequest | 201 Assignment |
| `GET /workload` | view_staff |  |  | 200 Workload[] |

## Schemas

`?` after a name means the field may be omitted; `?` after a type means it may be null.

- **AccountStatus**: `Active` \| `Suspended` \| `Deactivated`
- **Assignment**: `{ crew_id?: uuid?, ends_at: date-time, id: uuid, member_ids: uuid[], starts_at: date-time, status: string, user_id?: uuid?, work_order_id: uuid }`
- **Attachment**: `{ content_type: string, created_at: date-time, file_name: string, id: uuid, request_id: uuid, size_bytes: integer, storage_key: string, uploaded_by: uuid }`
- **AuditEntry**: `{ action: string, actor_id?: uuid?, created_at: date-time, details: object, entity_id?: uuid?, entity_type: string, id: integer }`
- **AuthResponse**: `{ access_token: string, expires_in: integer, token_type: string, user: User }`
- **Booking**: `{ ends_at: date-time, equipment_id: uuid, id: uuid, starts_at: date-time, work_order_id: uuid }`
- **Budget**: `{ allocated_cents: integer, department_id: uuid, fiscal_year: integer, id: uuid }`
- **BudgetLine**: `{ allocated_cents: integer, committed_cents: integer, department_id: uuid, department_name: string, fiscal_year: integer, remaining_cents: integer, spent_cents: integer, utilization_percent?: number? }`
- **Category**: `{ active: boolean, code: string, default_priority: Priority, department_id: uuid, id: uuid, municipality_id: uuid, name: string, sla_resolution_hours: integer, sla_response_hours: integer }`
- **ChangePasswordRequest**: `{ current_password: string, new_password: string }`
- **ChangeRequestStatus**: `{ duplicate_of?: uuid?, note?: string?, status: RequestStatus, version: integer }`
- **ChangeWorkOrderStatus**: `{ status: WorkOrderStatus, version: integer }`
- **ChecklistInput**: `{ label: string, required: boolean }`
- **Comment**: `{ author_id: uuid, author_name: string, author_role: Role, body: string, created_at: date-time, id: uuid, internal: boolean, request_id: uuid }`
- **CostSummary**: `{ actual_labor_cost_cents: integer, actual_material_cost_cents: integer, actual_other_cost_cents: integer, actual_total_cents: integer, estimated_cost_cents: integer, materials: ResourceLine[], planned_material_cost_cents: integer, variance_cents: integer }`
- **CountResponse**: `{ count: integer }`
- **CountRow**: `{ count: integer, key: string, label: string }`
- **CoverageArea**: `{ department_id: uuid, id: uuid, max_lat: number, max_lng: number, min_lat: number, min_lng: number, name: string }`
- **CreateAssignmentRequest**: `{ crew_id?: uuid?, ends_at: date-time, starts_at: date-time, user_id?: uuid? }`
- **CreateAttachmentRequest**: `{ content_type: string, file_name: string, size_bytes: integer, storage_key: string }`
- **CreateBookingRequest**: `{ ends_at: date-time, equipment_id: uuid, starts_at: date-time }`
- **CreateCategoryRequest**: `{ code: string, default_priority: Priority, department_id: uuid, name: string, sla_resolution_hours: integer, sla_response_hours: integer }`
- **CreateCommentRequest**: `{ body: string, internal?: boolean? }`
- **CreateCoverageAreaRequest**: `{ department_id: uuid, max_lat: number, max_lng: number, min_lat: number, min_lng: number, name: string }`
- **CreateCrewRequest**: `{ department_id: uuid, name: string }`
- **CreateDepartmentRequest**: `{ code: string, description?: string?, name: string }`
- **CreateDepartmentUpdateRequest**: `{ body: string, department_id: uuid, title: string }`
- **CreateEquipmentRequest**: `{ asset_tag: string, department_id: uuid, kind: string, name: string }`
- **CreateExpenditureRequest**: `{ amount_cents: integer, category: ExpenseCategory, department_id: uuid, description: string, incurred_on?: date?, work_order_id?: uuid? }`
- **CreateMaintenanceRequest**: `{ cost_cents: integer, description: string, performed_on: date }`
- **CreateMaterialRequest**: `{ name: string, sku: string, stock_quantity: integer, unit: string, unit_cost_cents: integer }`
- **CreateMunicipalityRequest**: `{ code: string, contact_email: string, name: string, region?: string?, timezone?: string? }`
- **CreateProgressRequest**: `{ note: string, task_id?: uuid? }`
- **CreateServiceRequest**: `{ address: string, category_id: uuid, description: string, latitude?: number?, longitude?: number?, severity?: Severity?, title: string }`
- **CreateTaskRequest**: `{ assigned_user_id?: uuid?, description?: string?, estimated_minutes?: integer?, title: string }`
- **CreateTimeOffRequest**: `{ ends_at: date-time, reason: string, starts_at: date-time }`
- **CreateUserRequest**: `{ department_id?: uuid?, email: string, full_name: string, password: string, role: Role }`
- **CreateWorkOrderRequest**: `{ department_id: uuid, estimated_cost_cents?: integer?, planned_end?: date-time?, planned_start?: date-time?, priority: Priority, request_ids: uuid[], requires_inspection?: boolean?, scope: string, title: string }`
- **Crew**: `{ active: boolean, department_id: uuid, id: uuid, lead_user_id?: uuid?, member_ids: uuid[], name: string }`
- **Defect**: `{ created_at: date-time, description: string, id: uuid, inspection_id: uuid, resolved_at?: date-time?, severity: Severity, status: string, work_order_id: uuid }`
- **DefectInput**: `{ description: string, severity: Severity }`
- **Department**: `{ active: boolean, code: string, description: string, id: uuid, municipality_id: uuid, name: string }`
- **DepartmentLoad**: `{ active_field_workers: integer, department_id: uuid, department_name: string, open_requests: integer, open_work_orders: integer, overdue_requests: integer }`
- **DepartmentUpdate**: `{ body: string, created_at: date-time, department_id: uuid, id: uuid, published_by: uuid, title: string }`
- **DuplicateCandidate**: `{ address: string, created_at: date-time, distance_m?: number?, id: uuid, reference: string, similarity: number, status: RequestStatus, title: string }`
- **Equipment**: `{ asset_tag: string, department_id: uuid, id: uuid, kind: string, name: string, status: EquipmentStatus }`
- **EquipmentStatus**: `Available` \| `Maintenance` \| `Retired`
- **ErrorBody**: `{ error: ErrorDetail }`
- **ErrorDetail**: `{ code: string, details?: any, message: string }`
- **Expenditure**: `{ amount_cents: integer, category: ExpenseCategory, department_id: uuid, description: string, id: uuid, incurred_on: date, recorded_by: uuid, work_order_id?: uuid? }`
- **ExpenseCategory**: `Material` \| `Labor` \| `Equipment` \| `Contractor` \| `Other`
- **Feedback**: `{ comment?: string?, created_at: date-time, rating: integer, request_id: uuid }`
- **GeoCell**: `{ latitude: number, longitude: number, open: integer, total: integer }`
- **HealthResponse**: `{ status: string }`
- **Inspection**: `{ completed_at?: date-time?, id: uuid, inspector_id: uuid, scheduled_at: date-time, status: InspectionStatus, summary?: string?, work_order_id: uuid }`
- **InspectionDetail**: `{ ...Inspection, defects: Defect[], items: InspectionItem[] }`
- **InspectionItem**: `{ id: uuid, label: string, note?: string?, position: integer, required: boolean, result: ItemResult }`
- **InspectionResultRequest**: `{ defects: DefectInput[], items: ItemResultInput[], summary: string }`
- **InspectionStatus**: `Scheduled` \| `Passed` \| `Failed` \| `Cancelled`
- **ItemResult**: `Pending` \| `Pass` \| `Fail` \| `NotApplicable`
- **ItemResultInput**: `{ item_id: uuid, note?: string?, result: ItemResult }`
- **LinkRequestsRequest**: `{ link_type: LinkType, related_request_id: uuid }`
- **LinkType**: `Duplicate` \| `Related`
- **LinkWorkOrderRequests**: `{ request_ids: uuid[] }`
- **LinkedRequest**: `{ id: uuid, reference: string, status: RequestStatus, title: string }`
- **LoginRequest**: `{ email: string, password: string }`
- **Maintenance**: `{ cost_cents: integer, description: string, equipment_id: uuid, id: uuid, performed_on: date }`
- **Material**: `{ id: uuid, name: string, sku: string, stock_quantity: integer, unit: string, unit_cost_cents: integer }`
- **MeResponse**: `{ permissions: Permission[], user: User }`
- **Municipality**: `{ active: boolean, auto_escalation: boolean, code: string, contact_email: string, duplicate_radius_m: integer, duplicate_window_days: integer, id: uuid, name: string, region: string, timezone: string }`
- **Notification**: `{ body: string, created_at: date-time, id: uuid, kind: string, read_at?: date-time?, request_id?: uuid?, title: string }`
- **PageInfo**: `{ page: integer, per_page: integer, total: integer, total_pages: integer }`
- **PerformanceStats**: `{ average_resolution_hours?: number?, open_overdue_count: integer, resolution_sla_compliance_percent?: number?, resolved_count: integer, resolved_within_sla: integer }`
- **Permission**: `manage_municipalities` \| `manage_admin_settings` \| `manage_departments` \| `manage_users` \| `view_staff` \| `create_request` \| `view_requests` \| `triage_requests` \| `comment_requests` \| `submit_feedback` \| `view_work_orders` \| `manage_work_orders` \| `approve_completion` \| `update_progress` \| `manage_workforce` \| `view_resources` \| `manage_resources` \| `record_usage` \| `view_inspections` \| `schedule_inspections` \| `perform_inspections` \| `view_finance` \| `manage_budgets` \| `record_expenditure` \| `publish_updates` \| `view_analytics` \| `view_audit`
- **Priority**: `Low` \| `Medium` \| `High` \| `Urgent`
- **Progress**: `{ author_id: uuid, author_name: string, created_at: date-time, id: integer, note: string, task_id?: uuid? }`
- **PublicMunicipality**: `{ code: string, name: string, region: string }`
- **RecordUsageRequest**: `{ material_id: uuid, quantity: integer }`
- **RegisterRequest**: `{ email: string, full_name: string, municipality_code: string, password: string, phone?: string? }`
- **RequestBreakdown**: `{ by_category: CountRow[], by_status: CountRow[], total: integer }`
- **RequestDetail**: `{ ...ServiceRequest, feedback?: Feedback?, possible_duplicates: DuplicateCandidate[], resolution_sla: SlaState, response_sla: SlaState, work_order_id?: uuid? }`
- **RequestLink**: `{ created_at: date-time, link_type: LinkType, related_request_id: uuid, request_id: uuid }`
- **RequestStatus**: `Submitted` \| `UnderReview` \| `InfoRequested` \| `Approved` \| `Rejected` \| `InProgress` \| `Resolved` \| `Closed` \| `Cancelled` \| `Duplicate`
- **RequirementInput**: `{ estimated_quantity: integer, material_id: uuid }`
- **ResolutionRequest**: `{ comment?: string?, confirmed: boolean, rating?: integer? }`
- **ResourceLine**: `{ actual_cost_cents: integer, actual_quantity: integer, estimated_cost_cents: integer, estimated_quantity: integer, material_id: uuid, name: string, sku: string, unit: string }`
- **ReworkRequest**: `{ reason: string, version: integer }`
- **Role**: `PlatformAdmin` \| `MunicipalAdmin` \| `DepartmentManager` \| `Dispatcher` \| `FieldWorker` \| `Inspector` \| `Citizen` \| `Auditor`
- **RolePermissions**: `{ permissions: Permission[], role: Role }`
- **SatisfactionStats**: `{ average_rating?: number?, by_rating: CountRow[], responses: integer }`
- **ScheduleInspectionRequest**: `{ inspector_id: uuid, items: ChecklistInput[], scheduled_at: date-time }`
- **ServiceRequest**: `{ address: string, category_id: uuid, citizen_id: uuid, created_at: date-time, department_id: uuid, description: string, escalation_level: integer, first_responded_at?: date-time?, id: uuid, latitude?: number?, longitude?: number?, municipality_id: uuid, priority: Priority, reference: string, resolution_due_at: date-time, resolved_at?: date-time?, response_due_at: date-time, severity: Severity, status: RequestStatus, title: string, updated_at: date-time, version: integer }`
- **SetCrewMembersRequest**: `{ lead_user_id?: uuid?, member_ids: uuid[] }`
- **SetRequirementsRequest**: `{ items: RequirementInput[] }`
- **SetShiftsRequest**: `{ shifts: ShiftInput[] }`
- **Severity**: `Minor` \| `Moderate` \| `Major` \| `Critical`
- **Shift**: `{ end_time: string, start_time: string, weekday: integer }`
- **ShiftInput**: `{ end_time: string, start_time: string, weekday: integer }`
- **SlaState**: `on_track` \| `due_soon` \| `breached` \| `met`
- **StaffDetail**: `{ ...StaffMember, shifts: Shift[], upcoming_time_off: TimeOff[] }`
- **StaffMember**: `{ department_id?: uuid?, email: string, full_name: string, hourly_rate_cents?: integer?, id: uuid, job_title: string, role: Role, skills: string[], status: AccountStatus, weekly_capacity_hours: integer }`
- **StatusChange**: `{ changed_by?: uuid?, created_at: date-time, from_status?: RequestStatus?, id: integer, note?: string?, to_status: RequestStatus }`
- **SubmitCompletionRequest**: `{ completion_notes: string, version: integer }`
- **Task**: `{ actual_minutes: integer, assigned_user_id?: uuid?, description: string, estimated_minutes: integer, id: uuid, progress_percent: integer, status: TaskStatus, title: string, work_order_id: uuid }`
- **TaskStatus**: `Pending` \| `InProgress` \| `Done` \| `Skipped`
- **TimeOff**: `{ ends_at: date-time, id: uuid, reason: string, starts_at: date-time, user_id: uuid }`
- **TriageRequest**: `{ category_id?: uuid?, department_id?: uuid?, priority?: Priority?, severity?: Severity?, version: integer }`
- **UpdateCategoryRequest**: `{ active?: boolean?, default_priority?: Priority?, department_id?: uuid?, name?: string?, sla_resolution_hours?: integer?, sla_response_hours?: integer? }`
- **UpdateDepartmentRequest**: `{ active?: boolean?, description?: string?, name?: string? }`
- **UpdateEquipmentRequest**: `{ name?: string?, status?: EquipmentStatus? }`
- **UpdateMaterialRequest**: `{ restock_quantity?: integer?, unit_cost_cents?: integer? }`
- **UpdateMunicipalityRequest**: `{ auto_escalation?: boolean?, contact_email?: string?, duplicate_radius_m?: integer?, duplicate_window_days?: integer?, name?: string? }`
- **UpdateProfileRequest**: `{ address?: string?, full_name?: string?, phone?: string? }`
- **UpdateServiceRequest**: `{ address?: string?, description?: string?, latitude?: number?, longitude?: number?, title?: string?, version: integer }`
- **UpdateTaskRequest**: `{ assigned_user_id?: uuid?, minutes_worked?: integer?, note?: string?, progress_percent?: integer?, status?: TaskStatus? }`
- **UpdateUserRequest**: `{ department_id?: uuid?, full_name?: string?, role?: Role?, status?: AccountStatus? }`
- **UpdateWorkOrderRequest**: `{ estimated_cost_cents?: integer?, planned_end?: date-time?, planned_start?: date-time?, priority?: Priority?, scope?: string?, title?: string?, version: integer }`
- **UpsertBudgetRequest**: `{ allocated_cents: integer, department_id: uuid, fiscal_year: integer }`
- **UpsertStaffProfileRequest**: `{ hourly_rate_cents: integer, job_title: string, skills: string[], weekly_capacity_hours: integer }`
- **User**: `{ address?: string?, created_at: date-time, department_id?: uuid?, email: string, full_name: string, id: uuid, municipality_id?: uuid?, phone?: string?, role: Role, status: AccountStatus }`
- **VersionedRequest**: `{ version: integer }`
- **WorkOrder**: `{ approved_by?: uuid?, completed_at?: date-time?, completion_notes?: string?, created_at: date-time, department_id: uuid, estimated_cost_cents: integer, id: uuid, municipality_id: uuid, planned_end?: date-time?, planned_start?: date-time?, priority: Priority, reference: string, requires_inspection: boolean, scope: string, started_at?: date-time?, status: WorkOrderStatus, submitted_at?: date-time?, title: string, version: integer }`
- **WorkOrderDetail**: `{ ...WorkOrder, assignments: Assignment[], requests: LinkedRequest[], tasks: Task[] }`
- **WorkOrderStats**: `{ by_status: CountRow[], cancelled: integer, completed: integer, completion_rate_percent?: number?, total: integer }`
- **WorkOrderStatus**: `Draft` \| `Scheduled` \| `InProgress` \| `OnHold` \| `PendingInspection` \| `Rework` \| `Completed` \| `Cancelled`
- **Workload**: `{ department_id?: uuid?, full_name: string, open_tasks: integer, scheduled_hours_next_7_days: number, user_id: uuid, weekly_capacity_hours: integer }`

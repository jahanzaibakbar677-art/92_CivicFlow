# CivicFlow handoff

## State

Phase 1 (Rust backend) and Phase 2 (React client in `frontend/`) are complete and verified on Linux with
PostgreSQL 16: 58 backend tests, 11 client unit tests and 14 browser tests against the real API all pass.
Nothing has been built on Windows yet. Do that first: `cargo test`, then `npm ci; npm test; npm run build`
in `frontend/`. Setup and commands: [README.md](README.md).

## Implemented modules

Authentication and users; municipal administration; citizen requests; triage and SLA; work orders;
workforce and crews; equipment and materials; inspections; notifications and feedback; budgets and costs;
analytics; audit. Details in [PROJECT_REPORT.md](PROJECT_REPORT.md).

## Endpoints and DTOs

All 105 operations, their permissions, query parameters and every request/response schema are in
[docs/API.md](docs/API.md). The machine-readable version is [docs/openapi.json](docs/openapi.json).

## Authentication

- `POST /api/v1/auth/register` (citizens only; needs `municipality_code`, from `GET /api/v1/public/municipalities`)
  and `POST /api/v1/auth/login` return `{ access_token, token_type, expires_in, user }`.
- Send `Authorization: Bearer <token>`. Tokens are HS256, 60 minutes by default. **There is no refresh token.**
- `GET /api/v1/auth/me` returns `{ user, permissions }`.
- The account is re-read on every request: suspension and role changes apply immediately.
  A password change revokes old tokens and returns a new one.
- Login: 8 failures for an email within 15 minutes gives 429.

## Authorization

Enforced in the backend. Role permission first, then record scope:

| Role | Record scope |
|---|---|
| platform_admin | Any municipality, chosen with `X-Municipality-Id` |
| municipal_admin, auditor | Own municipality; auditor can only read (any other method is 403) |
| department_manager | Own department |
| dispatcher | Own department if assigned one, otherwise the municipality |
| field_worker | Work orders (and their requests) where they are booked or hold a task |
| inspector | Work orders (and their requests) they are assigned to inspect |
| citizen | Own requests only |

Out-of-scope records return 404. Municipal admins cannot create or modify administrators.

### Permission matrix

| Permission | Plat | Muni | Mgr | Disp | Field | Insp | Cit | Aud |
|---|---|---|---|---|---|---|---|---|
| manage_municipalities | x |  |  |  |  |  |  |  |
| manage_admin_settings | x | x |  |  |  |  |  |  |
| manage_departments | x | x |  |  |  |  |  |  |
| manage_users | x | x |  |  |  |  |  |  |
| view_staff | x | x | x | x |  |  |  | x |
| create_request |  |  |  |  |  |  | x |  |
| view_requests | x | x | x | x | x | x | x | x |
| triage_requests | x | x | x | x |  |  |  |  |
| comment_requests | x | x | x | x |  |  | x |  |
| submit_feedback |  |  |  |  |  |  | x |  |
| view_work_orders | x | x | x | x | x | x |  | x |
| manage_work_orders | x | x | x | x |  |  |  |  |
| approve_completion | x | x | x |  |  |  |  |  |
| update_progress | x | x | x |  | x |  |  |  |
| manage_workforce | x | x | x | x |  |  |  |  |
| view_resources | x | x | x | x | x |  |  | x |
| manage_resources | x | x | x |  |  |  |  |  |
| record_usage | x | x | x |  | x |  |  |  |
| view_inspections | x | x | x | x |  | x |  | x |
| schedule_inspections | x | x | x | x |  |  |  |  |
| perform_inspections |  |  |  |  |  | x |  |  |
| view_finance | x | x | x |  |  |  |  | x |
| manage_budgets | x | x |  |  |  |  |  |  |
| record_expenditure | x | x | x |  |  |  |  |  |
| publish_updates | x | x | x |  |  |  |  |  |
| view_analytics | x | x | x | x |  |  |  | x |
| view_audit | x | x |  |  |  |  |  | x |

## Workflow rules the UI must follow

- **Request:** `submitted` -> `under_review` / `info_requested` -> `approved` -> `in_progress` -> `resolved` -> `closed`.
  Also `rejected`, `cancelled`, `duplicate`. `in_progress` and `resolved` are set only by work orders.
- **Citizen actions:** edit while `submitted`/`info_requested`; cancel before approval; a comment answers an
  information request; confirm (`rating` 1-5) or reopen (`comment` required) a resolved request.
- **Work order:** `draft` -> `scheduled` (needs planned dates) -> `in_progress` (needs an assignment) <-> `on_hold`
  -> submit completion -> `pending_inspection` -> approve to `completed`, or `rework` -> `in_progress`.
  `pending_inspection` also means "awaiting approval" when `requires_inspection` is false.
- Task `minutes_worked` creates a labour cost; material usage reduces stock and creates a material cost.
- Priority scales category SLA hours: urgent /4, high /2, medium x1, low x2. `due_soon` = under 20% of the window left.

## Database

36 tables across four migrations. Every tenant table carries `municipality_id` or hangs off one that does.

| Area | Tables and relationships |
|---|---|
| Foundation (`0001`) | `municipalities` -> `departments` -> `service_categories`, `coverage_areas`; `users` (role, optional department) |
| Requests (`0002`) | `service_requests` (citizen, category, department) with `request_status_history`, comments, attachments, links, feedback |
| Work (`0003`) | `work_orders` <- `work_order_requests` (a request belongs to at most one) ; tasks, progress; `staff_profiles`, shifts, time off, `crews`, members; `assignments` -> `assignment_slots` (no overlap per user) |
| Resources, quality, finance (`0004`) | `equipment`, bookings (no overlap), maintenance; `materials`, requirements, usage; `inspections`, items, defects; `budgets` (department, year), `expenditures`; `notifications`, `department_updates`; `audit_logs` (append-only) |

The migration files are the authoritative definition.

## Configuration

All variables, with defaults, are in [.env.example](.env.example). Required: `DATABASE_URL`, `JWT_SECRET`.

## Running the backend and tests

```powershell
psql -U postgres -c "CREATE DATABASE civicflow"
Copy-Item .env.example .env      # set DATABASE_URL, JWT_SECRET, SEED_PASSWORD
cargo run -- seed
cargo run                        # http://127.0.0.1:8080 , Swagger UI at /docs
cargo test                       # DATABASE_URL role needs CREATEDB
```

## Web client map

`src/api/client.ts` (the only fetch), `src/api/schema.d.ts` (generated), `src/auth` (session, guards),
`src/components` (`ActionForm`, tables, layout), `src/pages` (one file per area), `e2e/` (browser tests).

## Backend gaps found while integrating (not changed)

- A department manager may schedule inspections but `GET /staff` shows only their department, so no inspector
  is listed. The screen says so; a dispatcher or municipal administrator schedules.
- Citizens cannot read work orders, so completion notes are not shown to them. They see the status history,
  resolution date and comments.
- `docs/openapi.json` lists enum values as Rust variant names (the API sends snake_case) and repeats
  `operationId`s. `frontend/scripts/gen-types.mjs` corrects both.
- There are no checklist templates; the checklist is typed each time an inspection is scheduled.

## Known limitations

Web client:

- Pickers load at most 100 entries (staff, materials, equipment, approved requests, recent requests for
  duplicates).
- No map: coordinates are typed, and the analytics grid links to OpenStreetMap. No "use my location".
- No attachment upload (the API stores references only). Notifications are polled every 30 seconds.
- A session ends when the 60-minute token expires or the tab closes.
- After creating a municipality, reload the page to see it in the platform selector.
- English only; no accessibility audit.

Backend:

- Attachments are metadata only; there is no file upload or storage.
- Notifications are in-app only (no email, SMS, push or websockets).
- No refresh tokens, password reset or email verification.
- Login throttling is in memory, per process; there is no general rate limiting. Do not run several instances
  without addressing this.
- Citizen registration is open to anyone who picks a municipality.
- Coverage areas are stored and listed but do not route or reject requests.
- Geography uses coordinates and distance maths, not PostGIS or a map provider. Boxes crossing the
  180th meridian are not handled.
- Duplicate detection is a heuristic; staff decide. Citizens are not shown other people's possible duplicates.
- Fiscal year is the calendar year. Single currency, integer cents. Quantities are whole units.
- Response bodies and error text are English only.
- Most SQL is checked by tests at runtime, not at compile time.

## Unverified

Windows and macOS builds, Firefox and Safari, load behaviour, `cargo audit`, security review, production
deployment.

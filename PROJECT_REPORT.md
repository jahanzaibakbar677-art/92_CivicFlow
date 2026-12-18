# CivicFlow: project report

Portfolio project 92, Full Stack Development. Date: 2026-12-11.

## Scope

Rust backend and React web client for municipal service requests and public works. It is distinct from the other portfolio
projects: FieldServicePro covers commercial field service, OpsDesk an IT help desk, PropertyOps property
management and BuildSphere construction projects. CivicFlow is about resident-reported civic issues,
municipal tenancy and public accountability (SLA, audit, satisfaction).

## Implemented modules

| Module | What it does |
|---|---|
| Authentication and users | Citizen registration, login, Argon2id, JWT with server-side revocation, profiles, account status, 8 roles with a permission matrix, failed-login throttling |
| Municipal administration | Municipalities and settings, departments, service categories with SLA hours, rectangular coverage areas, staff |
| Citizen requests | Categories, address and coordinates, severity/priority, attachment metadata, comments (public and internal), duplicate candidates by distance/category/text, idempotent submission |
| Triage | Prioritise, recategorise, route, approve/reject/request information, status history, SLA deadlines, scheduled and manual escalation |
| Work orders | From approved requests (many requests to one order), tasks, estimates, status machine, completion, rework, approval |
| Workforce | Profiles and skills, crews, shifts, time off, assignments, database-enforced no double booking, workload |
| Equipment and materials | Equipment status, bookings, maintenance, stock, planned vs actual usage |
| Inspections | Scheduling, checklists, results, defects, rework, completion gate |
| Communication | In-app notifications, department announcements, resolution confirmation, ratings |
| Budgets and costs | Department budgets, expenditures, automatic material/labour/equipment costs, utilisation |
| Analytics | Category/status, resolution time, SLA compliance, department load, completion rate, satisfaction, geographic grid |
| Audit | Append-only audit log (enforced by trigger), request and work order histories |

## Design decisions

- **Core crate without I/O**, so permissions, state machines and SLA arithmetic are unit tested directly.
- **Tenant isolation in two layers:** scoped queries, plus composite foreign keys so a row cannot point across municipalities.
- **Concurrency:** optimistic `version` checks on requests and work orders, row locks for multi-step
  transactions, `EXCLUDE` constraints against double booking, conditional stock updates.
- **SQL:** a few fixed queries use SQLx compile-time macros (11 call sites). Scoped and filtered queries
  are assembled at runtime with bound parameters (about 157 call sites) and are checked by the HTTP tests,
  not by the compiler.
- **No extra infrastructure:** the escalation job runs inside the API process.

## Web client (Phase 2)

| Area | Screens |
|---|---|
| Authentication | Register, log in, log out, protected routes, session in `sessionStorage`, role-aware navigation, profile and password |
| Dashboards | One per role (8): counts, assigned work, pending requests, analytics, budgets, audit and notifications as the role permits |
| Administration | Municipalities, municipality settings, departments, categories, coverage areas, users |
| Requests | Submit (idempotent), list with filters and paging, location filter, edit, cancel, triage, routing, status, duplicates, comments, history, confirmation and rating |
| Work orders | Create from approved requests, plan, tasks, crew and worker assignment, equipment booking, materials, costs, completion, approval, rework |
| Workforce and resources | Staff directory, profiles, shifts, time off, crews, workload, assignments, equipment, maintenance, stock |
| Inspections | Scheduling, checklist results, defects, cancellation |
| Finance and analytics | Budgets, expenditures, request, SLA, resolution, completion, satisfaction, department and geographic figures |
| Audit | Filterable audit log and work order history |

Choices: types are generated from the OpenAPI file; one `ActionForm` component carries submit, validation,
success and stale-version behaviour; no data-fetching or UI library.

## Verification (Phase 2, 2026-12-11: Linux, Rust 1.97.0, PostgreSQL 16, Node 22, Chromium)

| Check | Result |
|---|---|
| `cargo test` (backend source unchanged) | 58 passed, 0 failed |
| `npm test` (Vitest) | 11 passed, 0 failed |
| `npm run lint`, `tsc`, `npm run build` | Clean; production build succeeded |
| `npm run test:e2e` against the real API, freshly seeded database | 14 passed, 0 failed |
| `npm audit` | 0 vulnerabilities |

The browser suite covers the nine required workflows (registration through satisfaction rating, analytics,
and refusal of other users, tenants and departments, including direct API calls returning 403), the secondary
forms (edit, cancel, duplicate, failed inspection, rework, reopen, resources, finance, administration,
account) and all eight dashboards at a 375 px width. It checks the main path of each form, not every
validation or error branch.

Found and fixed during testing: a password change reloaded the screen and lost its confirmation.

**Not run:** Windows build of backend or client, Firefox and Safari, accessibility audit, load tests,
`cargo audit`, security review, a deployed (non-local) setup. `cargo clippy` was not repeated in Phase 2.

## Backend verification (Phase 1)

| Check | Result |
|---|---|
| `cargo test` | 58 passed, 0 failed, 0 ignored (14 core unit, 5 API unit, 39 HTTP integration) |
| Operation coverage | All 105 documented operations received at least one successful response in the integration suite (measured once with temporary request logging) |
| Concurrency tests (4) | Repeated 6 times, all passed |
| `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` | Clean |
| Binary on an empty database | Migrate, seed, serve, health, authenticated reads, docs UI, CORS preflight, 256 KB body limit, graceful SIGTERM |
| `create-admin` command | Created a platform administrator (manual run) |
| Clean copy following the README | Seed, start, readiness and tests succeeded |

A successful call does not mean every filter, role and error branch of that operation is tested.

**Not run:** Windows and macOS builds, load or performance tests, `cargo audit` (dependency advisories),
a security review or penetration test, and Ctrl+C shutdown on Windows.

## Known limitations

See [HANDOFF.md](HANDOFF.md#known-limitations), which covers the backend and the web client.

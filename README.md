# CivicFlow: municipal service requests and public works

A multi-municipality platform: residents report problems, staff triage them against SLA deadlines, and
approved requests become work orders with crews, equipment, materials, inspections and costs.

Rust API and PostgreSQL schema (Phase 1) with a React web client in `frontend/` (Phase 2).

## Stack

Rust (stable; built with 1.97.0), Axum 0.8, Tokio 1.54, SQLx 0.8.6, PostgreSQL 16, JWT (jsonwebtoken 9.3),
Argon2id (argon2 0.5), tower-http 0.6, tracing, validator 0.20, utoipa 5 with Swagger UI.
Exact versions are locked in `Cargo.lock`.

Web client: React 19, TypeScript 5.9, Vite 8, React Router 8, Zustand 5, plain responsive CSS; Vitest,
Testing Library and Playwright for tests. Versions are locked in `frontend/package-lock.json`.

```
crates/core   pure domain rules: enums, permissions, state machines, SLA, cost, geography
crates/api    routes -> handlers -> services -> repositories; DTOs, models, middleware, config, errors, jobs, seed
migrations    SQL schema (embedded in the binary)
.sqlx         offline data for the compile-time checked queries
docs          API.md and openapi.json
frontend      React client: src/api (client, generated types), auth, components, pages; e2e (Playwright)
```

## Prerequisites

- Rust via [rustup](https://rustup.rs). On Windows also install the Visual Studio C++ Build Tools.
- PostgreSQL 14 or newer with the `pg_trgm` and `btree_gist` extensions (included in standard installers).

Developed and tested on Linux with PostgreSQL 16. It has not yet been built on Windows or macOS.

## Setup

PowerShell (Windows):

```powershell
psql -U postgres -c "CREATE DATABASE civicflow"
Copy-Item .env.example .env
# Edit .env: DATABASE_URL, JWT_SECRET (32+ random characters), SEED_PASSWORD (10+ characters)
cargo run -- seed     # applies migrations and loads demo data
cargo run             # serves http://127.0.0.1:8080
```

bash: the same, with `cp .env.example .env`.

A random secret: `openssl rand -hex 32`, or in PowerShell
`-join ((48..57)+(97..122) | Get-Random -Count 36 | % {[char]$_})` (adequate for local development only).

- Swagger UI: <http://127.0.0.1:8080/docs>
- Health: `/health/live`, `/health/ready`

## Commands

| Command | Purpose |
|---|---|
| `cargo run` | Serve the API (runs migrations first unless `RUN_MIGRATIONS=false`) |
| `cargo run -- migrate` | Apply migrations |
| `cargo run -- seed` | Demo data; does nothing if already present; refused when `APP_ENV=production` |
| `cargo run -- create-admin` | Create a platform administrator from `ADMIN_EMAIL` / `ADMIN_PASSWORD` |
| `cargo run -- openapi` | Print the OpenAPI document |
| `cargo test` | All tests (needs `DATABASE_URL` for a role with `CREATEDB`) |
| `cargo clippy --all-targets -- -D warnings` | Lint |

`DATABASE_URL`, `JWT_SECRET` and the rest of the configuration are listed in [.env.example](.env.example).
Every command except `openapi` needs `DATABASE_URL` and `JWT_SECRET`.

## Web client

Needs Node.js 22.12 or newer. With the API running (above), in a second terminal:

```powershell
cd frontend
npm ci
Copy-Item .env.example .env      # only if the API is not at http://127.0.0.1:8080
npm run dev                      # http://localhost:5173
```

| Setting | Default | Notes |
|---|---|---|
| `VITE_API_URL` | `http://127.0.0.1:8080/api/v1` | Read at build time |
| `CORS_ALLOWED_ORIGINS` (API) | `http://localhost:5173` | Change if the client is served elsewhere |

| Command (in `frontend/`) | Purpose |
|---|---|
| `npm run dev` / `npm run build` | Development server / type-check and production build into `dist/` |
| `npm test` | Unit and component tests |
| `npm run lint` | ESLint |
| `npm run gen:api` | Regenerate `src/api/schema.d.ts` from `docs/openapi.json` |
| `npm run test:e2e` | Browser tests against the real API |

A production host must serve `dist/index.html` for unknown paths (client-side routing).

### API integration

All requests go through `src/api/client.ts`: bearer token, `X-Municipality-Id` for platform administrators,
the error envelope, and sign-out on 401. The token is kept in `sessionStorage` (there is no refresh token).
Navigation and buttons follow `/auth/me` permissions; the API remains the authority. Nothing is mocked: when
a call fails the screen shows the error.

### Screens

Dashboards for all eight roles; requests (list, filters, submit, triage, status, comments, history,
feedback); work orders (tasks, assignments, equipment, materials, costs, completion, approval, rework);
workforce; equipment and materials; inspections; notifications and announcements; budgets and
expenditures; analytics; audit; administration; account.

### End-to-end tests

Use a throwaway database, because the tests create records:

```powershell
# terminal 1, with DATABASE_URL pointing at an empty database
cargo run -- seed
cargo run
# terminal 2
cd frontend
npx playwright install chromium
npm run build
$env:E2E_PASSWORD = "<your SEED_PASSWORD>"
npm run test:e2e
```

## Demo accounts

All use your `SEED_PASSWORD`. Replace `riverton` with `lakeside` for the second municipality.

| Email | Role |
|---|---|
| `platform@civicflow.example` | Platform administrator |
| `admin@riverton.example` | Municipal administrator |
| `manager.roads@riverton.example`, `manager.utilities@riverton.example` | Department managers |
| `dispatcher@riverton.example` | Service dispatcher |
| `worker@riverton.example`, `worker2@riverton.example` | Field workers |
| `inspector@riverton.example` | Inspector |
| `auditor@riverton.example` | Read-only auditor |
| `citizen@riverton.example`, `citizen2@riverton.example` | Citizens |

## Changing SQL

Builds use the committed `.sqlx` cache (`crates/api/build.rs` sets `SQLX_OFFLINE` unless you set it). After editing a
`query!` macro: `cargo install sqlx-cli --version 0.8.6 --no-default-features --features postgres,rustls`,
then, with a migrated database, `cargo sqlx prepare --workspace -- --all-targets`.

Migrations are applied once and checksummed. Add a new numbered file; never edit an applied one.

## Documentation

[API reference](docs/API.md) · [Handoff](HANDOFF.md) · [Project report](PROJECT_REPORT.md)

# FitSense Backend

Backend API for the FitSense Flutter app: **Laravel for Rust** (`laravel-rust` 0.3)
on **PostgreSQL**, authenticating Firebase ID tokens and never exposing database
credentials to the mobile client.

## Stack

| Concern | Choice |
| --- | --- |
| Language / framework | Rust 2024, `laravel-rust` 0.3 |
| Database | PostgreSQL (Supabase-compatible schema) |
| Auth | Firebase ID token (RS256, JWKS-cached), UID from the verified `sub` |
| JSON | camelCase responses, stable error envelope |
| Writes | `Idempotency-Key` support for activity, health, workout, profile |

## Layout

```text
src/
  app.rs                  application wiring (routes, middleware, migrations)
  routes/api.rs           API table; the framework prefixes /api
  http/api.rs             JSON envelope + error helpers
  http/auth.rs            Firebase bearer verification + UID
  http/db.rs              connection + RFC 3339 timestamp helpers
  http/idempotency.rs     key storage/replay
  http/query.rs           query-string helper
  http/handlers/          profile, home, health, activity, workout, progress, insights
  models/                 user + domain shapes
database/migrations/      PostgreSQL migrations (forward-only)
database/seeders/         repeatable workout-plan seed
tests/                    feature/contract tests
docs/                     API contract, architecture, local dev, testing
```

## Quick start

Prerequisites: Rust toolchain matching `Cargo.toml`, PostgreSQL 16+.

```bash
# 1. Create the database
psql -U postgres -c "CREATE DATABASE fitsense;"

# 2. Configure
cp .env.example .env
# set DATABASE_URL=postgres://postgres:postgres@127.0.0.1:5432/fitsense

# 3. Migrate + seed
cargo run -- migrate
cargo run -- db:seed

# 4. Run
cargo run -- serve
```

Or start PostgreSQL with Docker:

```bash
docker compose up -d postgres
```

Health probe: `GET http://localhost:8000/api/health`

```json
{"status":"ok","service":"fitsense-backend","version":"0.1.0"}
```

## Environment

See `.env.example`. Important values:

- `DATABASE_URL` (preferred) or `DB_*` fallback values.
- `FIREBASE_PROJECT_ID`, `FIREBASE_JWKS_URL`, `FIREBASE_ISSUER`.
- `AUTH_SKIP_VERIFICATION` / `AUTH_DEV_UID` — local development only.
- `SUPABASE_URL`, `SUPABASE_SERVICE_ROLE_KEY` — server-side only; never ship to Flutter.

## API

Base path `/api`. All `/api/v1/...` routes require
`Authorization: Bearer <Firebase ID token>`.

- `GET/PUT /api/v1/users/me`
- `GET /api/v1/home`
- `GET /api/v1/health/summary`, `GET/POST /api/v1/health/measurements`, `GET /api/v1/health/alerts`
- `GET /api/v1/activity/overview`, `POST /api/v1/activity`
- `GET /api/v1/workouts/overview`, `POST /api/v1/workouts/sessions`
- `GET /api/v1/progress/overview?weeks=1..12`
- `GET /api/v1/insights`

Full shapes and error codes: `docs/api-contract.md`.

## Quality gates

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test        # needs PostgreSQL
```

See `docs/testing.md` for what the suite covers.

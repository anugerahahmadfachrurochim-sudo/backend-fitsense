# FitSense Backend Local Development

## Prerequisites

- Rust toolchain matching `backend/Cargo.toml` (`rust-version = "1.99"`,
  edition 2024) — `rustup` stable is sufficient.
- PostgreSQL (local) or Supabase Postgres.Database name: `fitsense`.
- Node.js only if you work on the Inertia starter frontend (`npm run build`).

## Environment

Copy `backend/.env.example` to `backend/.env` and set:

```text
DATABASE_URL=postgres://postgres@127.0.0.1:5432/fitsense   # or DB_HOST/DB_PORT/DB_DATABASE/DB_USERNAME/DB_PASSWORD
FIREBASE_PROJECT_ID=fitsense-f48dc
FIREBASE_JWKS_URL=https://www.googleapis.com/service_accounts/v1/jwk/securetoken@system.gserviceaccount.com
FIREBASE_ISSUER=https://securetoken.google.com/fitsense-f48dc
AUTH_SKIP_VERIFICATION=false   # local dev only; NEVER true in production
AUTH_DEV_UID=dev-user
SUPABASE_URL=                  # server-side only, never ship to Flutter
SUPABASE_SERVICE_ROLE_KEY=
```

## Migrations & server

Rust migrations in `database/migrations/*.rs` are canonical (they run on
startup/`migrate`). Create the database first:

```sql
CREATE DATABASE fitsense;
```

```bash
cd backend
cargo run -- migrate        # or: laravel migrate
cargo run -- serve          # or the framework's serve command; see `cargo run -- list`
```

Health probe: `GET http://localhost:8080/api/health` →
`{"status":"ok","service":"fitsense-backend","version":"0.1.0"}`.

## Seeding / troubleshooting

- Re-run migrations are forward-only; the migrator records applied files.
  There is exactly one migration system — do not add raw `.sql` migrations
  under `database/migrations/`.
- `401 UNAUTHENTICATED` locally: confirm the token's Firebase project matches
  `FIREBASE_PROJECT_ID`, or set `AUTH_SKIP_VERIFICATION=true` locally with
  `AUTH_DEV_UID`.
- DB connection failures: check `DATABASE_URL` (preferred) or the `DB_*`
  fallback values in `backend/.env`.

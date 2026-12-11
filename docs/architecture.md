# FitSense Backend Architecture

Laravel for Rust (`laravel-rust` 0.3) serving the FitSense mobile API.
PostgreSQL is the only datastore; Flutter never talks to the database.

## Layers

- `src/app.rs` — application configuration, middleware, migration wiring.
- `src/routes/api.rs` — route table. Public paths are `/api/...`; the
  framework's `routing.api(...)` group adds `/api`, so handlers register
  `/v1/...` and `/health` (see `src/routes/api.rs`).
- `src/http/handlers/` — one module per vertical (`profile`, `home`,
  `health`, `activity`, `workout`, `progress`, `insights`, `goals`,
  `nutrition`, `body`, `integrations`, `health_intelligence`). Handlers are thin:
  authenticate → validate → query → JSON.
- `src/http/api.rs` — shared JSON envelope, `x-request-id`, and the stable
  error-code map (`401 UNAUTHENTICATED`, `422 VALIDATION_ERROR`, …).
- `src/http/idempotency.rs` — `Idempotency-Key` storage/replay. Repeating a
  key with the same body returns the original response; a different body
  returns `409 IDEMPOTENCY_KEY_REUSED`.
- `src/http/auth.rs` — Firebase ID-token verification (signature, `aud`,
  `iss`, expiry via JWKS) with a cached key set. The UID (`sub`) is the only
  ownership key; client payloads never supply it.
- `src/models/` — typed row/domain models.
- `database/migrations/*.rs` — the **only** executable migration system
  (text UUID / Firebase UID keys). The former duplicate
  `2026_12_11_000004_create_fitsense_domain_tables.sql` (BIGSERIAL shape)
  was removed; do not re-add a second migration source.

## Ownership rule

Every user-scoped query filters by the verified UID from the bearer token.
There is no endpoint that accepts a UID from path, query, or body.

## Health guidance safety

Health alerts and insights are deterministic rules (no LLM output is shown
unvalidated). Every alert/insight carries a recommended next step and an
educational disclaimer; wording never claims a diagnosis.

## See also

- `docs/api-contract.md` — routes, payloads, errors, idempotency.
- `docs/local-development.md` — setup, env, migrations, run commands.
- `docs/testing.md` — test strategy and commands.
- `../docs/contracts/` — shared JSON fixtures with the mobile app.

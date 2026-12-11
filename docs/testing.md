# FitSense Backend Testing

## Commands

```bash
cd backend
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test                    # full suite (needs PostgreSQL `fitsense`)
cargo test --test contracts   # contract tests only
```

CI (root `.github/workflows/ci.yml`) runs fmt + clippy + test against a
`postgres:18-alpine` service with `DATABASE_URL` pointing at `fitsense`.

## What is covered

- `tests/contracts.rs` — executable contract source of truth:
  - `GET /api/health` probe shape;
  - profile validation: height outside `80..=250` → `422 VALIDATION_ERROR`
    with `error.field=heightCm`; future `birthDate` → `error.field=birthDate`;
  - health measurement mobile compatibility payload creates one row per
    metric and returns actionable `alerts` only;
  - activity overview honors `from`/`to` filters.
- Idempotency: activity/health/workout writes replay by
  `(uid, Idempotency-Key)`; key reuse with a different body → `409`.
- Ownership: every user-scoped query uses the verified Firebase UID; there
  is no client-supplied-UID path to test around.
- Shared fixtures in `tests/fixtures/` mirror `docs/contracts/`; keep the
  three copies in sync (see `docs/contracts/README.md`).

## Conventions

- Feature tests use `#[laravel::test]` with `app::testing::configure()` and
  `.token("<uid>")` / `AUTH_SKIP_VERIFICATION=true` for local bypass.
- Assert status, `error.code`, and `error.field` — never raw 500s for bad
  input.
- Prefer deterministic seeds inside the test over shared mutable fixtures.

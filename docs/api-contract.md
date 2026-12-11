# FitSense API Contract

Base path: `/api/v1/...` (public). All routes except the two probes require
`Authorization: Bearer <Firebase ID token>`. Errors:

```json
{ "error": { "code": "VALIDATION_ERROR", "message": "...", "field": "heightCm", "requestId": "req_..." } }
```

`requestId` is also returned in the `x-request-id` header. Status→code map:
400 `BAD_REQUEST`, 401 `UNAUTHENTICATED`, 403 `FORBIDDEN`, 404 `NOT_FOUND`,
409 `CONFLICT` / `IDEMPOTENCY_KEY_REUSED`, 422 `VALIDATION_ERROR`,
429 `RATE_LIMITED`, 5xx `INTERNAL_ERROR`.

Executable source of truth: `backend/tests/contracts.rs`.
Shared fixtures: `docs/contracts/` (copies in `backend/tests/fixtures/`,
`mobile/test/contracts/`).

## Probes (no auth)

| Route | Response |
| --- | --- |
| `GET /api/health` | `{"status":"ok","service":"fitsense-backend","version":"0.1.0"}` |
| `GET /api/version` | `{"laravel": "..."}` |

## Profile

- `GET /api/v1/users/me` → 200 profile (`home_success`-style camelCase
  fields incl. server-generated `fullName`, `profileCompletion`), `404`
  when no profile exists yet, `401` unauthenticated.
- `PUT /api/v1/users/me` → validation: height `80..=250` cm, weight
  `20..=300` kg, `birthDate` ISO `YYYY-MM-DD` not in the future, allow-listed
  `gender`/`activityLevel`/`goal`/`locale`/`units`, bio ≤ 500 chars.
  Violations return `422 VALIDATION_ERROR` with `error.field`.
  The UID is never taken from the body.

## Home

- `GET /api/v1/home` → `{date, activeMinutes, caloriesBurned,
  completedWorkouts, activeDays, averageHeartRate, consistencyPercent,
  insights[]}`. See `docs/contracts/home_success.json`.

## Health

- `GET /api/v1/health/summary` → latest/aggregate heart-rate data, readings
  count, source, last-measured time, recent alerts.
- `GET /api/v1/health/measurements?metric=&from=&to=&limit=` (limit 1–100).
- `POST /api/v1/health/measurements` accepts either the canonical shape
  (`metric`, `value`, `unit`, `source`, `recordedAt`) or the mobile
  compatibility shape (`measuredAt`, `heartRate`, `restingHeartRate`,
  `weightKg`, `sleepMinutes`, `source`), normalized into one row per metric.
  Response returns **actionable** `alerts` only
  (`{"alerts": []}` when none); normal-severity alerts are still persisted.
- `GET /api/v1/health/alerts` → `{items: [...]}` ordered by detection time.

## Activity / Workouts / Progress / Insights

- `GET /api/v1/activity/overview?from=&to=` → `{totalMinutes, calories,
  activities[]}`; empty range is a successful response with zeroes.
- `POST /api/v1/activity` — `kind`/`activityType`, `title`,
  `durationMinutes` required.
- `GET /api/v1/workouts/overview` — plans + exercises + completion counts.
- `POST /api/v1/workouts/sessions` — `planId`, `startedAt`, `completedAt`
  (completion before start is rejected); writes one linked activity.
- `GET /api/v1/progress/overview?weeks=` — weeks clamped to `1..=12`.
- `GET /api/v1/insights` — deterministic rules with evidence, recommended
  actions, disclaimer, and rules version.

## Goals / Nutrition / Body metrics

- `GET /api/v1/goals` → calorie, active-minute, step, weekly-workout, and
  target-weight goals (defaults when the user has never saved any).
- `PUT /api/v1/goals` → validates ranges
  (`calories 800..=6000`, `active 0..=600`, `steps 0..=100000`,
  `workouts 0..=21`, `weight 20..=300`).
- `GET /api/v1/nutrition?date=YYYY-MM-DD` → `{date, totals{calories, proteinG,
  carbsG, fatG}, entries[]}`.
- `POST /api/v1/nutrition` → logs a meal (`name` and `calories` required,
  `mealType` in breakfast/lunch/dinner/snack).
- `GET /api/v1/body-metrics` → `{items: [...]}` newest first.
- `POST /api/v1/body-metrics` → at least one of `weightKg`,
  `bodyFatPercent`, `muscleMassKg`, `waistCm`.

## Integrations (Strava)

- `GET /api/v1/integrations/strava` → `{provider, configured, connected,
  externalUserId, connectedAt, lastSyncedAt}`.
- `GET /api/v1/integrations/strava/authorize-url` → `{url}`; `503
  INTEGRATION_NOT_CONFIGURED` when the server has no Strava credentials.
- `POST /api/v1/integrations/strava/exchange` `{code}` → exchanges the OAuth
  code and stores the tokens server-side.
- `POST /api/v1/integrations/strava/sync` → imports recent Strava activities
  into `activities` (`source = strava`, deduplicated by external id).
- `DELETE /api/v1/integrations/strava` → disconnects the provider.

Strava credentials (`STRAVA_CLIENT_ID`, `STRAVA_CLIENT_SECRET`,
`STRAVA_REDIRECT_URI`) stay on the server.

## Fitness and health intelligence

- Fitness activity and workout resources support walking, running, cycling,
  home workouts, gym sessions, and other recorded activities.
- `GET /api/v1/health/assessment` returns explainable screening from profile,
  recorded body metrics, vital signs, activity, and compatible device/lab data.
- `GET /api/v1/health/symptoms/catalog` and
  `POST /api/v1/health/symptoms/check` provide bounded symptom screening and
  related body-system signals.
- These endpoints do not diagnose disease or inspect organs directly. Blood
  glucose, blood pressure, oxygen saturation, temperature, and similar values
  must come from user-entered measurements, validated sensors, or lab data.
## Idempotency

Retriable writes (`POST /activity`, `POST /health/measurements`,
`POST /workouts/sessions`, profile `PUT`) accept an `Idempotency-Key`
header. The server stores `(uid, key)` with the request hash and original
response; a replay returns the original result without duplicating rows, and
key reuse with a different body returns `409 IDEMPOTENCY_KEY_REUSED`.
# Intelligence result contract

All fitness and health-intelligence responses use a stable, locale-neutral
envelope. Backend responses contain keys/enums; mobile resolves user-facing
Indonesian or English text locally.

```json
{
  "result": {},
  "status": "ok|insufficient_data|stale|invalid|error",
  "confidence": 0.0,
  "dataQuality": "high|medium|low|insufficient",
  "sources": ["manual|sensor|wearable|glucometer|ecg|lab|integration"],
  "observedAt": "ISO-8601",
  "generatedAt": "ISO-8601",
  "modelVersion": "optional",
  "ruleVersion": "optional",
  "explanationKeys": [],
  "limitationKeys": [],
  "safetyFlagKeys": []
}
```

`result` is a fitness forecast, trend, or screening signal only. It is not a
diagnosis, direct organ examination, treatment decision, or substitute for
professional medical care. Organ-system fields describe signals inferred from
the supplied observations only.


## Intelligence endpoints

`GET /api/v1/intelligence/health/screening`

Returns the shared intelligence envelope around the deterministic health
screening:

```json
{
  "result": {},
  "status": "ok|insufficient_data|stale|invalid|error",
  "confidence": 0.0,
  "dataQuality": "high|medium|low|insufficient",
  "sources": [],
  "observedAt": null,
  "generatedAt": "ISO-8601",
  "modelVersion": "health-rules-v1",
  "ruleVersion": "health-rules-v1",
  "explanationKeys": [],
  "limitationKeys": [],
  "safetyFlagKeys": []
}
```

`POST /api/v1/intelligence/activity/predict`

Accepts `activityKind` plus optional `averageHeartRate`, `source`, and
`observedAt`, and returns the same envelope for fitness activity output.

Requests may send `?locale=id` or `?locale=en` (or `Accept-Language`); response
text is localized while ids and enums stay stable.

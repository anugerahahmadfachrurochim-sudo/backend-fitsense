# FitSense Intelligence Flow

## Runtime flow

```mermaid
flowchart TD
    A[User input / sensor / wearable / GPS / Strava / ECG / glucometer / lab] --> B[Mobile validation]
    B --> C{Offline?}
    C -->|Yes| D[Local cache and deterministic rules]
    C -->|No| E[Authenticated backend API]
    D --> F[Localized result with quality and limitations]
    E --> G[Backend validation and PostgreSQL provenance]
    G --> H[Deterministic health and fitness rules]
    G --> I{Fitness ML available?}
    I -->|Yes| J[Python ML adapter]
    I -->|No| H
    J --> K[Model version and confidence checks]
    H --> L[Shared intelligence envelope]
    K --> L
    L --> M[Mobile cache and dashboard]
    M --> N[ID/EN explanation, safety flags, retry/sync state]
```

## Safety flow

1. Validate source, unit, timestamp, range, and user ownership.
2. Reject malformed or conflicting measurements.
3. Assess data quality and staleness.
4. Run deterministic rules.
5. Run fitness ML only when the model and features are compatible.
6. Abstain or fall back when data/model quality is insufficient.
7. Return confidence, provenance, limitations, and safety keys.
8. Mobile renders localized copy; it never treats organ-system signals as direct
   organ examination or diagnosis.

## Offline synchronization

1. Mobile assigns an idempotency key.
2. Valid local observations are cached immediately.
3. Failed online writes enter the durable sync queue.
4. Replay is ordered and retried with bounded attempts.
5. Backend deduplicates by user and idempotency key.
6. Conflicts are surfaced as a localized sync state; no record is silently
   overwritten.

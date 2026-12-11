# Backend Architecture Flow

Alur backend FitSense. / FitSense backend flow.

```mermaid
flowchart TD
    A[Client request] --> B[Router: routes/api.rs]
    A --> C[Locale negotiation: ?locale= or Accept-Language]
    B --> D[Auth middleware: Firebase token]
    D --> E[HTTP handlers]
    C --> E
    E --> F[Health intelligence]
    E --> G[Activity / body / goals]
    E --> H[Nutrition / workout / progress]
    E --> I[Profile / home / insights]

    F --> J[Vitals]
    F --> K[Risk]
    F --> L[Symptoms]

    E --> M[(PostgreSQL)]
    D --> N[Firebase]

    J --> O[localization.rs: Locale id / en]
    K --> O
    L --> O
    G --> O
    H --> O
    I --> O
    O --> P[JSON response: stable ids + localized text]
```

## Request path

1. The mobile client sends a Firebase bearer token, a request id, and its
   active locale.
2. The router dispatches to a handler in `src/http/handlers/`.
3. Authentication validates the token and extracts the Firebase UID; every
   stored record is scoped to that UID.
4. Domain logic runs in the handler or in `src/health_intelligence/`.
5. Data is read or written through the PostgreSQL connection.
6. `src/localization.rs` resolves human-readable text for `id` or `en` while
   machine ids stay stable.
7. The response returns JSON with the localized copy, stable ids, and safety
   disclaimers.

## Health intelligence

- `vitals.rs`: blood pressure, glucose, oxygen, temperature, hemoglobin.
- `risk.rs`: cardiovascular and metabolic screening signals.
- `symptoms.rs`: symptom catalog mapped to body systems and organs, weighted
  condition matching, red-flag override, urgency, and recommendations.

Medical output is screening and education, not diagnosis. The system never
claims to examine an organ or measure blood by itself; it only uses values
that a device, laboratory, wearable, or user supplied.

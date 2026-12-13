# Settings content API design

## Intent

Provide the mobile settings feature screens with structured, bilingual content
from the backend database. The mobile app requests one settings page at a time
with its active locale and falls back to its bundled copy only when the backend
is unavailable.

## Contract

- `GET /api/v1/content/settings`
- Optional query: `page=profile|settings|account|notifications|health|privacy|help`
- Locale negotiation: `?locale=id|en`, then `Accept-Language`, then `id`.
- Response:

```json
{
  "locale": "id",
  "fallback": false,
  "version": "settings-v1",
  "items": [
    {
      "key": "account.hero",
      "page": "account",
      "section": "overview",
      "contentType": "hero",
      "title": "...",
      "subtitle": "...",
      "body": "...",
      "points": [{"title": "...", "body": "..."}],
      "sortOrder": 10
    }
  ]
}
```

## Storage

`localized_content` stores one row per stable content key and locale. `points`
are JSONB objects so paragraphs and numbered guidance remain structured without
forcing the mobile client to parse prose. A unique `(content_key, locale)`
constraint makes the repeatable seeder safe.

## Security and failure behavior

- Settings copy is non-sensitive and publicly readable; user health data
  remains behind existing authentication.
- The endpoint only selects explicit content columns and never interpolates
  user input into SQL.
- Unknown or missing locale content falls back to Indonesian rows and reports
  `fallback: true`.
- The mobile app renders a localized bundled fallback when the request fails.

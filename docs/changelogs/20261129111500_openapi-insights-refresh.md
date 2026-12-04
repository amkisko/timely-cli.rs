# OpenAPI Insights refresh and time-entry fields

## Participants

Andrei Makarov (@amkisko)

## Intent

Refresh the vendored Timely OpenAPI copy after upstream Insights endpoints changed,
wire CI to detect drift, and expose `billable` / `external_id` on curated time-entry
create and update.

## OpenAPI

- Command: `ruby scripts/update-openapi.rb --write` (succeeded 2026-11-29).
- Embedded operations: 94 (`EMBEDDED_OPERATION_COUNT`).
- Added: `getInsightsBreakdown`, `getInsightsEngagements`, `getInsightsSummary`,
  `getInsightsUtilisation`.
- Removed: `getInsights`, `updateInsightsSettings`.
- `make check-openapi` and CI run `ruby scripts/update-openapi.rb --check`.

## Curated API

- `timely api time-entries create|update` accept `--billable` and `--external-id`.
- MCP schemas `timely_create_time_entry` / `timely_update_time_entry` match.

## Docs

- `docs/supported-features.md` notes Insights via `timely call` / OpenAPI MCP tools.

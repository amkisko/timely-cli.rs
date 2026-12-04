# Supported features

Timely CLI covers the public Timely REST API through curated `timely api`
commands, OpenAPI `timely spec` / `timely call`, raw HTTP, batch plans, local
export, and an MCP server. The vendored OpenAPI document is refreshed from
https://developer.timely.com (`ruby scripts/update-openapi.rb --write`).

Run `timely spec summary` for embedded operation and schema counts. Regenerate
`tmp/api_spec.md` with the same script when reviewing upstream changes.

## Coverage matrix

- Account / me: `timely api me`; MCP `timely_me` and generated `timely_openapi_*`. Uses `TIMELY_ACCOUNT_ID` or response
  default.
- Clients: `clients list`, `clients get`; MCP list + get; generated OpenAPI tools.
- Teams: list, get, search, create, update, delete; MCP same; generated OpenAPI tools.
- Projects: list, get, create, update, delete, archive, unarchive; MCP same; generated OpenAPI tools; destructive
  confirm on TTY.
- Users: `users list`, `users get`; MCP list + get; generated OpenAPI tools.
- Labels: `labels list`, `labels get`; MCP list + get; generated OpenAPI tools.
- Tasks: `tasks list`, `tasks get`; MCP list + get; generated OpenAPI tools.
- Time entries / hours: list, get, create, update, delete; MCP same; generated OpenAPI tools; filters for day, since,
  upto, pagination; create/update accept `--billable` and `--external-id`.
- Timers: `time-entries start`, `time-entries stop` on existing entries; MCP start + stop; generated OpenAPI tools.
- Permissions: `permissions current`, `permissions user`; MCP current + user; generated OpenAPI tools.
- Reports: summary, filter, events, by-*; MCP `timely_reports_*`; generated OpenAPI tools; date and id filters.
- Insights: no curated `api` command; use `timely call getInsightsSummary|Breakdown|Engagements|Utilisation`
  or MCP `timely_openapi_*`. Upstream replaced `getInsights` / `updateInsightsSettings`.
- Experimental Memory API: `api experimental memory ...`; MCP `timely_experimental_memory_*`; undocumented upstream.
- Local Memory DB: `memory ...` (macOS, default build); MCP `memory_*`; `--no-default-features` omits reader.
- Raw HTTP: `api raw`; MCP `timely_request`; path may use `{account_id}`.
- OpenAPI by ID: `call`, `request`; MCP `timely_openapi_<operationId>` for all operations; needs vendored spec.
- Auth snapshot: `auth export` (redacted fingerprints only).
- Workspace snapshot: `timely export` (accounts + first-account clients/projects).
- Batch scripting: `timely batch` (JSON plan; not for state-changing auth).
- MCP transport: `timely mcp serve` (stdio JSON-RPC, long-running).

## Service API documentation

- Source: https://developer.timely.com (OpenAPI 3.1).
- Embedded copy: `timely_lib/openapi/openapi.json` (gzip into the binary at build time).
- Update: `make update-openapi` or `ruby scripts/update-openapi.rb --write`.
- Inspect: `timely spec summary`, `timely spec operations [--tag ...]`, `timely spec schemas`.
- Invoke: `timely call <operationId> ...` or MCP `timely_openapi_<operationId>`.

Curated templates mirror the most common workflows; anything else remains available
via `timely call`, `timely request`, or `timely api raw`.

## Destructive actions

Deletes (time entries, teams, projects) and project archive/unarchive prompt on
a TTY unless `--yes` is set. Use `--dry-run` to preview without calling the API.
Non-interactive use must pass `--yes`.

## Batch and export

- Batch: JSON array of `{"args":["subcommand",...]}`; supports `spec`, `api`, `auth status`, and other data commands.
  Excludes nested batch, `export`, `mcp serve`, credential-changing `auth` / `config set`.
- Export: offline JSON snapshot after auth; does not replace Timely's hosted API.

## MCP

`timely mcp serve` exposes curated Timely tools, optional Memory tools (default
feature), `timely_request`, and one tool per OpenAPI `operationId` when the
embedded spec is present. Tool list matches `api_templates` plus generated entries.

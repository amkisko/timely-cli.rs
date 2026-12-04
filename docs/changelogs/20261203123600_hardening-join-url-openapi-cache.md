# Hardening: URL join, file-cred settings, OpenAPI cache

## Participants

Andrei Makarov (@amkisko)

## Intent

Close high-severity audit holes on request URL construction and credential
backend selection, and cut OpenAPI index cost on the warm path after the
dependency disposition sweep.

## Changes

- `join_url`: reject absolute (case-folded), backslash, `..`, non-`/` paths;
  require same origin as base.
- `fill_path_params`: reject path-injection characters in values.
- File credential store: require opt-in before writing `settings.json`; set
  backend only after a successful store.
- `openapi::operations`: OnceLock + `&'static [Operation]`; `operation(id)`
  HashMap lookup for call/MCP.
- Add `deny.toml` (license allowlist including CDLA-Permissive-2.0).
- Pressure ceilings rewritten; warm `openapi_p95_us` floor 1µs; propose keeps
  a 1µs floor for zero warm-path timers.

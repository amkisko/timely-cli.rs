# OpenAPI refresh and supported-features matrix

## Intent

Align the embedded Timely OpenAPI copy with https://developer.timely.com and document
which curated CLI/MCP surfaces exist for clients through export/batch.

## OpenAPI

- Command: `ruby scripts/update-openapi.rb --write` (succeeded 2026-11-07).
- Embedded operations: 92 (`timely spec summary`).
- Constant `EMBEDDED_OPERATION_COUNT` in `timely_lib/src/openapi.rs` guards drift.

## Documentation

- Added `docs/supported-features.md` (coverage matrix + service API notes).
- README links the matrix and expands API/report/batch examples.

## Pressure

- `timely/examples/pressure_bench.rs` adds `openapi` stage (gzip decompress + operation index).
- Binding primary series: `openapi_p95_us`.

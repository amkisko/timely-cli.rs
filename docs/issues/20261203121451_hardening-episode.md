# Hardening episode — post disposition sweep

- **started_at:** 2026-12-03T12:14:00Z
- **finished_at:** 2026-12-03T12:36:00Z
- **repository revision:** working tree (dependency audit + OpenAPI refresh + prayers)
- **machine class:** darwin arm64, local only, network `not_in_scope`
- **binding:** `benchmarks/binding.md`
- **Memory probe:** `process_lifetime`
- **QA:** `make qa` pass; `cargo deny check` pass (added `deny.toml`)

## Participants

Andrei Makarov (@amkisko)

## Disposition handoff

See `docs/reviews/20261203121000_dependency-audit.md` (reqwest 0.13, rusqlite 0.43,
chrono absorb, PKCE absorb).

## Engineering-audit candidates

Full ranked findings: `docs/reviews/20261203123600_engineering-audit.md`.

### Applied this episode

- `join_url` harden (case / `\\` / `..` / origin); `fill_path_params` reject injection
- file-cred opt-in before `settings.json` write
- `operations()` OnceLock + `&'static [Operation]`; `operation(id)` HashMap index
- `deny.toml` (+ CDLA-Permissive-2.0, private ignore)
- pressure probe: render/resolve capacity, lock `BufWriter`
- propose: 1µs floor for `*_us` series (warm OpenAPI path reports 0)

### Open (follow-up)

- dry-run on all mutating `Api::send` paths
- CWD `.env` base-url trust boundary
- refresh-token persist / lock
- MCP bounds + write opt-in
- default HTTP timeouts
- delivery-budget CI for release binary (`aws-lc-sys` size)

## Pressure cooker

Primary series start: **`openapi_p95_us`** (after cache, floor-bound). Later cycles moved to
`render_p95_us` / `resolve_p95_us` / `lock_p95_us` / ceiling hygiene.

| # | Primary series | Change | Prove |
| --- | --- | --- | --- |
| 1 | `openapi_p95_us` | OnceLock cache of built operations | pass (gate pre-tighten) |
| 2 | `openapi_p95_us` | return `&'static [Operation]` (no clone) | pass |
| 3 | `openapi_p95_us` | `operation(id)` HashMap index for call/MCP | pass |
| 4 | `render_p95_us` | `Vec::with_capacity` in pressure render loop | pass |
| 5 | `resolve_p95_us` | resolve rows `with_capacity` + `clear` | pass |
| 6 | `lock_p95_us` | `BufWriter` + flush on lock stage | pass |
| 7 | `openapi_p95_us` | propose 1µs floor when warm path is 0 | pass |
| 8 | (ceilings) | fresh propose without previous-min trap | pass |
| 9 | (gate) | `PRESSURE_SAMPLES=3` ladder 10/50/200 | pass |
| 10 | (gate) | remeasure gate after ceiling write | pass (`20261203123550_pressure.json`) |

## Calibrate / gate

- Calibrate: `ruby benchmarks/pressure.rb --calibrate` → pass
- Gate: `PRESSURE_LOADS=10,50,200 PRESSURE_SAMPLES=3 ruby benchmarks/pressure.rb --gate` → pass
- Ceilings: `benchmarks/ceilings.json` (openapi warm path ~0µs; floor 1)

## Stop criteria

- N ≥ 10: yes
- Gate green: yes
- High-confidence first-party openapi candidates left: none on this probe
  (remaining audit items are correctness/security, not this series)

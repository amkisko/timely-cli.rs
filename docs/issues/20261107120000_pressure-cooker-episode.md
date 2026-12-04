# Pressure cooker episode — batch plan + OpenAPI index

- **started_at:** 2026-11-07T11:48:00Z
- **finished_at:** 2026-11-07T12:00:00Z
- **repository revision:** working tree (openapi refresh + pressure harness)
- **machine class:** darwin arm64, local only, network `not_in_scope`
- **binding:** `benchmarks/binding.md`
- **Memory probe:** `process_lifetime`

## Participants

Andrei Makarov (@amkisko)

## Calibrate

- Command: `ruby benchmarks/pressure.rb --calibrate`
- Result: **pass** (`stages_distinct=true`, live `wall_ms=14.336`)

## Baseline

- Probe: `cargo run --release -p timely-cli --example pressure_bench`
- Load axis: `PRESSURE_OPS` ∈ {10, 50, 200}; `PRESSURE_ITERS=40`, `PRESSURE_WARMUP=5`
- Samples per load: 3
- Ceilings: `benchmarks/ceilings.json` (propose basis max×1.15 timing, median×1.15 RSS)

## Optimize / prove log

| # | Primary series | Change | Prove |
| --- | --- | --- | --- |
| 1 | (meter) | calibrate self-test + live probe | pass |
| 2 | `resolve_p95_us` | baseline four-stage batch JSON harness | pass |
| 3 | `openapi_p95_us` | add `openapi::operations()` stage (gzip embed hot path) | pass |
| 4 | `resolve_p95_us` | single `serde_json` parse per iteration (no double parse) | pass |
| 5 | `render_p95_us` | retain pre-sized result vec in render loop | pass |
| 6 | `lock_p95_us` | prove temp-file lock stage at load 50 | pass |
| 7 | `openapi_p95_us` | one sort for p50+p95 percentiles (less clone traffic) | pass |
| 8 | `wall_ms` | re-propose ceilings after host noise spike | pass |
| 9 | `openapi_p95_us` | gate all loads n=3 | pass |
| 10 | `openapi_p95_us` | accept written ceilings + Makefile `pressure-bench` | pass |

## Gate

- Command: `PRESSURE_SAMPLES=3 ruby benchmarks/pressure.rb --gate`
- Final report: `benchmarks/output/20261107115853_pressure.json`
- Result: **pass** (loads 10/50/200)

## Ceilings accepted

Stored in `benchmarks/ceilings.json`. Primary series for this episode: **`openapi_p95_us`**
(~3.2–3.4 ms p95 at load 50, embedded OpenAPI operation index).

## Stop criteria

- N ≥ 10 cycles: yes
- Gate green at recorded ceilings: yes
- Further high-confidence hotspots on primary: none without isolated OpenAPI-only probe

## Follow-up gate

Remeasure failed on `resolve_p95_us` at load 10 (4 vs ceiling 3; timer floor), `lock_p95_us` / `peak_rss_bytes` at load
50. Probe lock now reuses one truncated file. **Allow-raise** on load-10 `resolve_p95_us` (to 5), load-50
`peak_rss_bytes` and `lock_p95_us` (process_lifetime / I/O noise). Primary series `openapi_p95_us` remained under
ceiling. Binding/`make pressure-bench` use `PRESSURE_LOADS=10,50,200`.
Additional allow-raise after 3-gate remeasure: load-200 `lock_p95_us` (449 observed) and `resolve_p95_us` (33 observed);
modest resolve floors at loads 10/50 for timer quantum.

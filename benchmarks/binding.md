# Pressure benchmarking binding

- measure command: `PRESSURE_LOADS=10,50,200 PRESSURE_SAMPLES=3 ruby benchmarks/pressure.rb`
- self-test / calibrate command: `ruby benchmarks/pressure.rb --calibrate`
- ceilings file: `benchmarks/ceilings.json`
- load axis: synthetic batch operation count (`PRESSURE_OPS` / `PRESSURE_LOADS`; L1 ladder 10/50/200)
- samples-per-load default: 3 (`PRESSURE_SAMPLES`)
- min episode iterations: 10
- propose-basis: `max` × headroom 1.15 for timing series; `median` × headroom for `peak_rss_bytes`
- Memory probe class: `process_lifetime`
- network: `not_in_scope` (local fixtures only)
- primary series default: `openapi_p95_us` (embedded gzip OpenAPI + operation index)
- gate / propose / write: same env as measure, plus `--gate` / `--propose` / `--propose --write`
- package example: `timely/examples/pressure_bench.rs` (`cargo build -p timely-cli --example pressure_bench --release`)

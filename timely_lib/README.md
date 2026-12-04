# timely_lib

Timely API client library for Rust. Auth helpers, home config, OpenAPI-backed
operation index, and optional local Memory DB reader (macOS).

The `timely` CLI in this repository depends on this crate
([`timely-cli`](https://crates.io/crates/timely-cli) on crates.io).

## Install

```toml
[dependencies]
timely_lib = "0.2"
```

Without Memory / SQLite:

```toml
timely_lib = { version = "0.2", default-features = false }
```

## Docs

- API docs: <https://docs.rs/timely_lib>
- Repository: <https://github.com/amkisko/timely-cli.rs>
- Upstream OpenAPI: <https://developer.timely.com>

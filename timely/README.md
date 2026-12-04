# timely-cli

Timely API command-line client, MCP server, and optional local Memory reader
(macOS). Binary name is `timely`.

## Install

```bash
cargo install timely-cli --locked
# smaller binary without Memory:
cargo install timely-cli --locked --no-default-features
```

On Linux, install `libdbus-1-dev` and `pkg-config` for Secret Service
(libsecret). Prefer OS keychain or 1Password over plain credential files.

## Library

Shared client code lives in [`timely_lib`](https://crates.io/crates/timely_lib).

## Links

- Repository: <https://github.com/amkisko/timely-cli.rs>
- Changelog: <https://github.com/amkisko/timely-cli.rs/blob/main/CHANGELOG.md>
- Supported features: <https://github.com/amkisko/timely-cli.rs/blob/main/docs/supported-features.md>

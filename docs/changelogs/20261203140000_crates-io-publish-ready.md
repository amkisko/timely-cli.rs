# crates.io publish readiness

## Participants

Andrei Makarov (@amkisko)

## Intent

Align timely-cli with scout-cli publish practices so `timely-cli` and
`timely_lib` can be released to crates.io safely.

## Changes

- Package metadata: keywords, categories, rust-version, documentation URLs,
  package READMEs under `timely/` and `timely_lib/`.
- `timely_lib` dependency uses path + version via `[workspace.dependencies]`.
- `usr/bin/release`: fmt, clippy, OpenAPI `--check`, test, clean worktree,
  changelog version gate, publish lib then CLI, tag, push, gh release.
- Makefile: `clean`, `release` (runs release binary then `make clean`).
- Root README documents `cargo install timely-cli`.

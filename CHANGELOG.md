# CHANGELOG

## Unreleased

## 0.3.0 (2026-12-04)

- BREAKING: Refresh vendored Timely OpenAPI to 94 operations. Insights now use
  summary, breakdown, engagements, and utilisation tools; `getInsights` and
  `updateInsightsSettings` are gone upstream.
- Add `--billable` and `--external-id` to `timely api time-entries create` and
  `update` (MCP schemas match).
- Require `TIMELY_ALLOW_FILE_CREDENTIALS=1` with `--use-file`; do not write
  `settings.json` until the file backend is accepted.
- Harden `join_url` and `fill_path_params` against absolute/case-folded hosts,
  backslashes, `..` segments, and path-parameter injection.
- Cache OpenAPI operations in process (`OnceLock`) and resolve by id via
  `operation(id)`.
- Prepare crates.io publish for `timely-cli` and `timely_lib` (`make release`,
  package READMEs, path+version dependency, `deny.toml`).
- Dependency audit: `reqwest` 0.13, `rusqlite` 0.43, security lockfile bumps;
  drop CLI `chrono` and duplicate crypto crates in favor of `timely_lib`
  helpers.
- Retighten pressure ceilings after OpenAPI warm-path cache (1µs `*_us` floor).

## 0.2.0 (2026-11-08)

- Refresh vendored Timely OpenAPI (92 operations) from https://developer.timely.com.
- Add [supported-features](docs/supported-features.md) matrix for API, MCP, batch, and export.
- Add pressure harness (`benchmarks/pressure.rb`) with OpenAPI gzip indexing stage.
- Add `timely export [--file]` local JSON snapshot (accounts + first-account clients/projects).
- Fix OAuth CLI test compile after adding `use_file` to `OauthCommand`.
- Split oversized `secrets` and `cli_commands` modules to satisfy the QA file
  size gate; wrap long README lines; exclude pray-managed community docs from
  that scan.
- Restrict opt-in plain credential files to owner-only Unix modes (`0600` /
  directory `0700`).
- Document `--no-default-features` install for builds without Memory.
- Make the local Memory reader optional for smaller builds that do not need it.
- Embed the OpenAPI document as gzip instead of raw JSON to shrink the release
  binary.

## 0.1.1 (2026-07-25)

- Shrink the release binary with thin LTO, symbol stripping, and a single codegen unit.

## 0.1.0 (2026-07-18)

- Add Timely API CLI with curated `api` commands for clients, teams, projects,
  users, labels, tasks, time entries, timers, permissions, and reports.
- Add `auth` for password-manager sources, token files, OAuth, and redacted
  `auth export`.
- Add `TIMELY_HOME` config (`config.env` / `config.local.env`) and
  `timely config` for non-secret defaults such as OAuth client id, account id,
  base URL, timeout, output, and profile.
- Add local Memory reader commands (`memory status`, `apps`, `recent`, `search`,
  `export`) on macOS.
- Add MCP server over stdio (`mcp serve`) with Timely and Memory tools.
- Add `--json` / `--plain` output modes and environment overrides.
- Add shell completions and man page generation.

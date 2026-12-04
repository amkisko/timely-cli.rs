# timely-cli.rs

[![Test Status][test-badge]][test-workflow]

[test-badge]: https://github.com/amkisko/timely-cli.rs/actions/workflows/test.yml/badge.svg
[test-workflow]: https://github.com/amkisko/timely-cli.rs/actions/workflows/test.yml

Rust CLI and MCP server for the Timely API, with a local Memory reader for
macOS.

## Install

On Linux, install `libdbus-1-dev` and `pkg-config` for Secret Service
(libsecret; D-Bus encrypted via `crypto-rust`).

```sh
cargo install timely-cli --locked
# omit Memory (smaller binary):
cargo install timely-cli --locked --no-default-features
# from a checkout:
cargo install --path timely --locked
# from git:
cargo install --git https://github.com/amkisko/timely-cli.rs --package timely-cli --locked
```

Release (maintainers): `make release` runs checks, publishes `timely_lib` then
`timely-cli` to crates.io, tags, and runs `make clean`.

[bmx](https://github.com/amkisko/bmx.rs) installs, builds, and runs software
from source repositories.

```sh
bmx install amkisko/timely-cli.rs
```

## QA

```sh
make qa
# or: scripts/qa.sh
```

The QA test enforces first-party file limits: fewer than 300 lines, less than
32 KB, and no line longer than 120 characters.

## Home config (`TIMELY_HOME`)

By default the CLI reads non-secret defaults from
`~/.config/timely/config.env` (XDG), or legacy `~/.timely/config.env` when that
directory already exists and the XDG path does not. Set `TIMELY_HOME` to use
another directory. Optional `config.local.env` in the same directory overrides
`config.env`. Project-level `.timely.env` or `.env` in the current working
directory can also supply allowlisted `TIMELY_*` keys.

Configuration precedence (highest first):

1. Command-line flags
2. Process environment variables
3. `config.local.env` in the Timely config directory
4. `config.env` in the Timely config directory
5. `.timely.env` or `.env` in the current working directory

Copy [config.env.example](config.env.example) as a starting point:

```sh
mkdir -p ~/.config/timely
cp config.env.example ~/.config/timely/config.env
# edit ~/.config/timely/config.env
```

```sh
timely config path
timely config list
timely config get oauth.client_id
timely config set oauth.client_id YOUR_CLIENT_ID
timely config unset oauth.client_id
```

Friendly keys map to env vars:

- `oauth.client_id` → `TIMELY_CLIENT_ID`
- `oauth.redirect_uri` → `TIMELY_REDIRECT_URI`
- `account.id` → `TIMELY_ACCOUNT_ID`
- `api.base_url` → `TIMELY_BASE_URL`
- `http.timeout` → `TIMELY_TIMEOUT`
- `output` → `TIMELY_OUTPUT`
- `profile` → `TIMELY_PROFILE`
- `debug` → `TIMELY_DEBUG`
- `no_color` → `TIMELY_NO_COLOR`
- `memory.db` → `TIMELY_MEMORY_DB`

`timely config set` writes to `config.env` only. Tokens, refresh tokens, and
OAuth client secrets are rejected; store those with `auth` or a password
manager.

## Auth

Confidential storage defaults to the OS keychain. Plain files are opt-in
(`--use-file` on `auth token`, `auth source`, or `auth oauth`). `settings.json`
in `TIMELY_HOME` records the backend; legacy plain files migrate on first use.

Prefer a password manager or a token file so the secret stays out of shell history:

```sh
timely auth source onepassword --account my --reference op://Vault/Timely/token
timely auth source bitwarden --item timely-api-token
timely auth sink --from-profile onepassword --item Timely --field token
timely auth run-with -- curl -H "Authorization: Bearer $TIMELY_TOKEN" ...
timely auth token --token-file ~/.config/timely/token
```

1Password auto-runs `op signin --raw` without `OP_SESSION*`; Bitwarden needs
`bw unlock`. Status/export report `keyring_backend` and credential fields.

Inline `--token` still works when needed:

```sh
timely auth token --token "$TIMELY_TOKEN"
```

Run OAuth authorization-code flow:

```sh
timely auth oauth \
  --client-id "$TIMELY_CLIENT_ID" \
  --client-secret-file ~/.config/timely/client-secret
```

Default redirect is out-of-band (`urn:ietf:wg:oauth:2.0:oob`): the CLI prints
the authorize URL, then prompts for the code Timely shows after approval. Pass
`--open` to launch a browser, or set `--redirect-uri` to a loopback URL such as
`http://127.0.0.1:8765/callback`. Credentials land in the platform keyring and
refresh automatically. `account_id` is resolved when possible and written to
`.env` or `TIMELY_ENV_FILE` when either file is available.

Export a redacted snapshot of local auth state (keyring fingerprints, env key
presence, process cache). Secrets are never printed:

```sh
timely auth export
timely auth export --file ~/timely-auth-export.json
```

Write a local API snapshot (accounts plus the first account's clients and projects lists):

```sh
timely export
timely export --file ~/timely-snapshot.json
```

## Supported features

See [docs/supported-features.md](docs/supported-features.md) for CLI, MCP, batch,
export, and OpenAPI coverage (`make update-openapi`).

## API command templates

Use the curated `api` surface for day-to-day work:

```sh
timely api me
timely api clients list --query limit=20
timely api teams list --query limit=20
timely api teams search --query engineering
timely api teams create --name "Platform" --user-id 1 --lead-user-id 1
timely api projects list --query limit=20
timely api projects create --name "Website Redesign" --rate-type project \
  --team-id 3 --required-label-id 8 --user-rate 12=150
timely api projects archive 42 --yes
timely api users list --query limit=20
timely api users get 123
timely api labels list
timely api tasks list --query limit=20
timely api tasks get 456
timely api permissions current
timely api reports summary --since 2026-05-01 --until 2026-05-31
timely api reports events --since 2026-05-01 --until 2026-05-31
timely api reports by-team --since 2026-05-01 --until 2026-05-31
```

Time entries:

```sh
timely api time-entries list --day 2026-05-28
timely api time-entries create --project-id 456 --day 2026-05-28 --hours 1.5
timely api time-entries update 789 --note "Code review" --minutes 45
timely api time-entries start 789
timely api time-entries stop 789
timely api time-entries delete 789 --yes
timely api time-entries delete 789 --dry-run
```

On a TTY, delete and archive prompt for confirmation unless `--yes` is passed.
When stdin is not a TTY, pass `--yes` (or `--dry-run` to preview).

Experimental private Memory API mode is also available on a best-effort basis:

```sh
timely api experimental memory accounts
timely api experimental memory identity
timely api experimental memory linked-entries --day 2026-05-28
timely api experimental memory request get /1.1/identity.json
```

These endpoints are undocumented and may break without notice.

Raw requests are still available:

```sh
timely api raw get /1.1/{account_id}/projects --query page=1 --query per_page=100
```

## Memory integration

Inspect the local Memory database:

```sh
timely memory status
timely memory apps --limit 20
timely memory recent --limit 10
timely memory search "README.md" --limit 10 --include-details
timely memory export --limit 1000 --include-details
timely memory export --app Code --since 2026-01-01T00:00:00Z --file ~/memory.json
```

Override the default Memory database path with `--db-path` or
`TIMELY_MEMORY_DB`. Export allows up to 10000 rows (default 1000) and writes
pretty JSON to stdout, or to `--file` (`-` means stdout).

## Output

Interactive terminals default to human-readable tables. Piped or scripted
invocations default to compact JSON. Force a mode with:

```sh
timely api me --json
timely api me -o json
timely api me -o plain
timely api me --plain
```

## Environment

Primary knobs: `TIMELY_HOME`, `TIMELY_TOKEN`, `TIMELY_CLIENT_ID`,
`TIMELY_CLIENT_SECRET`, `TIMELY_REDIRECT_URI`, `TIMELY_REFRESH_TOKEN`,
`TIMELY_ACCOUNT_ID`, `TIMELY_PROFILE`, `TIMELY_BASE_URL`, `TIMELY_OUTPUT`,
`TIMELY_TIMEOUT`, `TIMELY_DEBUG`, `TIMELY_NO_COLOR`, `TIMELY_ENV_FILE`,
`TIMELY_MEMORY_DB`. Also honors `NO_COLOR`, `FORCE_COLOR`, `PAGER`,
`COLUMNS`, and `LINES`. Run `timely config list` for the mapped keys.

## MCP

Run the MCP server over stdio:

```sh
timely mcp serve
```

The server exposes:

- `timely_request` for raw authenticated Timely API calls
- curated `timely_*` tools for clients, teams, projects, users, labels,
  tasks, time entries, timers, permissions, reports, and experimental
  private Memory access
- `memory_*` tools for local Memory queries and `memory_export_entries`
- generated `timely_openapi_<operationId>` tools when a vendored OpenAPI file is present

## Development

- Format: `cargo fmt --all`
- Lint: `make lint` (fmt check, clippy, OpenAPI script syntax)
- Tests: `cargo test --workspace`
- Full gate: `make qa` (or `scripts/qa.sh`)

## Repository layout

- `timely_lib` — Timely API client, auth, home config, Memory DB, OpenAPI helpers
- `timely` — CLI binary (`timely`) and MCP server
- `config.env.example` — template for `TIMELY_HOME/config.env`
- `scripts/` — QA gate and OpenAPI update
- `.github/workflows` — CI (test, Scorecard)

## Contributing

Bug reports and pull requests are welcome on GitHub at
https://github.com/amkisko/timely-cli.rs

See [CONTRIBUTING.md](CONTRIBUTING.md) for policy. Pull requests should include
tests for affected behavior and a changelog note when user-facing.

## Security

If you discover a security vulnerability, report it responsibly. Do not open a
public issue. See [SECURITY.md](SECURITY.md).

## License

MIT — see [LICENSE.md](LICENSE.md).

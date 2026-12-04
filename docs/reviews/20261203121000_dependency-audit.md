# Dependency audit (disposition sweep applied)

Depth: advisories (`cargo deny check advisories`) + registry latest for
direct deps + usage scan. Partial OSINT (no per-crate GitHub activity pass).

Commands: `cargo deny check advisories`, crates.io API version compare,
call-site grep under `timely/` and `timely_lib/`.

## Disposition

### Upgrade (applied)

- `reqwest` 0.12 → 0.13 (`json`, `form`, `query`, `rustls`) — TLS stack + scout alignment
- `rusqlite` 0.40 → 0.43 — pulls `libsqlite3-sys` 0.40 (RUSTSEC-2026-0459)
- lockfile: `url` 2.5.9, `tokio` 1.54.1, `rustls` 0.23.47, `rustls-webpki` 0.103.17
  (and related patch bumps via `cargo update`)

### Absorb (applied)

- `chrono` — only `Utc::now().to_rfc3339()` in export; replaced with
  `timely_lib::util::now_rfc3339` (stdlib `SystemTime`)
- CLI direct `base64`, `sha2`, `getrandom` — OAuth PKCE/state moved to
  `timely_lib::util::{random_url_safe_token, pkce_s256_challenge}`

### Remove (applied)

- CLI manifests no longer declare `chrono`, `base64`, `sha2`, `getrandom`
  (capability covered by lib helpers / gone)

### Keep

- `keyring` 3.x — major 4.x deferred (API migration not required for advisories)
- `base64` 0.22 in lib — patch-level OK; 0.23 not blocking
- `tiny_http`, `open`, `tempfile`, `heck`, `flate2`, `thiserror`, `anyhow`,
  clap family — in use; patch/minor via lockfile update where available
- `assert_cmd` / `predicates` — dev only, current

### Replace

- none this pass

## Advisories after apply

`cargo deny check advisories` → ok (was failing on url, webpki-roots, rustls*,
tokio unsound, libsqlite3-sys, chrono unmaintained).

## Notes

- reqwest 0.13 drops `webpki-roots` for `rustls-platform-verifier` under the
  `rustls` feature used here.
- Next optional: `keyring` 4.x impact pass; `base64` 0.23 when convenient.

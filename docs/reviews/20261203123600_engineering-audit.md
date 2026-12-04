# Engineering audit — timely-cli.rs (hardening episode)

Read-only pipeline audit after dependency disposition sweep. Product fixes from
this pass are listed under Applied; remaining items stay open.

**Control structure:** argv / batch / MCP / CWD env → CLI → OS keyring /
`settings.json` / Timely API / SQLite Memory / OAuth loopback.
Common mode: one bearer token.
Independent safety vs mutation path: `confirm::guard` only covers curated deletes.

## Applied this episode

| # | Severity | Location | Fix |
| --- | --- | --- | --- |
| 1 | High | `util::join_url` | Reject case-folded absolute URLs, `\\`, `..`, non-`/` paths; require same origin |
| 13 | Med | `util::fill_path_params` | Reject `/ \\ ? # { } %` and controls in values |
| 4 | High | `store_profile_credential` | Opt-in before `settings.json`; set backend after store |
| 14 | Med | `openapi::operations` | OnceLock + `&'static [Operation]`; `operation(id)` index |
| — | QA | `deny.toml` | Licenses allowlist; private ignore; CDLA-Permissive-2.0 |

## Open (ranked)

### High

1. **CWD `.env` sets `TIMELY_BASE_URL` / secrets** — `config` + `runtime_env`.
   Kind: fact. Fix: load routing keys only from `$TIMELY_HOME` / process env;
   require https unless explicit `--base-url`.
2. **`--dry-run` only on curated destructive commands** — `confirm::guard`.
   Kind: fact. Fix: honor dry-run in `Api::send` for non-GET.
3. **OAuth refresh persist** — env path can “succeed” without write; keyring
   persist error aborts after refresh. Kind: fact (+ inference on rotation).
   Fix: retry first; best-effort persist with warning; profile lock.

### Medium

4. MCP: unbounded Content-Length, parse abort, mutations without write gate,
   Memory `db_path`. Fix: size cap, JSON-RPC error without exit, write opt-in.
5. HTTP: no default timeout; chunked body bound after buffer; no 429 backoff.
6. Logout / keyring errors report success or “not configured” on access fail.
7. Default account = first account; export exits 0 with partial `errors`.
8. OAuth bind after browser open; `error=` callback waits full timeout.
9. Credential / `.env` re-read per `send` (batch amplification).
10. Memory export silent 10k truncate; LIKE full scan; multi-copy JSON.
11. Batch: per-op global flags ignored; identical `needs_api` branches.
12. `aws-lc-sys` binary size vs old ring budget; dual `base64` majors.

### Low

13. Eager `Client` + multi-thread runtime for offline commands.
14. `TimelyError::classify_message` substring mapping.
15. `auth token` stores unverified token.
16. Generated dead `Api` methods; MCP OpenAPI tool duplication.

## Coverage

**Missing:** refresh/retry mock; `join_url`/`fill_path_params` injection (now
partially added); `settings.json` after rejected file store (added); MCP;
Memory real schema; multi-account export exit; batch mock API.

**Futile:** keyring native skip-on-failure; openapi sort tautology; dry-run tests
only for curated deletes; pressure `cpu_ms ≈ wall_ms`.

## Pressure handoff

Episode `docs/issues/20261203121451_hardening-episode.md`: N=10, gate green,
ceilings rewritten. Primary openapi warm path ~0µs after OnceLock.

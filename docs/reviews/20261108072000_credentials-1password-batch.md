# Credentials: 1Password, unlock, batch

## Participants

Andrei Makarov (@amkisko)

## Current storage

Default: platform keyring (`keyring` crate). File backend needs
`TIMELY_ALLOW_FILE_CREDENTIALS=1` plus `--use-file` (not presence-gated).
Secret managers via `timely auth source onepassword|bitwarden|keepass`.

## 1Password

Native `op read` / item get / create-edit. Auto `op signin --raw` when no
`OP_SESSION*`. Prefer vault or keyring so unlock proves human presence.

## Fingerprint / unlock

- 1Password biometric for `op`
- macOS Keychain may prompt (password / Touch ID) on keyring read
- Bitwarden: `bw unlock` once per shell session
- Plain files do not satisfy presence; blocked without the escape hatch

## Batching

`timely batch` builds one `Api` and runs operations in-process. Unlock
1Password or keyring before the batch so prompts do not repeat mid-plan.
Ruby: `op run -- timely batch --file plan.json`.

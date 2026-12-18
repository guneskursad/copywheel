# History encryption at rest

Status: approved for implementation (2026-12-18).

## Goal

Clipboard history on disk (`data.json` and every file in `images/`) is unreadable
without a key that lives in the OS credential store. The user sees no change in normal
use: no password prompt, no lock. On macOS the Keychain asks once after each new build
(ad-hoc signature changes the code hash); that is accepted.

Out of scope: app lock / Touch ID, masking passwords in history, AI redaction,
encrypting user-chosen exports (`export_config` stays plain JSON on purpose).

## Threat model

Protects against: copying the data folder, Time Machine / cloud backups, other local
user accounts, accidental sharing of the folder. Does not protect against code running
as the same user that the Keychain trusts. Say this in SECURITY.md.

## File format

```
MAGIC (8 bytes) = b"CWENC1\0\0"
nonce (24 bytes, random per write)
ciphertext = XChaCha20-Poly1305(key, nonce, plaintext, aad = MAGIC)
```

- Key: 32 random bytes (OS RNG via `chacha20poly1305` `getrandom` feature).
- A file is "encrypted" if and only if it starts with MAGIC. Anything else is legacy plaintext.
- Image files keep their `<hash>.png` names; only their bytes change.

## Key storage

- macOS: Keychain generic password via `security_framework::passwords`
  (`get_generic_password` / `set_generic_password`), service `local.copywheel.history`,
  account `history-key`.
- Windows: DPAPI (`CryptProtectData` / `CryptUnprotectData`, current user scope) on the
  32-byte key, blob written to `<data_dir>/history.key` with private-file helpers. Add the
  `Win32_Security_Cryptography` feature to the existing `windows` dependency.
- Other OS: no encryption; keep today's behavior.
  `// shortcut: no key store on this OS, history stays plaintext; add Secret Service when Linux ships.`
- Fetch the key from the store at most once per process; cache it in a `OnceLock`/`Mutex`.
- Key lookup returns three states: `Found(key)`, `Missing`, `Error(reason)` (access denied,
  user cancelled, store unavailable). Never treat `Error` as `Missing`.
- Tests must never touch the real Keychain / DPAPI: make the key source injectable
  (e.g. functions that take `&Key`, plus a test-only override) and test the crypto and
  migration with an in-memory key.

## Load rules (`Store::load_from`)

1. No `data.json` and no encrypted image: if key `Missing`, create and store a new key.
   Start `first_run()` and save encrypted.
2. `data.json` is plaintext: parse it as today. Then get or create the key, re-save
   `data.json` encrypted at once, and encrypt every plaintext file in `images/`.
   If the key store gives `Error`, keep running on plaintext and set `load_notice` to
   "History is not encrypted: the system key store is unavailable." Do not block saving.
3. `data.json` is encrypted:
   - key `Found` and decrypt OK: parse JSON. Only a JSON parse failure after a successful
     decrypt goes through the existing corrupt-data path.
   - key `Missing`, key `Error`, or authentication failure: return `Store::unavailable(...)`
     with a clear notice. Do NOT rename, move, overwrite or delete `data.json`
     (never call `preserve_corrupt_data` here). Saving stays blocked.
4. Never create a new key while any encrypted file (data.json or image) exists. That would
   orphan the old data.
5. `read_only` mode: decrypt only. Never create a key, never migrate, never write.

Image migration: per file, encrypt to a private temp file in `images/`, then `rename` over
the original. Idempotent: skip files that already start with MAGIC. Interrupting it at
any point leaves every file either fully plaintext or fully encrypted.

## Save rules

- `Store::save_to`: serialize, encrypt (when a key is active), then the existing
  private tmp file + rename path. Keep all current permission handling.
- `save_image`: encrypt bytes before writing when a key is active.
- If a key is not active (rule 2 error case or other OS), write plaintext as today.

## Reading images

Add `store::read_image(file: &str) -> io::Result<Vec<u8>>`: resolves via `image_path`,
reads, decrypts when MAGIC is present, returns plaintext PNG bytes as-is for legacy files.
Replace every direct read of an image file:

- `src/store.rs` backup() (`image_path(file).and_then(fs::read)`)
- `src/app.rs` ~746 (undo of deleted image row)
- `src/app/widgets.rs` `load_panel_image` (`image::open(path)` -> `image::load_from_memory`)
- `src/app/panel.rs` ~2159 (macOS multi-item paste)
- `src/watch.rs` `set_clipboard` (`image::open(path)` -> `image::load_from_memory`)
- any other `image_path(...)` read found by `grep -rn image_path src`

`src/store.rs` ~810 (unused image cleanup) only deletes files: leave it.
`watch.rs` dedupe by `path.is_file()` stays correct.

## Code layout

- New module `src/vault.rs`: MAGIC, `Key`, `encrypt`, `decrypt`, `is_encrypted`,
  key store access per platform, key cache. Keep it small; no new traits beyond what the
  test override needs.
- `src/store.rs`: load/save/image changes and migration.
- Call sites listed above.
- `SECURITY.md` and `README.md`: short paragraph on encryption at rest and its limits.

## Tests (in-memory key)

1. encrypt/decrypt round trip; tampered byte -> error; wrong key -> error.
2. Plaintext `data.json` + plaintext image -> after load: both start with MAGIC, a second
   load returns equal store content and `read_image` returns the original bytes.
3. Encrypted `data.json` with key unavailable -> store unavailable, `save_blocked`,
   file bytes unchanged, no `data.json.corrupt-*` created.
4. `read_image` returns legacy plaintext bytes unchanged.
5. Existing tests keep passing (adapt only where they assert on raw file bytes).

## Acceptance gate (same as CI)

```
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
```

Windows code must at least type-check logically; CI builds it. Do not run `cargo xwin`.

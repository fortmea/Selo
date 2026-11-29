# Research: rootshell Installer

## Reuse BariStore's modules

- Decision: copy `apple/`, `device/` (without `jit.rs`), `pairing/`, `rootshell/`, `rt/`,
  `sign/`, `der.rs`, `http.rs`, `log.rs`, `mdns.rs`, `net.rs`, `siphash.rs`, `srp.rs`,
  `state.rs`, `assets/certs/`; drop `app.rs`, `web.rs`, `store.rs`, `icons.rs`, `update.rs`,
  `doctor.rs`. `store::client()` (used by `gsa.rs` for anisette server lists) moves to `http.rs`.
- Rationale: device-proven on rootshell (AGENTS.md facts); same runtime constraints.
- Alternatives: rewrite (months, loses device proof); depend on BariStore as a crate (it is a
  binary with rootshell-wide state, not a library).

## Terminal prompts

- Decision: `stdin().read_line` (works in rootshell, BariStore's `main.rs`); after the password
  line, erase it with `ESC[1A ESC[2K`; choices are numbered lines, answered by number.
- Rationale: no page, no Safari (owner). rootshell's echo of typed text cannot be turned off from
  a WASI program; erasing the line hides it afterwards. Untested on device.

## Pairing code

- Decision: as BariStore: print the code in large digits and post it as a rootshell notification
  (OSC 777), since the user is in Settings when it is needed.

## Selo's App ID

- Decision: always `io.github.fortmea.Selo.<TEAM>`; created when missing; a free team with no
  room stops with the count and the next free date (BariStore's message). No reuse of other apps'
  App IDs: the user decides that in their other tools.

## Delivered certificate

- Decision: `sign::p12::pkcs12(cert.der, key, password, "Selo")` (PBES2 AES-256, HMAC-SHA256 MAC,
  same as feature 001's fixture), password from BariStore's `p12_password()` alphabet, written
  with `Pairing.plist` (`PairingRecord::to_xml`, peer keys included) via
  `services::app_container(session, id, false)` (house_arrest `VendDocuments`) under `/Documents/`.

## Distribution

- Decision: release workflow gets a Rust job (`cargo test`, `cargo build --release --target
  wasm32-wasip1`) uploading `selo-install.wasm` to the same release; `docs/install.sh` downloads
  `releases/latest/download/selo-install.wasm`, else the newest prerelease's (BariStore's
  fallback, GitHub API list), saves `ifconfig` output to `~/.selo/ifconfig.txt`, runs it.
- Rationale: rootshell's `sh` runs `sh -c "$(curl …)"` only (BariStore's finding).

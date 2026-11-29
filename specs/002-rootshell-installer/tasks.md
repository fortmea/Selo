---

description: "Tasks for the rootshell installer"
---

# Tasks: rootshell Installer

**Input**: `/specs/002-rootshell-installer/` (spec, plan, research, contracts/terminal.md)

**Tests**: Required by the constitution (IV): BariStore's module tests that remain, plus driver tests.

## Phase 1: Setup

- [X] T001 Create `core/Cargo.toml` (package and bin `selo-install`, BariStore's dependencies minus `image`, its dev-dependencies and release profile), `core/.cargo/config.toml` (8 MiB wasm stack), copy `assets/certs/` to `core/assets/certs/`; ignore `core/target/` in `.gitignore`
- [X] T002 Copy BariStore's `apple/`, `device/` (no `jit.rs`), `pairing/`, `rootshell/`, `rt/`, `sign/`, `der.rs`, `http.rs`, `log.rs`, `mdns.rs`, `net.rs`, `siphash.rs`, `srp.rs`, `state.rs` into `core/src/`, each file headed "Derived from BariStore (MIT), barismd/BariStore"
- [X] T003 Rename BariStore to Selo in copied code: state home `~/.selo` (`SELO_HOME`), user-facing strings ("Pair with Selo", "Selo"), the mDNS host name; move `store::client()` into `core/src/http.rs`

## Phase 2: Foundational

- [X] T004 Write `core/src/main.rs` skeleton (module list, allocator, panic hook to the log, `rt::block_on(run())`, exit codes) and make `cargo build` and `cargo build --target wasm32-wasip1` compile
- [X] T005 Add `THIRD_PARTY_NOTICES.md` (BariStore MIT notice, its crate list and licences) and update `docs/sources.md`

## Phase 3: User Story 1 - Install Selo with one line (P1) 🎯 MVP

- [X] T006 [P] [US1] Write `core/src/ui.rs`: `say` lines wrapped to 34 columns, `ask_line`, `ask_secret` (erases the echoed line with ESC[1A ESC[2K), `choose` (numbered options, answer by number); tests: wrapping never exceeds 34 columns, choice parsing
- [X] T007 [US1] Write `core/src/install.rs`: `SELO_ID = "io.github.fortmea.Selo"`; `download_selo` (latest release, else newest prerelease, progress); `prepare_and_sign` for one app (device registered, certificate via BariStore's `certificate` with the user's pick, App ID `<SELO_ID>.<TEAM>` created only when missing with the free-team limit message, profile, entitlements, chain, `bundle::sign`); `install_signed`; `deliver` writing `/Documents/Pairing.plist` (`PairingRecord::to_xml`), `/Documents/Certificate.p12` (`p12::pkcs12`, friendly name "Selo"), `/Documents/Certificate.password` through `services::app_container(…, false)`; tests: delivered p12 opens with the delivered password (OpenSSL), pairing XML has the four required keys
- [X] T008 [US1] Driver steps in `core/src/main.rs`: route check → pairing (`flow::run` events shown via `ui`) → Apple sign-in (`gsa::login` with a terminal `CodeAsker`, team choice, `account.save()`) → install → deliver → done (trust reminder on first install)
- [X] T009 [US1] Write `docs/install.sh` per contracts/terminal.md
- [X] T010 [US1] Add a `selo-install` job to `.github/workflows/release.yml`: `cargo test --locked`, `cargo build --release --locked --target wasm32-wasip1`, upload `selo-install.wasm` to the release (created by whichever job runs first; the other uploads)

## Phase 4: User Story 2 - Rescue (P2)

- [X] T011 [US2] In `core/src/main.rs`: try the saved pairing first (`Session::open` within 45 s) and pair only when it fails; try `gsa::resume` first and sign in only when Apple refuses; keep App ID and certificate (already reused by T007)

## Phase 5: User Story 3 - Safe with the account (P3)

- [X] T012 [US3] Test in `core/src/install.rs`: the free-team App ID message names the count and next date; no password is saved by construction: `gsa::Account`, the only thing saved from sign-in, has no password field

## Phase 6: Polish

- [X] T013 Trim: `cargo build --release --target wasm32-wasip1` and `cargo test` with zero warnings, no `#[allow(dead_code)]`; remove what the installer does not use
- [X] T014 Update `AGENTS.md` (status, `core/`, install line), `README.md` (Install section), `specs/roadmap.md` (002 built); device batch in `specs/002-rootshell-installer/quickstart.md`

## Phase 7: After the first device run (2026-11-29)

- [X] T015 [US1] In `core/src/main.rs` `apple()`: with a saved session, ask "Sign Selo with:" the saved email or "Another Apple ID"; the other sign-in overwrites the session only when it works (FR-004)
- [X] T016 [US1] In `core/src/install.rs`: out of free App IDs → list them (end date, on this device), offer the spare ones (no app on the device under them, soonest ending first), save the pick in `~/.selo/selo-id`; `selo_id` prefers Selo's own App ID, then the saved one while listed; tests `free_team_app_id_limit`, `selo_keeps_its_identifier` (FR-005)

- [X] T017 [US1] `choose_app_id`: offer the spare App IDs on every new install, not only out of room; a new App ID stays the first choice (owner, 2026-11-29; roadmap rule)

## Dependencies

Setup → Foundational → US1 (T006 ∥ T007 → T008 → T009, T010) → US2 → US3 → Polish.

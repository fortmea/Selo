# Implementation Plan: rootshell Installer

**Branch**: `002-rootshell-installer` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

## Summary

`selo-install.wasm`, a WASI Preview 1 program for rootshell, derived from BariStore (MIT): its
pairing, tunnel, Apple sign-in, developer-services, signing and install code is copied into
`core/` and trimmed to what the installer uses; a new terminal driver (`main.rs`) and a
one-app install module (`install.rs`) run the sequence: route check → pairing (saved or new) →
Apple session (saved or sign-in) → team → device, certificate, App ID, profile → download
`Selo.ipa` → sign → install → deliver `Pairing.plist`, `Certificate.p12`,
`Certificate.password` into Selo's Documents through house_arrest. `docs/install.sh` (GitHub
Pages) downloads and runs it. The release workflow also builds and attaches the wasm.

## Technical Context

**Language/Version**: Rust 1.97, edition 2021, target `wasm32-wasip1` (host target for tests)

**Primary Dependencies**: BariStore's set minus `image` (no icons): tokio (io-util, sync,
macros), serde/serde_json, plist, base64, hex, rand, uuid, sha1/sha2/hmac/hkdf/pbkdf2, aes/cbc/
aes-gcm/chacha20poly1305, ed25519-dalek, x25519-dalek, num-bigint, rsa, futures-util, zip,
flate2; dev: idevice-srp, smoltcp (as BariStore's tests)

**Storage**: `~/.selo/` in rootshell's Documents (pairing record, Apple session, signing key and
certificate, anisette identity, ifconfig.txt); never the password

**Testing**: `cargo test` on the host (BariStore's module tests that remain) plus new tests for
the driver's pure parts (prompts width, delivery file contents, App ID naming); `cargo build
--release --target wasm32-wasip1` with zero warnings

**Target Platform**: rootshell 1.0.16-177+ on iOS/iPadOS 27

**Project Type**: CLI (WASI program) + shell script

**Constraints**: one thread (BariStore's `rt`), 32 KB per call, 34-column lines, no password
stored, zero warnings, no dead code (the bin crate's dead-code lint enforces the trimming)

**Scale/Scope**: one app (Selo), one App ID, one profile

## Constitution Check

| Principle | Check | Result |
|-----------|-------|--------|
| I. Installed from rootshell, no BariStore | Own program and line; BariStore code reused, not BariStore | Pass |
| II. Derived code, licences | BariStore MIT; `THIRD_PARTY_NOTICES.md` added with BariStore and its crates | Pass |
| III. Account first | gsa keeps tokens only; revocation only on the user's pick (BariStore's `certificate`); no sign-out | Pass |
| IV. Proven on device | Host tests kept and added; device batch written; untested on device | Pass |
| V. Nothing extra | Store, page, icons, JIT, updates, LiveContainer left out; dead-code lint as gate | Pass |
| English, 34 columns | Driver strings checked by a test | Pass |

## Project Structure

```text
core/
├── Cargo.toml                 # package selo-install, bin selo-install
├── .cargo/config.toml         # 8 MiB wasm stack (BariStore's)
├── assets/certs/              # Apple WWDR/root CAs (BariStore's)
└── src/
    ├── main.rs                # terminal driver (new)
    ├── install.rs             # one-app prepare/sign/install/deliver (new, from BariStore's)
    ├── apple/ device/ pairing/ rootshell/ rt/ sign/   # from BariStore, trimmed
    └── der.rs http.rs log.rs mdns.rs net.rs siphash.rs srp.rs state.rs  # from BariStore
docs/install.sh                # the install line's script
THIRD_PARTY_NOTICES.md
.github/workflows/release.yml  # + Rust job, selo-install.wasm on the release
```

**Structure Decision**: `core/` as planned in AGENTS.md, a bin crate for now; feature 003 turns
the shared modules into a library for the app.

## Complexity Tracking

None.

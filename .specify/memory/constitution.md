# Selo Constitution

## Core Principles

### I. A Normal App, Installed From rootshell

- Selo MUST be an ordinary iOS/iPadOS app installed from an IPA, with no app extensions:
  it takes one of a free account's 3 active apps and one App ID, nothing more.
- Selo's first install and its rescue MUST need no computer and no other store: its own
  installer, `selo-install.wasm`, runs in rootshell from one line
  (`sh -c "$(curl -fsSL https://fortmea.github.io/Selo/install.sh)"`), pairs, signs in,
  signs the unsigned `Selo.ipa` with the user's own certificate, installs it and hands Selo
  the pairing file and the signing key and certificate.
- BariStore MUST NOT be required for anything; its code and strategies are a source only.
- Minimum system: iOS/iPadOS 27.

Rationale: a native app has threads, real sockets and its own UI; a terminal installer in an
App Store app that never expires is the only way to get it onto the device and back again.

### II. Derived Code, Clean Licences

- The core is Rust, derived from BariStore (MIT) where BariStore already solved the problem;
  the same crate builds for `aarch64-apple-ios` (the app, a static library behind a thin FFI)
  and `wasm32-wasip1` (the installer, with rootshell-only modules behind that target).
- MIT/BSD/Apache projects MAY be read and reused as code; AGPL/GPL/non-commercial projects
  MUST be used only for behaviour and documentation, never copied.
- Every source MUST be listed in `docs/sources.md` and credited in `THIRD_PARTY_NOTICES.md`
  once code derived from it exists.

Rationale: reusing device-proven protocol code is the fastest path to something that works,
and the licence line keeps Selo publishable.

### III. The User's Account Comes First (NON-NEGOTIABLE)

- The Apple ID password MUST never be stored, logged or written anywhere.
- Selo MUST never sign the user out, revoke a certificate or delete an App ID on its own:
  each of these asks first.
- Pairing records, keys, certificates, profiles and IPAs MUST never be committed or published.
- Free-account limits (10 App IDs, 3 active apps, one development certificate, 7 days) MUST be
  respected and shown; a paid team is told apart and spared them.

Rationale: a mistake here costs the user their apps, their certificate or their account.

### IV. Proven on the Device

- Everything that touches the device, Apple's servers or rootshell MUST be marked
  "untested on device" until the owner confirms it on a device.
- Device tests MUST come in batches the owner runs, each with numbered steps, the expected
  result and what to report; the owner's effort is kept low.
- Protocol and signing code MUST have host-side tests with fixed vectors (TLV8, OPACK, SRP,
  DER, code signatures) so a device test only checks what a host cannot.
- Facts learnt on a device are recorded in AGENTS.md with their date.

Rationale: most failures here only show on a real device; host tests keep device batches short.

### V. Nothing Extra

- No dead code, no unused options, no speculative features; zero compiler warnings.
- No file without a purpose; Spec Kit's own files (`.specify/`, `specs/`,
  `.claude/skills/speckit-*`) are the accepted exception.
- Prefer what the platform gives (Network.framework, URLSession, SwiftUI, the system's TLS
  for Apple's servers and sources) over new dependencies.

Rationale: a small codebase is one that one person can keep working.

## Platform Constraints

- Everything is in English: code, comments, commits, docs, the app's UI and the installer's
  terminal lines. The UI says "device", never "iPhone".
- The installer's terminal lines fit 34 columns (rootshell on the smallest device upright).
- Device connections go over LocalDevVPN on Wi-Fi first; Developer Mode MUST be on.
- rootshell's runtime is one thread, 32 KB per call; the installer is written for it
  (BariStore's `src/rt` and `src/rootshell`), the app is not limited by it.
- Installs and refreshes ask the user to keep Selo in the foreground until background
  execution under free signing is measured on a device.

## Development Workflow

- Every feature goes through Spec Kit: `/speckit-specify` → `/speckit-clarify` (when anything
  is ambiguous) → `/speckit-plan` → `/speckit-tasks` → `/speckit-analyze` →
  `/speckit-implement`. Plans MUST pass this constitution's check before tasks are made.
- A feature is done when it builds with zero warnings, its host tests pass, and its device
  batch is written; it is confirmed when the owner reports the batch passed.
- Repository `fortmea/Selo`; commits as `fortmea <33238565+fortmea@users.noreply.github.com>`;
  releases carry `selo-install.wasm` and the unsigned `Selo.ipa`; GitHub Pages serves
  `docs/` (with `install.sh`).
- AGENTS.md is the runtime guidance: facts, decisions with their dates, unknowns.

## Governance

- This constitution supersedes other practices; AGENTS.md MUST agree with it.
- Amendments are made with `/speckit-constitution` on the owner's decision, recorded with the
  date, and versioned: MAJOR for a removed or redefined principle, MINOR for a new principle or
  section, PATCH for wording.
- Every plan and review checks compliance; any deviation is written down with its reason in
  the plan's Complexity Tracking.

**Version**: 1.0.0 | **Ratified**: 2026-11-29 | **Last Amended**: 2026-11-29

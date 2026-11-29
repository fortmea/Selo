# Selo Roadmap and Progress

The progress tracker for every Selo feature (owner, 2026-11-29). Each row is one Spec Kit
feature under `specs/NNN-name/`; this file is updated whenever a feature changes stage.
Goal and constraints: AGENTS.md and `.specify/memory/constitution.md`.

## Stages

`—` not started · `spec` specified · `plan` planned · `tasks` tasks made · `built` implemented,
host tests pass · `device` confirmed on a device by the owner

## Features

| # | Feature | Depends on | Stage | Device batch |
|---|---------|-----------|-------|--------------|
| 001 | [Minimal Selo app](001-minimal-selo-app/spec.md): delivery check screen, unsigned `Selo.ipa` releases | — | built | [batch 1](002-rootshell-installer/quickstart.md) |
| 002 | [rootshell installer](002-rootshell-installer/spec.md): one line pairs, signs in, signs and installs Selo, delivers pairing file and certificate | 001 | device | [batch 1](002-rootshell-installer/quickstart.md) |
| 003 | [Device connection in the app](003-device-connection/spec.md): Rust core as a static library, tunnel over LocalDevVPN with the delivered pairing file | 002 | built | [batch 2](004-apple-account/quickstart.md) |
| 004 | [Apple account in the app](004-apple-account/spec.md): sign in, second factor, team, the delivered certificate reused | 003 | built | [batch 2](004-apple-account/quickstart.md) |
| 005 | [Install IPAs](005-install-ipas/spec.md): Files, share sheet, link; sign and install | 004 | built | [batch 2](004-apple-account/quickstart.md) |
| 006 | [Refresh](006-refresh/spec.md): apps and Selo itself before 7 days, through misagent; reminders | 005 | built | [batch 2](004-apple-account/quickstart.md) |
| 007 | [AltSources](007-altsources/spec.md): browse, install, updates | 005 | built | [batch 2](004-apple-account/quickstart.md) |
| 008 | [App IDs and certificates](008-app-ids-certificates/spec.md): list, free-account limits, revoke on request, .p12 import/export | 004 | built | [batch 2](004-apple-account/quickstart.md) |
| 009 | [JIT](009-jit/spec.md): DDI, launch and attach, scripts for listed apps | 003 | built | [batch 2](004-apple-account/quickstart.md) |
| 010 | [Companion apps](010-companion-apps/spec.md): LiveContainer install and certificate, pairing file for SideStore, AltStore, StikDebug | 005 | built | [batch 2](004-apple-account/quickstart.md) |
| 011 | [Project website](011-website/spec.md): fortmea.github.io/Selo, install steps, FAQ | 002 | built | — |
| 012 | [Selo updates itself](012-self-update/spec.md): newer release signed and installed from inside Selo; rootshell only for a rescue | 006 | built | [batch 2](004-apple-account/quickstart.md) |

## Proposed (from the review, 2026-11-29; not started, owner to pick)

| # | Feature | Why |
|---|---------|-----|
| 013 | Licence for Selo (owner's choice; MIT suggested, as BariStore) | The site says open source and there is no LICENSE |
| 014 | CI on every push and pull request (tests, builds, no release) | Tests only run on tags today |
| 015 | "Refresh All" as an App Intent (Shortcuts automation, e.g. when charging) | No extension, no App ID; refresh without remembering |
| 016 | Background refresh (BGAppRefreshTask) when LocalDevVPN is connected; notification as fallback | Fewer expired apps |
| 017 | `selo://` links: add a source, install an IPA from a link, JIT for an app | One tap from a website or another app |
| 018 | Install into LiveContainer (catalog apps and IPAs) | No App ID, beyond the 3-app limit |
| 019 | Increased Memory Limit per app (BariStore has the code) | Emulators |
| 020 | Storage: cache size and Clear cache in Settings | IPAs are kept and never pruned |
| 021 | Cancel a running task; tasks that do not block quiet checks | Long installs block the device check and catalog |
| 022 | Export the pairing file (share sheet) | Other tools, another device |
| 023 | Catalog: screenshots, categories, release notes | The data is there already |
| 024 | Install queue (several IPAs at once) | Convenience |
| 026 | JIT scripts: run LiveContainer's per-app `script-data` (custom JIT scripts) in JavaScriptCore, and answer `stikdebug://enable-jit` style requests automatically (needs a URL scheme decision: Selo's own) | Apps whose script is not universal.js |
| 025 | Standalone pairing through the system's Bonjour (AGENTS unknown 4) | A lost pairing without rootshell |

## Order and rules

- Every install (the installer, 005, 007, 010) MAY use an App ID the team has instead of a new
  one: the user is shown the team's App IDs and picks; a new App ID stays the first choice
  (owner, 2026-11-29). In the app any App ID may be taken, an installed app's too (installing
  over it: the same app keeps its data); the installer offers only apps not on the device.

- Features are built in number order; a feature starts only when what it depends on is `built`.
- The installer (002) comes first because nothing reaches a device without it; its device batch
  also confirms 001.
- Every feature stays "untested on device" until the owner reports its batch passed; the
  `Device batch` column names where its steps are written.

## Log

- 2026-11-29: 001 built (23 host tests, simulator checked); release workflow for `v*` tags.
- 2026-11-29: roadmap created.
- 2026-11-29: 002 built: `core/` (BariStore-derived, trimmed), 60 host tests, 2.5 MB wasm; `docs/install.sh`; release ships `selo-install.wasm`. Device batch 1 written.
- 2026-11-29: 003 built: `core` is a library + the installer; the app links it (C ABI `selo_device_status`) and shows a Device section; 61 Rust and 28 app tests.
- 2026-11-29: v0.1.0-alpha.4: BariStore 1.2.1–1.2.3 pairing/runtime fixes ported (rootshell needs Location "While Using the App" to keep running in Settings).
- 2026-11-29: first device run reached the App ID step and stopped (10 of 10 in use). Installer now offers another Apple ID and, out of App IDs, lists them and offers one no app on the device uses.
- 2026-11-29: owner installed Selo with the installer (alpha.5): 002 on device. Every install may now take another app's App ID (rule above).
- 2026-11-29: 004–010 built together on one app ↔ core interface (`selo_start`/`selo_call`/`selo_answer`, specs/004-apple-account/contracts/ffi.md): TLS through Network.framework (checked in the simulator: catalog over it), `core/src/engine` (account, apps, store; BariStore 1.2.3's install/store/jit ported), app tabs Apps/Sources/Settings; 80 Rust and 32 app tests. Device batch 2 written.
- 2026-11-29: 011 site (`docs/index.html`) and 012 self-update (`core/src/release.rs`, shared with the installer) built.
- 2026-11-29: installs in the app may take any App ID of the team, installed apps' included (reinstalling an app another tool installed, owner's request).
- 2026-11-29: owner's JIT test (LiveContainer) failed with "mkdir custom mount path: /System/Developer [17: File exists]": an image mounted by another tool now counts as installed (alpha.9).
- 2026-11-29: app icon; review fixes (dialogs bound to state, TLS handler leak, failed installs' IPAs and exported keys removed, Selo's record follows a reinstall, tasks keep the screen on and ask for background time) (alpha.10).
- 2026-11-29: LiveContainer JIT (owner: its apps still asked for JIT): served while it runs, Selo kept alive by silent audio (alpha.11).
- 2026-11-29: review (alpha.10): icon added; fixed dialogs bound to constants, a TLS handler retain cycle, IPAs of failed installs left behind, exported/imported .p12 left in tmp, a shared IPA deleted with one app, Selo's record not following a reinstall, tasks dying with the screen locked. Proposed 013–025 above.
- 2026-11-29: LiveContainer JIT, second try (alpha.12): LiveContainer restarts itself to run one of its apps, so the process Selo launched and attached to ends; Selo now attaches to the LiveContainer already running and waiting (CoreDevice listprocesses, matched by bundle path).
- 2026-11-29: LiveContainer JIT, third try (alpha.13): read how it works on iOS 26+ (StikDebug only; SideStore does not; per-app scripts on A15+/M2+; universal.js protocol); Selo now attaches to every running LiveContainer process and logs them. Proposed 026 (custom JIT scripts).

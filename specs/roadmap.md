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
| 013 | [Licence](013-licence/spec.md) | — | built | [batch 2](004-apple-account/quickstart.md) |
| 014 | [Continuous Integration](014-ci/spec.md) | — | built | [batch 2](004-apple-account/quickstart.md) |
| 015 | [Refresh from Shortcuts](015-refresh-shortcut/spec.md) | — | built | [batch 2](004-apple-account/quickstart.md) |
| 016 | [Background Refresh](016-background-refresh/spec.md) | — | built | [batch 2](004-apple-account/quickstart.md) |
| 017 | [Selo Links](017-links/spec.md) | — | built | [batch 2](004-apple-account/quickstart.md) |
| 018 | [Install into LiveContainer](018-livecontainer-install/spec.md) | — | built | [batch 2](004-apple-account/quickstart.md) |
| 019 | [Increased Memory Limit](019-increased-memory/spec.md) | — | built | [batch 2](004-apple-account/quickstart.md) |
| 020 | [Storage](020-storage/spec.md) | — | built | [batch 2](004-apple-account/quickstart.md) |
| 021 | [Cancel and Quiet Reads](021-cancel/spec.md) | — | built | [batch 2](004-apple-account/quickstart.md) |
| 022 | [Export the Pairing File](022-export-pairing/spec.md) | — | built | [batch 2](004-apple-account/quickstart.md) |
| 023 | [Catalog Details](023-catalog-details/spec.md) | — | built | [batch 2](004-apple-account/quickstart.md) |
| 024 | [Install Queue](024-install-queue/spec.md) | — | built | [batch 2](004-apple-account/quickstart.md) |
| 025 | [Standalone pairing](025-standalone-pairing/spec.md): pair again from Selo with the system's Bonjour (experimental) | 003 | built | [batch 2](004-apple-account/quickstart.md) |
| 026 | [JIT scripts](026-jit-scripts/spec.md): LiveContainer's JIT link and scripts (iOS 26+/27) | 009 | built | [batch 2](004-apple-account/quickstart.md) |
| 027 | [Signing options](027-signing-options/spec.md): name, identifier, version, any device | 005 | built | [batch 3](027-signing-options/quickstart.md) |
| 028 | [Tweak injection](028-tweaks/spec.md): .dylib and .deb into the app | 027 | built | [batch 3](027-signing-options/quickstart.md) |
| 029 | [Entitlements](029-entitlements/spec.md): what the app asks for, left out on request | 027 | built | [batch 3](027-signing-options/quickstart.md) |
| 030 | [App data backup](030-data-backup/spec.md): house_arrest to a zip and back | 003 | built | [batch 3](027-signing-options/quickstart.md) |
| 031 | [Crash logs and device log](031-device-logs/spec.md) | 003 | built | [batch 3](027-signing-options/quickstart.md) |
| 032 | [All apps on the device](032-device-apps/spec.md): delete, back up, keep refreshed | 006 | built | [batch 3](027-signing-options/quickstart.md) |
| 033 | [Several Apple IDs](033-several-apple-ids/spec.md): switch; each app refreshed with its own | 006 | built | [batch 3](027-signing-options/quickstart.md) |
| 034 | [Make a source](034-make-source/spec.md): AltSource from kept IPAs | 007 | built | [batch 3](027-signing-options/quickstart.md) |
| 035 | [Portuguese (Brazil)](035-portuguese/spec.md): the app's screens | — | built | [batch 3](027-signing-options/quickstart.md) |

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
- 2026-11-29: 013–024 and 026 built (owner: do every suggestion); 025 deferred. JIT on iOS 26+/27: LiveContainer's apps send their own JIT script (universal.js command 2); Selo now runs scripts in JavaScriptCore and answers LiveContainer's JIT enabler link (alpha.14).
- 2026-11-29: alpha.14 on the owner's device: LiveContainer said "JIT acquisition will continue in StikDebug" and nothing happened: its link has no pid at first. Selo now serves by bundle id and lets the later request (pid + script) replace the session (alpha.15).
- 2026-11-29: 025 built as an experiment (owner: do the suggestions now): Pair Again in Settings, announced with the system's Bonjour (alpha.16).
- 2026-11-29: owner, new device: Developer Mode not listed. It appears once the installer offers the pairing; docs had it as a prerequisite. Installer hint and docs fixed (alpha.17).
- 2026-11-29: GitHub API rate limit hit in tests: releases.json published with the site (Pages from a workflow), read by install.sh, the installer, self-update and the catalog picks (alpha.18).
- 2026-11-30: JIT review (owner: "parece ter quebrado"): since alpha.15 a newer JIT request (LiveContainer asks twice) cancelled the running session by dropping the debugger's connection, which can end the app; a cancelled session now interrupts the app and detaches first. 027–035 built (owner: "faça tudo"); device batch 3 written.

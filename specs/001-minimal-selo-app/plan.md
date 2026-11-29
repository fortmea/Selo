# Implementation Plan: Minimal Selo App

**Branch**: `001-minimal-selo-app` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/001-minimal-selo-app/spec.md`

## Summary

A one-screen SwiftUI app, Selo, with no extensions and no network use. On launch and on every
return to the foreground it checks the three files the installer delivers into its Documents
folder (`Pairing.plist`, `Certificate.p12`, `Certificate.password`) and its own installed identity
(bundle identifier, team, version, profile expiry from `embedded.mobileprovision`), and shows a
verdict per item with safe details only. A GitHub Actions workflow builds an unsigned `Selo.ipa`
on every `v*` tag and attaches it to the release.

## Technical Context

**Language/Version**: Swift 6 (language mode 6, strict concurrency), Xcode 26.5

**Primary Dependencies**: SwiftUI, Foundation, Security (all system); XcodeGen 2.46 generates the
Xcode project from `app/project.yml` (build-time tool, not shipped)

**Storage**: Files in the app's own Documents folder, read only

**Testing**: Swift Testing in an iOS unit-test target, run on the iOS 26.5 simulator with
`xcodebuild test`; fixed fixtures (pairing plists, a .p12 made with OpenSSL, a certificate DER,
a profile-shaped CMS blob)

**Target Platform**: iOS/iPadOS; supported 27+, deployment target 26.0 (see Complexity Tracking)

**Project Type**: mobile app

**Performance Goals**: screen shown within 2 s of launch (FR-013); all checks local

**Constraints**: no network; no secret on screen or in logs; no extensions; Documents not
exposed in Files; zero warnings

**Scale/Scope**: one screen, three delivered files, one installed identity

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Result |
|-----------|-------|--------|
| I. Normal app from rootshell | One app target, no extensions; unsigned IPA for the installer | Pass |
| I. Minimum system 27 | Toolchain has only the 26.5 SDK | Deviation, justified below |
| II. Derived code, licences | No third-party code; file layout follows BariStore's pairing record (MIT), credited in docs/sources.md | Pass |
| III. Account first | Nothing stored, sent or shown beyond safe fields; no network | Pass |
| IV. Proven on device | Host tests with fixtures for every parser; device batch written; marked untested | Pass |
| V. Nothing extra | System frameworks only; XcodeGen is build-time; only `project.yml` is committed | Pass |
| English, "device" | All strings English, no "iPhone" | Pass |

Post-design re-check (after Phase 1): unchanged, all pass but the deployment target deviation.

## Project Structure

### Documentation (this feature)

```text
specs/001-minimal-selo-app/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── documents-folder.md
│   └── release-package.md
└── tasks.md
```

### Source Code (repository root)

```text
app/
├── project.yml                 # XcodeGen: Selo app + SeloTests
├── Selo/
│   ├── SeloApp.swift           # @main, scene, re-check on .active
│   ├── StatusView.swift        # the one screen
│   ├── Delivery.swift          # delivered items: names, checks, verdicts
│   ├── InstalledIdentity.swift # bundle id, team, version, profile expiry
│   ├── Certificate.swift       # .p12 open (Security), name, serial, expiry
│   ├── DER.swift               # minimal DER reader for the certificate's validity
│   └── Info.plist
└── SeloTests/
    ├── DeliveryTests.swift
    ├── InstalledIdentityTests.swift
    ├── CertificateTests.swift
    └── Fixtures/               # test-only pairing plists, .p12, profile blob
.github/workflows/release.yml   # tag v* → unsigned Selo.ipa on the release
.gitignore                      # build output, generated .xcodeproj, secrets
```

**Structure Decision**: `app/` as planned in AGENTS.md; no Rust core yet (this feature needs
none). The generated `Selo.xcodeproj` is not committed: `xcodegen` runs locally and in CI.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| Deployment target 26.0, not 27 | The installed Xcode 26.5 has the iOS 26.5 SDK; a target above the SDK warns (zero-warnings rule) | Waiting for Xcode 27 blocks the first device test; the app still runs on 27, and 27 stays the supported minimum. Raise to 27 when Xcode 27 is installed. |

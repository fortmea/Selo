---

description: "Tasks for the minimal Selo app"
---

# Tasks: Minimal Selo App

**Input**: Design documents from `/specs/001-minimal-selo-app/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/

**Tests**: Required by the constitution (IV: host-side tests with fixed fixtures for every parser).

## Format: `[ID] [P?] [Story] Description`

## Phase 1: Setup

- [X] T001 Create `.gitignore` at repo root ignoring `app/Selo.xcodeproj/`, `app/build/`, `app/Payload/`, `*.ipa`, `*.mobileprovision`, `*.p12` (except the self-signed `test-*` fixtures under `app/SeloTests/Fixtures/`, which are not user secrets), `.DS_Store`, `.specify/feature.json`
- [X] T002 Create `app/project.yml` (XcodeGen): project `Selo`, iOS deployment target 26.0, Swift 6 strict concurrency, warnings as errors; app target `Selo` (bundle id `io.github.fortmea.Selo`, display name "Selo", `MARKETING_VERSION` 0.1.0, `CURRENT_PROJECT_VERSION` 1, iPhone + iPad, Info.plist `app/Selo/Info.plist`, no extensions, `UIFileSharingEnabled`/`LSSupportsOpeningDocumentsInPlace` unset); unit-test target `SeloTests` hosted by Selo, resources `app/SeloTests/Fixtures`; scheme `Selo` with tests
- [X] T003 Create `app/Selo/Info.plist` with the standard keys (display name, version from build settings, `UILaunchScreen`, supported orientations) and nothing exposing Documents

## Phase 2: Foundational

- [X] T004 Create `app/Selo/SeloApp.swift` (@main, one `WindowGroup` with `StatusView`) and a placeholder `app/Selo/StatusView.swift`; run `xcodegen` and `xcodebuild build` for the simulator with zero warnings
- [X] T005 [P] Create test fixtures in `app/SeloTests/Fixtures/`: `test-pairing-valid.plist` (random `identifier` UUID, 32-byte `public_key`, 32-byte `private_key`, 16-byte `alt_irk`, `peer_name` "Test Device"), `test-pairing-missing-keys.plist` (no `alt_irk`, 8-byte `private_key`), `test-pairing-not-plist.plist` (text), `test-cert.p12` + `test-cert.password` (self-signed test certificate "Selo Test", made with OpenSSL 3 defaults: PBES2 AES-256-CBC, HMAC-SHA256 MAC; notAfter 2030-01-01), `test-cert.der` (same certificate), `test-profile.mobileprovision` (a CMS-shaped blob: random bytes around an XML plist with `TeamIdentifier` ["ABCDE12345"], `ExpirationDate` 2026-12-06T12:00:00Z); none is a real secret

## Phase 3: User Story 1 - See what the installer delivered (P1) 🎯 MVP

**Goal**: one screen showing the pairing file and signing certificate verdicts.

**Independent test**: copy fixtures into the simulator app's Documents; verdicts match.

### Tests

- [X] T006 [P] [US1] Write `app/SeloTests/DeliveryTests.swift`: pairing valid (details File, Size, Host identifier, Device), missing, empty ("The file is empty."), over 1 MB ("The file is too large to be a pairing file.") without reading it, not a plist ("The file is not a property list."), missing/malformed keys named ("Missing or malformed: alt_irk, private_key."); certificate valid (Name "Selo Test", Serial hex uppercase, Expires), password file missing ("The password file is missing."), wrong password ("The password does not open the certificate."), password with trailing newline accepted; no detail value contains the password or key bytes
- [X] T007 [P] [US1] Write `app/SeloTests/CertificateTests.swift`: DER reader returns notAfter 2030-01-01 from `test-cert.der`; UTCTime and GeneralizedTime both parsed; truncated DER returns nil

### Implementation

- [X] T008 [P] [US1] Implement `app/Selo/DER.swift`: minimal reader (tag, length incl. long form, nested sequences) and `certificateNotAfter(_ der: Data) -> Date?` (Certificate → TBSCertificate → skip optional [0] version, serial, signature alg, issuer → validity → second time)
- [X] T009 [US1] Implement `app/Selo/Certificate.swift`: `SecPKCS12Import` with trimmed password; identity → certificate; name via `SecCertificateCopySubjectSummary`, serial via `SecCertificateCopySerialNumberData` (hex, uppercase), expiry via `certificateNotAfter`; errors map to the data-model reasons
- [X] T010 [US1] Implement `app/Selo/Delivery.swift`: `Verdict` (`valid([Detail])`, `invalid(String)`, `missing`), `DeliveredItem`, file names `Pairing.plist`, `Certificate.p12`, `Certificate.password` (contracts/documents-folder.md), `check(in folder: URL) -> [DeliveredItem]` implementing data-model rules in order ("Size > 1 MB → invalid", required keys `identifier` string, `public_key` data, `private_key` data 32 bytes, `alt_irk` data 16 bytes)
- [X] T011 [US1] Implement `app/Selo/StatusView.swift` delivered section: one row per item with an icon and colour per verdict, details as label/value, reason text, expected file name when missing, and a note "Run the installer line in rootshell." when every item is missing; English only, "device" never "iPhone"
- [X] T012 [US1] Re-check on `scenePhase == .active` (done in `app/Selo/StatusView.swift`, which owns the state); run tests (T006, T007 pass)

## Phase 4: User Story 2 - See how Selo itself was installed (P2)

**Goal**: identifier, team, version, profile expiry with days left.

**Independent test**: unit tests with the profile fixture; simulator shows team/expiry unknown.

- [X] T013 [P] [US2] Write `app/SeloTests/InstalledIdentityTests.swift`: profile fixture → team "ABCDE12345", expiry 2026-12-06T12:00:00Z; days left floor and never negative; no plist in blob → nil
- [X] T014 [US2] Implement `app/Selo/InstalledIdentity.swift`: identifier, version (build), `profileInfo(from: Data)` finding `<?xml`…`</plist>` and reading `TeamIdentifier[0]`, `ExpirationDate`; reads `embedded.mobileprovision` from the bundle, unknown when absent
- [X] T015 [US2] Add the identity section to `app/Selo/StatusView.swift` (Identifier, Team, Version, Expires with "N days left" in local time, "unknown" when not readable); run tests

## Phase 5: User Story 3 - Unsigned app from releases (P3)

**Goal**: every `v*` tag publishes `Selo.ipa` per contracts/release-package.md.

**Independent test**: build the package locally as in quickstart.md and inspect it.

- [X] T016 [US3] Create `.github/workflows/release.yml`: on push of tags `v*`, `macos-26`, install XcodeGen, `xcodegen` in `app/`, `xcodebuild test` on a simulator, `xcodebuild build -sdk iphoneos -configuration Release CODE_SIGNING_ALLOWED=NO MARKETING_VERSION=<tag without v>`, zip `Payload/Selo.app` into `Selo.ipa`, fail if it contains `_CodeSignature`, `embedded.mobileprovision`, `PlugIns` or `Extensions`, create the release (prerelease when the tag has `-`) and upload `Selo.ipa`
- [X] T017 [US3] Build the package locally per `specs/001-minimal-selo-app/quickstart.md` and check its contents against contracts/release-package.md

## Phase 6: Polish

- [X] T018 Update `README.md` (status, build line) and `AGENTS.md` (status, `app/` exists, deployment target 26.0 until Xcode 27, Documents contract, untested on device); credit the pairing record layout in `docs/sources.md` notes if needed
- [X] T019 Zero-warning check: clean build and tests; confirm no network API (`grep -R "URLSession\|NWConnection" app/Selo` empty) and no logging (`grep -R "print(\|os_log\|Logger" app/Selo` empty, FR-008); cold launch on the simulator shows the screen within 2 s (FR-013)

## Dependencies

- Setup (T001–T003) → Foundational (T004–T005) → US1 → US2 (shares `StatusView.swift`) → US3 (workflow builds the finished app) → Polish.
- Within US1: T006/T007/T008 in parallel; T009 needs T008; T010 needs T009; T011 needs T010.

## Parallel examples

- US1: T006, T007, T008 together (different files).
- US2: T013 alongside T014.

## Implementation strategy

MVP is US1 (the delivery proof). US2 adds the identity in the same screen. US3 publishes the
package the installer needs; the first device batch comes with the installer feature.

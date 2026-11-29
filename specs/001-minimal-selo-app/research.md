# Research: Minimal Selo App

## Project generation

- Decision: XcodeGen (`app/project.yml`), generated project not committed.
- Rationale: a reviewable text file instead of a hand-edited `project.pbxproj`; installed locally
  (2.46.0) and installable in CI with Homebrew.
- Alternatives: committed `.xcodeproj` (unreviewable merges); Tuist (heavier, not installed);
  Swift Package only (cannot produce an iOS app bundle).

## Deployment target

- Decision: 26.0 in the build, 27 as the supported minimum.
- Rationale: Xcode 26.5 / iOS 26.5 SDK is what is installed; a deployment target above the SDK
  gives a warning. Recorded in plan.md Complexity Tracking.
- Alternatives: install Xcode 27 first (blocks progress; owner's choice later).

## Installed identity

- Decision: identifier from `Bundle.main.bundleIdentifier`; version and build from
  `CFBundleShortVersionString` / `CFBundleVersion`; team and expiry from
  `embedded.mobileprovision` in the bundle: the XML property list inside the CMS envelope is
  found by locating `<?xml` … `</plist>` in its bytes and parsed with `PropertyListSerialization`;
  `TeamIdentifier[0]` and `ExpirationDate` are read from it.
- Rationale: no public API returns the profile; this byte search is what AltStore/SideStore-style
  apps do and needs no CMS parser. The installer rewrites the identifier to `<base>.<TEAM>`.
- Alternatives: `SecCMSDecoder` (macOS only); parsing CMS with the DER reader (more code, same
  result).

## Certificate check

- Decision: `SecPKCS12Import` with the password from `Certificate.password` (whitespace and
  newlines trimmed) → identity; `SecIdentityCopyCertificate`, `SecCertificateCopySubjectSummary`
  for the name, `SecCertificateCopySerialNumberData` for the serial; expiry (`notAfter`) read from
  `SecCertificateCopyData` with a minimal DER reader (TBSCertificate → validity → second time,
  UTCTime or GeneralizedTime).
- Rationale: iOS has no public API for a certificate's validity dates
  (`SecCertificateCopyValues` is macOS only). `SecPKCS12Import` on iOS returns items without
  adding them to the keychain. BariStore's `.p12` writer uses PBES2 (PBKDF2-HMAC-SHA256,
  AES-256-CBC) with an HMAC-SHA256 MAC, which current iOS imports; the test fixture is made the
  same way with OpenSSL 3 defaults. Untested on device.
- Alternatives: a full X.509 library (dependency, far more than needed).

## Pairing file check

- Decision: refuse files over 1 MB from their size attribute before reading; parse with
  `PropertyListSerialization`; required keys `identifier` (string), `public_key` (data),
  `private_key` (data, 32 bytes), `alt_irk` (data, 16 bytes); optional `peer_name` shown.
- Rationale: BariStore's `pairing/record.rs` layout (idevice's, which StikDebug reads), the file
  the installer will write.

## Re-checking

- Decision: check on `scenePhase == .active` (covers launch and every return).
- Rationale: the installer can run again while Selo is in the background (spec edge case).

## Hiding Documents from Files

- Decision: leave `UIFileSharingEnabled` and `LSSupportsOpeningDocumentsInPlace` unset (both
  default to off).
- Rationale: FR-010; house_arrest's `VendDocuments` still reaches the folder for the installer.
  Untested on device.

## Unsigned IPA

- Decision: on tag `v*`, `macos-26` runner: `brew install xcodegen`, `xcodegen`, `xcodebuild
  build -sdk iphoneos -configuration Release CODE_SIGNING_ALLOWED=NO`, version from the tag;
  zip `Payload/Selo.app` into `Selo.ipa`; `gh release upload`. Tags with `-` are prereleases.
- Rationale: the installer signs everything; the package must hold no signature or profile.
  `releases/latest/download/Selo.ipa` is the fixed address (stable releases only).
- Alternatives: `xcodebuild archive` + export (export requires signing).

# Feature Specification: Minimal Selo App

**Feature Branch**: `001-minimal-selo-app`

**Created**: 2026-11-29

**Status**: Draft

**Input**: User description: "Minimal Selo app (the installer's target, first device test). An ordinary iOS/iPadOS 27+ SwiftUI app named Selo, no app extensions, published as an unsigned Selo.ipa in the fortmea/Selo GitHub releases so the rootshell installer can sign it with the user's certificate and install it. On launch it shows, in English, what the installer left in its Documents folder: whether the pairing file is there (name, size, whether it parses as a property list with the expected pairing keys), whether the signing certificate (.p12) and its password file are there, plus the app's own identifier as installed (identifier.TEAM), its version, and when its provisioning profile expires. Nothing is uploaded or sent anywhere; no secrets are shown in full. It is the proof that install + house_arrest delivery worked; no store, signing or device features yet."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See what the installer delivered (Priority: P1)

The user has just run Selo's installer in rootshell. Selo is now on their Home Screen. They open
it and see, on one screen, whether everything the installer was meant to hand over has arrived
and is usable: the pairing file, the signing certificate and its password. Each item shows a
clear verdict (present and valid, present but unreadable, or missing) and enough detail to tell
the owner what went wrong, without revealing any secret.

**Why this priority**: This is the whole point of the feature: it is the proof, on a real device,
that the installer's install and its delivery into Selo's private folder work. Every later Selo
feature depends on these three files.

**Independent Test**: Place a known pairing file, certificate and password into the app's
private folder (by the installer, or on a development build), open the app, and compare what it
shows with what was placed.

**Acceptance Scenarios**:

1. **Given** the installer delivered a valid pairing file, certificate and password, **When** the
   user opens Selo, **Then** each of the three shows as present and valid, the pairing file with
   its name, size and host identifier, the certificate with its name, serial number and expiry
   date.
2. **Given** the pairing file is missing, **When** the user opens Selo, **Then** it shows as
   missing, with the file name Selo expected, and the other items are still checked and shown.
3. **Given** a pairing file that is not a property list, or lacks a required pairing key,
   **When** the user opens Selo, **Then** it shows as present but invalid, naming the reason
   (not a property list, or which keys are missing).
4. **Given** the certificate and password are present but the password does not open the
   certificate, **When** the user opens Selo, **Then** the certificate shows as present but not
   usable with that password.
5. **Given** any delivered file, **When** its details are shown, **Then** no private key,
   password or full key material appears on screen.

---

### User Story 2 - See how Selo itself was installed (Priority: P2)

On the same screen the user sees Selo's own identity as installed: its identifier (which ends
in the user's team), its version, and the date and time its signature stops working (the end of
its provisioning profile). This tells the owner the installer signed it with the right account
and how long a free-account install lasts.

**Why this priority**: It proves the installer signed with the user's own certificate and team,
and gives the expiry date that the later self-refresh feature must beat. It is useful on its own
but only after the delivery check exists.

**Independent Test**: Install the app signed for a known team; open it; compare the identifier,
version and expiry date shown with the ones the signing step used.

**Acceptance Scenarios**:

1. **Given** Selo installed by the installer for team ABCDE12345, **When** the user opens it,
   **Then** the identifier shown ends in `.ABCDE12345`, the team shown is ABCDE12345, and the
   version matches the released build.
2. **Given** a free-account install, **When** the user opens Selo, **Then** the expiry shown is
   the profile's end, in the device's local time, with the days left (about 7 on install day).
3. **Given** Selo's profile cannot be read, **When** the user opens Selo, **Then** the expiry
   shows as unknown and the rest of the screen still works.

---

### User Story 3 - Get the unsigned app from Selo's releases (Priority: P3)

The installer (and anyone testing by hand) downloads Selo as an unsigned app package from a
fixed address in Selo's public releases. Each release has exactly one such package, built from
the tagged source, with no signature, profile or secret in it.

**Why this priority**: The installer cannot work without a package to sign, but the package is
only a delivery format; the app's behaviour is in stories 1 and 2.

**Independent Test**: Download the package from the latest release's fixed address, unpack it,
and check that it holds one app named Selo, no extensions, no signature and no profile.

**Acceptance Scenarios**:

1. **Given** a tagged release, **When** its package is downloaded from the latest-release
   address, **Then** it unpacks to one app named Selo with the release's version.
2. **Given** that package, **When** it is inspected, **Then** it holds no app extensions, no
   provisioning profile, no signing secret, and no pairing file.

---

### Edge Cases

- The private folder is empty (Selo installed by hand, not by the installer): every item shows
  missing, with the expected file names, and the screen tells the user to run the installer line.
- A delivered file is empty (0 bytes): shown as present but invalid (empty).
- The password file has a trailing newline or spaces: they are ignored when opening the
  certificate.
- The certificate has expired or expires before the profile: its expiry date is shown and the
  item is marked expired.
- The installer runs again while Selo is open: when the user comes back to Selo, the screen is
  checked again and shows the new state without restarting the app.
- Files with unexpected extra names in the folder are ignored.
- A very large file in place of the pairing file (over 1 MB) is reported invalid without being
  read whole.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Selo MUST be an ordinary app for iOS and iPadOS 27 or later, named "Selo", with no
  app extensions.
- **FR-002**: Selo MUST define the file names the installer delivers into its private folder:
  `Pairing.plist` (the pairing file), `Certificate.p12` (the signing certificate with its private
  key) and `Certificate.password` (the certificate's password as text). The installer feature
  uses the same names.
- **FR-003**: On launch, and each time it returns to the foreground, Selo MUST check each
  delivered file and show one verdict per file: valid, invalid (with the reason), or missing
  (with the expected name).
- **FR-004**: The pairing file is valid only when it is a property list holding a host
  identifier, a public key, a private key and an alternate identity key (the layout pairing
  tools such as StikDebug read); Selo MUST name any of these that are missing.
- **FR-005**: For a valid pairing file Selo MUST show its file name, its size and its host
  identifier, and MAY show the paired device's name when the file has it.
- **FR-006**: The certificate is valid only when its password opens it and it holds both a
  certificate and its private key; for a valid certificate Selo MUST show the certificate's
  name, serial number and expiry date, and mark it expired when past that date.
- **FR-007**: Selo MUST show its identifier as installed, its team, its version and build, and
  the expiry of its own provisioning profile with the days left; any of these it cannot read is
  shown as unknown.
- **FR-008**: Selo MUST NOT show, log, copy or share any private key, the certificate password,
  or the pairing file's contents beyond the fields named in FR-005.
- **FR-009**: Selo MUST NOT send anything over the network in this feature.
- **FR-010**: Selo's private folder MUST NOT be exposed in the Files app, so delivered secrets
  are reachable only by Selo and by the installer.
- **FR-011**: All text Selo shows MUST be in English and say "device", never "iPhone".
- **FR-012**: Every Selo release MUST carry one unsigned app package named `Selo.ipa`, reachable
  at a fixed latest-release address, built from the tagged source, holding no signature,
  provisioning profile, secret or pairing file.
- **FR-013**: Selo MUST open and show this screen within 2 seconds on a supported device, with
  every check done on the device alone.

### Key Entities

- **Delivered item**: one file the installer hands to Selo: its expected name, whether it is
  present, its size, its verdict (valid / invalid with reason / missing) and the safe details
  shown for it.
- **Pairing file**: the long-term identity that lets Selo talk to the device's own services:
  host identifier, public key, private key, alternate identity key, optionally the paired
  device's details.
- **Signing certificate**: the user's development certificate with its private key, protected by
  a password: name, serial number, expiry date.
- **Installed identity**: Selo's identifier as installed, team, version and build, profile
  expiry.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: After a successful installer run, the owner can confirm all three delivered items
  as valid on one screen, with no other tool, in under 10 seconds from tapping Selo's icon.
- **SC-002**: For each deliberately broken case (missing file, empty file, wrong format, missing
  key, wrong password), the screen names the right item and the right reason in 100% of cases.
- **SC-003**: No secret (private key bytes, password) appears anywhere on screen in any case.
- **SC-004**: The identifier, team and expiry shown match the values the signing used in 100% of
  test installs.
- **SC-005**: The published package installs and opens on a device after being signed with a
  free Apple ID, with nothing added to it but the signature and profile.

## Assumptions

- The installer (a later feature) writes the three files with the names in FR-002 into Selo's
  private folder after installing it; until it exists, the files are placed by hand on a
  development build for testing.
- The pairing file uses the RemotePairing record layout BariStore writes (`identifier`,
  `public_key`, `private_key`, `alt_irk`, optional `peer_*` keys), which StikDebug and similar
  tools also read.
- The certificate password is chosen by the installer and kept in a separate text file; Selo
  never asks the user for it.
- Releases are built from the public `fortmea/Selo` repository and downloaded from its GitHub
  releases; the installer reads the latest release.
- No store, signing, pairing, refresh, JIT or network features are part of this feature.
- Everything here is untested on device until the owner confirms it.

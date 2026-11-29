# Feature Specification: rootshell Installer

**Feature Branch**: `002-rootshell-installer`

**Created**: 2026-11-29

**Status**: Draft

**Input**: User description: "Selo's own installer: one line pasted into rootshell runs a script from the browser-reachable site that downloads a terminal program; it pairs with the device, signs in with the user's Apple ID, gets the certificate, App ID and profile, signs the unsigned Selo.ipa from Selo's releases with the user's own certificate, installs it, and delivers the pairing file and the signing certificate into Selo's Documents. The same line reinstalls Selo when it expired. Based on BariStore's code and strategies; BariStore itself is not used."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Install Selo with one line (Priority: P1)

A user with rootshell and LocalDevVPN, on Wi-Fi, with Developer Mode on, pastes one line into
rootshell. The terminal walks them through: pairing (a code to type in Settings), their Apple ID
email, password and verification code, then shows progress while Selo is signed and installed.
At the end Selo is on the Home Screen, and it shows that the pairing file and the certificate
arrived (feature 001).

**Why this priority**: Nothing else reaches a device without it; it is the first device test.

**Independent Test**: On a device with nothing of Selo's, paste the line and follow it; Selo
installs and its screen shows both delivered items valid.

**Acceptance Scenarios**:

1. **Given** a device ready as above, **When** the user pastes the line and answers each prompt,
   **Then** Selo is installed under `io.github.fortmea.Selo.<TEAM>` and its screen shows the
   pairing file and the signing certificate as valid.
2. **Given** the device is not on Wi-Fi or LocalDevVPN is not connected, **When** the line runs,
   **Then** it stops before asking anything, saying which one to fix.
3. **Given** the Apple ID needs a verification code, **When** the user signs in, **Then** every way
   Apple offers to send a code is offered, and the code typed is accepted.
4. **Given** a first install, **When** it finishes, **Then** the terminal tells the user to trust
   their Apple ID in Settings › General › VPN & Device Management before opening Selo.

---

### User Story 2 - Rescue: run the same line again (Priority: P2)

Selo expired (7 days on a free account) or was deleted. The user pastes the same line. The
installer reuses the saved pairing and sign-in where they still work, so it only asks for what
it must, then signs and installs Selo again with the same certificate, keeping Selo's App ID.

**Why this priority**: It is what makes Selo safe to depend on; it follows from story 1.

**Independent Test**: After story 1, run the line again; no pairing code and no password are
asked while the saved ones work, Selo is reinstalled and its expiry moves forward.

**Acceptance Scenarios**:

1. **Given** a saved pairing that still works, **When** the line runs again, **Then** no pairing is
   asked.
2. **Given** a saved Apple sign-in that Apple still accepts, **When** the line runs again and the
   user keeps that Apple ID, **Then** no password is asked.
3. **Given** a reinstall, **When** it finishes, **Then** Selo keeps its App ID and is signed with
   the same certificate as before, and the delivered files are replaced.

---

### User Story 3 - Safe with the user's account (Priority: P3)

The installer never stores the password, never revokes a certificate or signs the user out
without asking, and says clearly what to do when the free account has no room (no App ID left,
no room for a certificate).

**Why this priority**: The constitution's non-negotiable principle III; it guards stories 1–2.

**Independent Test**: Run against an account with 3 development certificates and 10 App IDs in
use; the installer asks before revoking anything and explains the App ID limit with the date
the next one frees up.

**Acceptance Scenarios**:

1. **Given** the account has no room for a certificate, **When** the installer needs one, **Then**
   it lists the certificates and revokes one only after the user picks it; Cancel revokes none.
2. **Given** a free account with no App ID left and none for Selo yet, **When** the installer runs,
   **Then** it stops, saying how many are in use and when the next frees up.
3. **Given** any run, **When** it ends, **Then** the password appears in no file the installer
   wrote.

---

### Edge Cases

- The user types a wrong pairing code: a new code is offered, with tries left.
- Developer Mode is off: the user is told where to turn it on; pairing makes it appear.
- The download of `Selo.ipa` fails: the run stops, saying so; nothing is left half-installed.
- The user's team is paid (more than one team): they choose one; paid teams have no free limits.
- rootshell goes to the background during the run: the user is told before long steps to keep it
  in front (Location Diary Mode keeps it running).
- The terminal is 34 columns wide on the smallest device: no line is wider.
- The password echoes on screen while typed: the line is erased right after it is read.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The install line MUST be `sh -c "$(curl -fsSL https://fortmea.github.io/Selo/install.sh)"`,
  served from Selo's site; the script downloads the installer from Selo's latest release (or the
  newest prerelease while there is no release), records the device's network interfaces for
  pairing, and runs it.
- **FR-002**: The installer MUST check Wi-Fi and LocalDevVPN before asking anything.
- **FR-003**: The installer MUST pair with the device when no saved pairing works, showing the code
  to type in Settings ("Pair with Selo"), and keep the pairing for later runs.
- **FR-004**: The installer MUST sign in to the user's Apple ID from the terminal (email, password,
  verification code with every way Apple offers), keep the session (never the password) for
  later runs, and let the user choose a team when there are several. With a saved session it
  MUST ask whether to sign with that Apple ID or another one; the saved session is replaced
  only when the other sign-in works.
- **FR-005**: The installer MUST register the device, get or create the development certificate,
  use the App ID `io.github.fortmea.Selo.<TEAM>` (creating it only when missing), and get its
  profile. When Selo's App ID is not made yet and the team has App IDs no app on the device is
  installed under, it MUST list the team's App IDs (end date, on this device) and let the user
  pick a new App ID or one of those (remembered for later runs while Apple lists it); a free team
  with none left gets only those, or stops naming the next date one frees up.
- **FR-006**: The installer MUST download the unsigned `Selo.ipa` from Selo's latest release (or
  newest prerelease), sign it with the user's certificate and the profile, and install it.
- **FR-007**: After installing, the installer MUST write into Selo's Documents `Pairing.plist`,
  `Certificate.p12` and `Certificate.password` as specified in
  `specs/001-minimal-selo-app/contracts/documents-folder.md`.
- **FR-008**: The installer MUST never store the password, never revoke a certificate without the
  user choosing it, and never sign the user out.
- **FR-009**: Every terminal line MUST be in English and fit 34 columns; the UI says "device".
- **FR-010**: Running the line again MUST reuse what still works and reinstall Selo (rescue).
- **FR-011**: Every failure MUST end the run with one plain sentence saying what failed and what
  to do, and a non-zero exit.
- **FR-012**: Each release MUST carry the installer program next to `Selo.ipa`.

### Key Entities

- **Pairing**: the long-term identity shared with the device; saved by the installer, delivered
  to Selo.
- **Apple session**: the tokens Apple gave at sign-in (no password) and the chosen team.
- **Signing identity**: the development certificate and its private key; saved by the installer,
  delivered to Selo as a password-protected .p12.
- **Selo package**: the unsigned `Selo.ipa` of a release.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A first install takes under 5 minutes of the user's time from pasting the line to
  Selo on the Home Screen, counting the time to type codes.
- **SC-002**: A rescue run with saved pairing and sign-in asks for nothing and finishes in under
  2 minutes.
- **SC-003**: After any successful run, Selo's screen shows both delivered items valid.
- **SC-004**: No run writes the password anywhere, and no run revokes a certificate the user did
  not choose.

## Assumptions

- The device runs iOS/iPadOS 27 with rootshell (App Store) and LocalDevVPN installed, Developer
  Mode on, Wi-Fi, rootshell's Location Diary Mode on (as BariStore's setup).
- BariStore's device-proven code (pairing, tunnel, Apple sign-in, developer services, signing,
  installing, house_arrest) is reused under its MIT licence and credited.
- Selo has no app extensions and no app groups, so one App ID and one profile are enough.
- The installer keeps its files in `~/.selo` inside rootshell (hidden from Files).
- Everything here is untested on device until the owner confirms it.

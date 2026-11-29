# Feature Specification: Apple Account in the App

**Feature Branch**: `004-apple-account`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Roadmap 004: Apple account in the app: sign in, second factor, team, the delivered certificate reused.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Sign in once inside Selo (Priority: P1)

The user opens Settings, signs in with their Apple ID (email, password, then the verification code, or another way to get it), and picks a team when there are several. Selo then signs with the certificate the installer delivered, so it never asks Apple for another.

**Independent Test**: Sign in on the device; Settings shows the Apple ID and team; Settings › Certificates marks the installer's certificate as the one Selo signs with.

**Acceptance Scenarios**:

1. **Given** a free Apple ID with two-factor, **When** the user signs in and types the code, **Then** Settings shows the Apple ID and its team.
2. **Given** the installer's Certificate.p12, **When** sign-in ends, **Then** Selo signs with that certificate (no new one is made).
3. **Given** a saved sign-in, **When** Selo opens again, **Then** no password is asked.
4. **Given** the user taps Sign Out and confirms, **When** it ends, **Then** the session is forgotten and installed apps stay.

### User Story 2 - Change team, see the device (Priority: P2)

With several teams the user can pick another; the Device section keeps checking the connection.

**Independent Test**: Change Team asks which team; the choice is shown.

**Acceptance Scenarios**:

1. **Given** an Apple ID with two teams, **When** Change Team, **Then** Selo asks and shows the chosen one.

### Edge Cases

- Apple refuses the saved session: Selo says so and keeps the account (never signs out on its own).
- The delivered certificate belongs to another team or was revoked: Selo keeps going and makes its own only when it must sign.
- A question is cancelled: the task ends with "Cancelled."

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Selo MUST sign in with email and password, offering every way Apple offers to get the code.
- **FR-002**: Selo MUST never store the password; it keeps Apple's session only, in its private folder.
- **FR-003**: Selo MUST let the user pick a team when there are several and remember it.
- **FR-004**: Selo MUST adopt the installer's certificate (Documents/Certificate.p12) when this team lists it and Selo has no key yet.
- **FR-005**: Selo MUST sign out only when the user asks and confirms.
- **FR-006**: Apple's servers MUST be reached with the system's TLS.
- **FR-007**: Every long operation MUST show its steps and questions and end with one sentence.
- **FR-008**: All text in English; "device", never "iPhone".

### Key Entities

- **Account**: Apple ID email, saved session (no password).
- **Team**: id, name, free or paid.

## Success Criteria *(mandatory)*

- **SC-001**: Sign-in with a code takes under 2 minutes.
- **SC-002**: No password is found in Selo's files (host test of the saved session).
- **SC-003**: Reopening Selo asks for nothing while Apple accepts the session.

## Assumptions

- The installer (002) delivered the pairing file and certificate; LocalDevVPN is connected on Wi-Fi; Developer Mode is on.
- Untested on device until the owner confirms it (device batch 2: specs/004-apple-account/quickstart.md).

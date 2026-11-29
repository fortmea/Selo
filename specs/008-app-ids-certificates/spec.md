# Feature Specification: App IDs and Certificates

**Feature Branch**: `008-app-ids-certificates`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Roadmap 008: App IDs and certificates: list, free-account limits, revoke on request, .p12 import/export.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See and manage what the Apple ID holds (Priority: P1)

Settings › App IDs lists the team's App IDs with when each ends and whether an app on this device uses it, and how many of 10 are left. Settings › Certificates lists the development certificates, marks the one Selo signs with, revokes one only after the user confirms, exports Selo's as a .p12 with a password, and imports one from another device.

**Independent Test**: Open both lists; export the certificate and see the password; revoke asks first.

**Acceptance Scenarios**:

1. **Given** a free team, **When** App IDs opens, **Then** it shows N of 10 left and each App ID's end.
2. **Given** Revoke on a certificate, **When** the user confirms, **Then** it is revoked; without confirming nothing happens.
3. **Given** a .p12 from another device with this Apple ID, **When** imported with its password, **Then** Selo signs with it.
4. **Given** no room for a certificate when signing, **When** Selo needs one, **Then** it asks which to revoke.

### Edge Cases

- The device cannot be reached: App IDs show "device not reached".
- A .p12 of another Apple ID: refused with one sentence.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Selo MUST list App IDs with their end and use on this device, and the free team's count left.
- **FR-002**: Selo MUST list certificates and mark Selo's.
- **FR-003**: Selo MUST revoke only after the user confirms.
- **FR-004**: Selo MUST export and import its certificate as .p12.
- **FR-005**: All text in English; "device", never "iPhone".

### Key Entities

- **Certificate**: serial, maker's name, end, whether Selo signs with it.
- **App ID**: identifier, name, end, on this device.

## Success Criteria *(mandatory)*

- **SC-001**: Nothing is revoked without a confirmation (by construction: one path, behind a dialog or a question).

## Assumptions

- The installer (002) delivered the pairing file and certificate; LocalDevVPN is connected on Wi-Fi; Developer Mode is on.
- Untested on device until the owner confirms it (device batch 2: specs/004-apple-account/quickstart.md).

# Feature Specification: Companion Apps

**Feature Branch**: `010-companion-apps`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Roadmap 010: Companion apps: LiveContainer install and certificate, pairing file for SideStore, AltStore, StikDebug.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Hand companion apps what they need (Priority: P1)

LiveContainer, SideStore, AltStore and StikDebug installed through Selo get what they need: the pairing file written into their folders, ALTCertificate.p12 inside SideStore and AltStore, and LiveContainer the certificate through its own link (for its JIT-less mode). The user can give them again from the app's menu.

**Independent Test**: Install LiveContainer from Sources; it opens and stores the certificate. Install StikDebug; it has the pairing file.

**Acceptance Scenarios**:

1. **Given** SideStore installed through Selo, **When** it opens, **Then** it finds the pairing file and refreshes on its own.
2. **Given** LiveContainer signed with a certificate it was not given, **When** the task ends, **Then** Selo offers to open LiveContainer with it.
3. **Given** an app that reads the pairing file, **When** Give It the Pairing File, **Then** it is written again.

### Edge Cases

- LiveContainer not opened (Untrusted Developer): Selo says to trust the Apple ID and try again.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Selo MUST write the pairing file where each companion app reads it.
- **FR-002**: Selo MUST put ALTCertificate.p12 (machine id as password) into SideStore and AltStore.
- **FR-003**: Selo MUST hand LiveContainer the certificate through livecontainer://certificate after the user taps Open.
- **FR-004**: All text in English; "device", never "iPhone".

### Key Entities

- **Kind**: what an app is, from its IPA (SideStore, AltStore, LiveContainer, LiveContainer+SideStore, StikDebug).

## Success Criteria *(mandatory)*

- **SC-001**: Each companion app finds its files in 100% of installs.

## Assumptions

- The installer (002) delivered the pairing file and certificate; LocalDevVPN is connected on Wi-Fi; Developer Mode is on.
- Untested on device until the owner confirms it (device batch 2: specs/004-apple-account/quickstart.md).

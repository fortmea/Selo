# Feature Specification: Standalone Pairing

**Feature Branch**: `025-standalone-pairing`

**Created**: 2026-11-29

**Status**: Built, experimental (untested on device)

**Input**: Owner, 2026-11-29: do the remaining suggestion (pair without rootshell).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Pair again from Selo (Priority: P1)

The device forgot the pairing (reset, another computer paired). In Selo › Settings › Device the
user taps Pair Again; Selo announces itself as a pairable host with the system's Bonjour; in
Settings › Privacy & Security › Developer Mode the user taps Pair with Selo and types the code
Selo posts as a notification; the new pairing file replaces the old one.

**Independent Test**: Tap Pair Again; check whether Settings lists Pair with Selo; type the code;
Settings › Device shows Connected.

**Acceptance Scenarios**:

1. **Given** Local Network access, **When** Pair Again, **Then** Developer Mode lists Pair with Selo (to confirm on a device).
2. **Given** the code typed, **When** pairing ends, **Then** Documents/Pairing.plist holds the new record.
3. **Given** no Local Network access, **When** Pair Again, **Then** one sentence says how to allow it.

## Requirements *(mandatory)*

- **FR-001**: Selo MUST announce the pairable host through the system's Bonjour (no multicast entitlement).
- **FR-002**: The pairing protocol MUST be the installer's (device-proven), with the code as a local notification.
- **FR-003**: Selo MUST keep running while the user is in Settings (silent audio, as for JIT).

## Success Criteria *(mandatory)*

- **SC-001**: Pairing without rootshell works on the owner's device, or the experiment's result is recorded in AGENTS.md.

## Assumptions

- Unknown 4 in AGENTS.md: whether iOS lists a pairable host an ordinary app registers.

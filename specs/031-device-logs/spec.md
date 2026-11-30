# Feature Specification: Crash Logs and Device Log

**Feature Branch**: `031-device-logs`

**Created**: 2026-11-30

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-30: "faça tudo" (the proposed features 027–035).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Crash Logs and Device Log (Priority: P1)

Settings lists the device's crash reports (moved by crashreportmover, read through crashreportcopymobile): read, share, delete. Device Log records syslog_relay into a file, optionally filtered, until the user taps Stop.

**Independent Test**: Follow device batch 3 (specs/027-signing-options/quickstart.md) for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Settings lists the device's crash reports (moved by crashreportmover, read through crashreportcopymobile): read, share, delete. Device Log records syslog_relay into a file, optionally filtered, until the user taps Stop.
- **FR-002**: Nothing on the user's account or device changes without their tap.

## Success Criteria *(mandatory)*

- **SC-001**: Host and simulator tests pass with zero warnings; confirmed on a device by the owner.

## Assumptions

- Untested on device until the owner confirms it.

# Feature Specification: Signing Options

**Feature Branch**: `027-signing-options`

**Created**: 2026-11-30

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-30: "faça tudo" (the proposed features 027–035).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Signing Options (Priority: P1)

The install sheet changes the app as it is signed: name, identifier, version, any device (UISupportedDevices removed); kept for refreshes and updates (an update brings its own version).

**Independent Test**: Follow device batch 3 (specs/027-signing-options/quickstart.md) for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The install sheet changes the app as it is signed: name, identifier, version, any device (UISupportedDevices removed); kept for refreshes and updates (an update brings its own version).
- **FR-002**: Nothing on the user's account or device changes without their tap.

## Success Criteria *(mandatory)*

- **SC-001**: Host and simulator tests pass with zero warnings; confirmed on a device by the owner.

## Assumptions

- Untested on device until the owner confirms it.

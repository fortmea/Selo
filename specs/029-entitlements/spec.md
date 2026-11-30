# Feature Specification: Entitlements

**Feature Branch**: `029-entitlements`

**Created**: 2026-11-30

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-30: "faça tudo" (the proposed features 027–035).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Entitlements (Priority: P1)

The install sheet lists what the app asks for (from its signature), marks what a free team's profile does not grant, and lets the user leave entitlements out of the signature (never application-identifier or the team's).

**Independent Test**: Follow device batch 3 (specs/027-signing-options/quickstart.md) for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The install sheet lists what the app asks for (from its signature), marks what a free team's profile does not grant, and lets the user leave entitlements out of the signature (never application-identifier or the team's).
- **FR-002**: Nothing on the user's account or device changes without their tap.

## Success Criteria *(mandatory)*

- **SC-001**: Host and simulator tests pass with zero warnings; confirmed on a device by the owner.

## Assumptions

- Untested on device until the owner confirms it.

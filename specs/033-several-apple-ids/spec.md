# Feature Specification: Several Apple IDs

**Feature Branch**: `033-several-apple-ids`

**Created**: 2026-11-30

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-30: "faça tudo" (the proposed features 027–035).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Several Apple IDs (Priority: P1)

Selo keeps more Apple IDs (session, team, signing key each in accounts/<email>/); Settings switches between them, adds and forgets one. Refreshing renews each app with the Apple ID that signed it, each in turn; the one in use comes back however that ends.

**Independent Test**: Follow device batch 3 (specs/027-signing-options/quickstart.md) for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Selo keeps more Apple IDs (session, team, signing key each in accounts/<email>/); Settings switches between them, adds and forgets one. Refreshing renews each app with the Apple ID that signed it, each in turn; the one in use comes back however that ends.
- **FR-002**: Nothing on the user's account or device changes without their tap.

## Success Criteria *(mandatory)*

- **SC-001**: Host and simulator tests pass with zero warnings; confirmed on a device by the owner.

## Assumptions

- Untested on device until the owner confirms it.

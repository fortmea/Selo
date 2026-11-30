# Feature Specification: Make a Source

**Feature Branch**: `034-make-source`

**Created**: 2026-11-30

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-30: "faça tudo" (the proposed features 027–035).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Make a Source (Priority: P1)

Settings › Make a Source writes an AltSource (apps.json) with the IPAs Selo keeps for the chosen apps into a folder the user saves and puts on a web server at the link given.

**Independent Test**: Follow device batch 3 (specs/027-signing-options/quickstart.md) for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Settings › Make a Source writes an AltSource (apps.json) with the IPAs Selo keeps for the chosen apps into a folder the user saves and puts on a web server at the link given.
- **FR-002**: Nothing on the user's account or device changes without their tap.

## Success Criteria *(mandatory)*

- **SC-001**: Host and simulator tests pass with zero warnings; confirmed on a device by the owner.

## Assumptions

- Untested on device until the owner confirms it.

# Feature Specification: Export the Pairing File

**Feature Branch**: `022-export-pairing`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-29: do the review's suggestions (specs/roadmap.md, Proposed). Why: Other tools, another device.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Export the Pairing File (Priority: P1)

Settings shares the pairing file (RemotePairing keys only, as other tools import it).

**Independent Test**: Follow device batch 2 (specs/004-apple-account/quickstart.md) for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Settings shares the pairing file (RemotePairing keys only, as other tools import it).
- **FR-002**: Nothing on the user's account changes without their tap; all text in English.

## Success Criteria *(mandatory)*

- **SC-001**: Host and simulator tests pass with zero warnings; confirmed on a device by the owner.

## Assumptions

- Untested on device until the owner confirms it.

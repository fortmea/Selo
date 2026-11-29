# Feature Specification: Storage

**Feature Branch**: `020-storage`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-29: do the review's suggestions (specs/roadmap.md, Proposed). Why: IPAs were never pruned.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Storage (Priority: P1)

Settings shows the IPAs kept for installed apps, other downloads and the developer disk image, and clears the other downloads.

**Independent Test**: Follow device batch 2 (specs/004-apple-account/quickstart.md) for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Settings shows the IPAs kept for installed apps, other downloads and the developer disk image, and clears the other downloads.
- **FR-002**: Nothing on the user's account changes without their tap; all text in English.

## Success Criteria *(mandatory)*

- **SC-001**: Host and simulator tests pass with zero warnings; confirmed on a device by the owner.

## Assumptions

- Untested on device until the owner confirms it.

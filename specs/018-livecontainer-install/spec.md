# Feature Specification: Install into LiveContainer

**Feature Branch**: `018-livecontainer-install`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-29: do the review's suggestions (specs/roadmap.md, Proposed). Why: Beyond the 3-app limit.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Install into LiveContainer (Priority: P1)

Catalog versions offer Install in LiveContainer (`livecontainer://install?url=`), and the install sheet offers Open in LiveContainer (share sheet) for a received IPA: no App ID used.

**Independent Test**: Follow device batch 2 (specs/004-apple-account/quickstart.md) for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Catalog versions offer Install in LiveContainer (`livecontainer://install?url=`), and the install sheet offers Open in LiveContainer (share sheet) for a received IPA: no App ID used.
- **FR-002**: Nothing on the user's account changes without their tap; all text in English.

## Success Criteria *(mandatory)*

- **SC-001**: Host and simulator tests pass with zero warnings; confirmed on a device by the owner.

## Assumptions

- Untested on device until the owner confirms it.

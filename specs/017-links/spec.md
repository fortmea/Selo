# Feature Specification: Selo Links

**Feature Branch**: `017-links`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-29: do the review's suggestions (specs/roadmap.md, Proposed). Why: One tap from a site or another app.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Selo Links (Priority: P1)

`selo://source?url=`, `selo://install?url=` and `selo://jit?bundle-id=&pid=` open Selo to add a source, offer an IPA, or serve a process's JIT.

**Independent Test**: Follow device batch 2 (specs/004-apple-account/quickstart.md) for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `selo://source?url=`, `selo://install?url=` and `selo://jit?bundle-id=&pid=` open Selo to add a source, offer an IPA, or serve a process's JIT.
- **FR-002**: Nothing on the user's account changes without their tap; all text in English.

## Success Criteria *(mandatory)*

- **SC-001**: Host and simulator tests pass with zero warnings; confirmed on a device by the owner.

## Assumptions

- Untested on device until the owner confirms it.

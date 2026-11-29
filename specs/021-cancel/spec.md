# Feature Specification: Cancel and Quiet Reads

**Feature Branch**: `021-cancel`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-29: do the review's suggestions (specs/roadmap.md, Proposed). Why: Long tasks blocked the screens.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Cancel and Quiet Reads (Priority: P1)

A running task has Stop (`selo_cancel`: it ends with "Cancelled."); reads of Selo's own files (account, apps, peek, storage, pairing export) run beside a task instead of waiting.

**Independent Test**: Follow device batch 2 (specs/004-apple-account/quickstart.md) for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A running task has Stop (`selo_cancel`: it ends with "Cancelled."); reads of Selo's own files (account, apps, peek, storage, pairing export) run beside a task instead of waiting.
- **FR-002**: Nothing on the user's account changes without their tap; all text in English.

## Success Criteria *(mandatory)*

- **SC-001**: Host and simulator tests pass with zero warnings; confirmed on a device by the owner.

## Assumptions

- Untested on device until the owner confirms it.

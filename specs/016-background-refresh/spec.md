# Feature Specification: Background Refresh

**Feature Branch**: `016-background-refresh`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-29: do the review's suggestions (specs/roadmap.md, Proposed). Why: Fewer expired apps.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Background Refresh (Priority: P1)

iOS wakes Selo every few hours (background app refresh); when an app ends within two days Selo refreshes, LocalDevVPN permitting; the reminder stays as the fallback.

**Independent Test**: Follow device batch 2 (specs/004-apple-account/quickstart.md) for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: iOS wakes Selo every few hours (background app refresh); when an app ends within two days Selo refreshes, LocalDevVPN permitting; the reminder stays as the fallback.
- **FR-002**: Nothing on the user's account changes without their tap; all text in English.

## Success Criteria *(mandatory)*

- **SC-001**: Host and simulator tests pass with zero warnings; confirmed on a device by the owner.

## Assumptions

- Untested on device until the owner confirms it.

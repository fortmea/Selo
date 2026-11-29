# Feature Specification: Refresh from Shortcuts

**Feature Branch**: `015-refresh-shortcut`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-29: do the review's suggestions (specs/roadmap.md, Proposed). Why: Refresh without remembering.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Refresh from Shortcuts (Priority: P1)

A Shortcuts action "Refresh Apps" (App Intent, no extension, no App ID) refreshes the apps; usable in automations such as when charging.

**Independent Test**: Follow device batch 2 (specs/004-apple-account/quickstart.md) for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A Shortcuts action "Refresh Apps" (App Intent, no extension, no App ID) refreshes the apps; usable in automations such as when charging.
- **FR-002**: Nothing on the user's account changes without their tap; all text in English.

## Success Criteria *(mandatory)*

- **SC-001**: Host and simulator tests pass with zero warnings; confirmed on a device by the owner.

## Assumptions

- Untested on device until the owner confirms it.

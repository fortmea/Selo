# Feature Specification: Continuous Integration

**Feature Branch**: `014-ci`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-29: do the review's suggestions (specs/roadmap.md, Proposed). Why: Tests ran only on tags.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Continuous Integration (Priority: P1)

Every push to main and every pull request runs the core's tests, the installer's build and the app's tests on macOS.

**Independent Test**: Follow device batch 2 (specs/004-apple-account/quickstart.md) for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Every push to main and every pull request runs the core's tests, the installer's build and the app's tests on macOS.
- **FR-002**: Nothing on the user's account changes without their tap; all text in English.

## Success Criteria *(mandatory)*

- **SC-001**: Host and simulator tests pass with zero warnings; confirmed on a device by the owner.

## Assumptions

- Untested on device until the owner confirms it.

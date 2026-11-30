# Feature Specification: App Data Backup

**Feature Branch**: `030-data-backup`

**Created**: 2026-11-30

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-30: "faça tudo" (the proposed features 027–035).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - App Data Backup (Priority: P1)

An app's container (Documents, Library; caches left out) backs up into a zip in Selo, shared or restored over the app's data (from Settings › Backups or a zip from Files). Only apps signed for development (get-task-allow) open through house_arrest.

**Independent Test**: Follow device batch 3 (specs/027-signing-options/quickstart.md) for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: An app's container (Documents, Library; caches left out) backs up into a zip in Selo, shared or restored over the app's data (from Settings › Backups or a zip from Files). Only apps signed for development (get-task-allow) open through house_arrest.
- **FR-002**: Nothing on the user's account or device changes without their tap.

## Success Criteria *(mandatory)*

- **SC-001**: Host and simulator tests pass with zero warnings; confirmed on a device by the owner.

## Assumptions

- Untested on device until the owner confirms it.

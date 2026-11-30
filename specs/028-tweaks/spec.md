# Feature Specification: Tweak Injection

**Feature Branch**: `028-tweaks`

**Created**: 2026-11-30

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-30: "faça tudo" (the proposed features 027–035).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Tweak Injection (Priority: P1)

The install sheet adds dylibs and .deb packages (gzip, xz, lzma, zstd): libraries go into Frameworks/, tweaks get a load command in the app's executable, jailbreak paths (Substrate, the package's libraries) point into the app; a missing one is named. Kept in tweaks/ for full refreshes.

**Independent Test**: Follow device batch 3 (specs/027-signing-options/quickstart.md) for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The install sheet adds dylibs and .deb packages (gzip, xz, lzma, zstd): libraries go into Frameworks/, tweaks get a load command in the app's executable, jailbreak paths (Substrate, the package's libraries) point into the app; a missing one is named. Kept in tweaks/ for full refreshes.
- **FR-002**: Nothing on the user's account or device changes without their tap.

## Success Criteria *(mandatory)*

- **SC-001**: Host and simulator tests pass with zero warnings; confirmed on a device by the owner.

## Assumptions

- Untested on device until the owner confirms it.

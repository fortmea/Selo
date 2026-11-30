# Feature Specification: All Apps on the Device

**Feature Branch**: `032-device-apps`

**Created**: 2026-11-30

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-30: "faça tudo" (the proposed features 027–035).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - All Apps on the Device (Priority: P1)

Settings › All Apps lists every user app: version, size, who signed it (App Store, Selo, the user's team, another team). Delete, back up, and Keep It Refreshed for an app the user's team signed with another tool (its profiles renewed like Selo's; without an IPA a full refresh asks for one).

**Independent Test**: Follow device batch 3 (specs/027-signing-options/quickstart.md) for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Settings › All Apps lists every user app: version, size, who signed it (App Store, Selo, the user's team, another team). Delete, back up, and Keep It Refreshed for an app the user's team signed with another tool (its profiles renewed like Selo's; without an IPA a full refresh asks for one).
- **FR-002**: Nothing on the user's account or device changes without their tap.

## Success Criteria *(mandatory)*

- **SC-001**: Host and simulator tests pass with zero warnings; confirmed on a device by the owner.

## Assumptions

- Untested on device until the owner confirms it.

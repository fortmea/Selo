# Feature Specification: Refresh

**Feature Branch**: `006-refresh`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Roadmap 006: Refresh: apps and Selo itself before 7 days, through misagent; reminders.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Refresh before the 7 days end (Priority: P1)

Apps signed with a free Apple ID stop after 7 days. The Apps tab shows the days left for each (Selo too); Refresh All renews them: new profiles installed through the device's profile service when the certificate is the same (nothing re-signed), else signed and installed again from the kept IPA. Two days before the first one ends, a notification reminds the user.

**Independent Test**: Install an app, tap Refresh All: its days left go back to 7 without reinstalling.

**Acceptance Scenarios**:

1. **Given** apps signed with Selo's certificate, **When** Refresh All, **Then** each gets new profiles and shows 7 days left.
2. **Given** Selo itself signed by the installer with the delivered certificate, **When** refreshed, **Then** it gets a new profile; if its certificate changed, Selo says to run the installer line.
3. **Given** an app deleted on the Home Screen, **When** refreshing, **Then** Selo forgets it.
4. **Given** apps that end in less than two days, **When** the Apps tab opens, **Then** it offers Refresh all now.

### Edge Cases

- An App ID that expired: registered again and the app signed again.
- The kept IPA is gone: downloaded again from where it came, else one sentence.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Selo MUST show the days left of every app it installed and of itself.
- **FR-002**: Refresh MUST use new profiles alone when the certificate is unchanged.
- **FR-003**: Refresh MUST sign again from the kept IPA otherwise (Selo itself excepted).
- **FR-004**: Selo MUST schedule a local notification two days before the first app ends.
- **FR-005**: Selo MUST forget apps no longer on the device.
- **FR-006**: All text in English; "device", never "iPhone".

### Key Entities

- **Reminder**: one local notification at the first end minus two days.

## Success Criteria *(mandatory)*

- **SC-001**: A quick refresh of 3 apps takes under 30 seconds.
- **SC-002**: The reminder date is right in 100% of host tests.

## Assumptions

- The installer (002) delivered the pairing file and certificate; LocalDevVPN is connected on Wi-Fi; Developer Mode is on.
- Untested on device until the owner confirms it (device batch 2: specs/004-apple-account/quickstart.md).

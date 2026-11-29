# Feature Specification: Install IPAs

**Feature Branch**: `005-install-ipas`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Roadmap 005: Install IPAs: Files, share sheet, link; sign and install.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Install an IPA from Files, the share sheet or a link (Priority: P1)

The user taps + and picks an IPA in Files, or shares one to Selo, or pastes a link. Selo shows the app's name and version, offers to remove its extensions (each takes an App ID), then signs it with the user's certificate and installs it.

**Independent Test**: Install a small IPA from Files with LocalDevVPN connected; it appears on the Home Screen and in Selo's Apps.

**Acceptance Scenarios**:

1. **Given** an IPA in Files, **When** the user picks it and taps Install, **Then** it is installed and listed with its days left.
2. **Given** an app that needs a new App ID and App IDs of apps not on this device, **When** it installs, **Then** Selo asks: a new App ID or one of those (roadmap rule).
3. **Given** a free team without App IDs left, **When** it installs, **Then** Selo offers only App IDs of apps not on this device, or says when one frees up.
4. **Given** an app already on the device installed by another tool (e.g. a modified YouTube), **When** its IPA is installed and the user picks "Replace … keeping its data", **Then** it is installed over it with its App ID, no new App ID made.
5. **Given** SideStore, AltStore, LiveContainer+SideStore or StikDebug, **When** installed, **Then** it gets the pairing file (and SideStore/AltStore their certificate).

### Edge Cases

- A file that is not an IPA: one sentence, nothing installed.
- An app on the device under the same identifier: the new install takes another one (never replaces another app).
- Developer Mode off or LocalDevVPN not connected: one sentence each.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Selo MUST accept IPAs from Files, from other apps (Open in / share) and from a link.
- **FR-002**: Selo MUST show name, version and identifier before installing, and offer Remove extensions when there are any.
- **FR-003**: Every new install MUST offer, optionally, any App ID the team has instead of a new one: the same app's on the device first (a reinstall that keeps its data), then App IDs of apps not on the device, then other apps on the device (which it replaces); extensions' App IDs are not offered (owner, 2026-11-29).
- **FR-004**: Selo MUST register the device, use one App ID per app and extension (an app group for the stores and LiveContainer), get profiles, sign, install and record the app.
- **FR-005**: Selo MUST keep the IPA for a full refresh, in its private folder.
- **FR-006**: All text in English; "device", never "iPhone".

### Key Entities

- **Installed app**: identifier as installed, original identifier, name, version, end of its profiles, kind, certificate, IPA kept, catalog origin.

## Success Criteria *(mandatory)*

- **SC-001**: A 50 MB IPA installs in under 3 minutes on Wi-Fi.
- **SC-002**: No install ever replaces another app without the user picking its App ID.

## Assumptions

- The installer (002) delivered the pairing file and certificate; LocalDevVPN is connected on Wi-Fi; Developer Mode is on.
- Untested on device until the owner confirms it (device batch 2: specs/004-apple-account/quickstart.md).

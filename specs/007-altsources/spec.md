# Feature Specification: AltSources

**Feature Branch**: `007-altsources`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Roadmap 007: AltSources: browse, install, updates.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Browse and install from sources (Priority: P1)

The Sources tab lists Selo's picks (LiveContainer, LiveContainer + SideStore, SideStore, AltStore, from their GitHub releases) and every app of the user's AltSources. The user opens an app, picks a version (source and channel) and installs it; later the Apps tab offers its update.

**Independent Test**: Open Sources, install LiveContainer; add a source by address; remove one.

**Acceptance Scenarios**:

1. **Given** the default sources, **When** Sources opens, **Then** apps are listed, searchable.
2. **Given** a source address, **When** added, **Then** it is checked as an AltSource and its apps appear.
3. **Given** an app installed from a source that now offers another version, **When** the Apps tab opens, **Then** it offers Update to that version, keeping its App IDs.

### Edge Cases

- A source that does not answer: its error is shown and its cached apps stay.
- A download that does not match its published SHA-256: refused.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Selo MUST list apps of its picks and of the user's sources, one entry per app with one version per source and channel.
- **FR-002**: Selo MUST let the user add (validated), remove and re-add suggested sources.
- **FR-003**: Selo MUST download, verify (size, SHA-256 when given) and install a chosen version.
- **FR-004**: Selo MUST offer updates from the same source and channel.
- **FR-005**: All text in English; "device", never "iPhone".

### Key Entities

- **Source**: address, name, last error.
- **Catalog app**: identifier, name, icon, versions.

## Success Criteria *(mandatory)*

- **SC-001**: The catalog loads in under 10 seconds on Wi-Fi.
- **SC-002**: An update keeps the app's data and App IDs.

## Assumptions

- The installer (002) delivered the pairing file and certificate; LocalDevVPN is connected on Wi-Fi; Developer Mode is on.
- Untested on device until the owner confirms it (device batch 2: specs/004-apple-account/quickstart.md).

# Feature Specification: JIT

**Feature Branch**: `009-jit`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Roadmap 009: JIT: DDI, launch and attach, scripts for listed apps.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Enable JIT for an app (Priority: P1)

For an app Selo installed, Enable JIT mounts Apple's developer disk image the first time (asking before downloading it), launches the app under the debugger and serves the apps that ask for JIT pages, as StikDebug does.

**Independent Test**: Enable JIT for an emulator installed through Selo; it opens with JIT.

**Acceptance Scenarios**:

1. **Given** no disk image on the device, **When** Enable JIT, **Then** Selo asks before downloading it, then installs it.
2. **Given** the image, **When** Enable JIT, **Then** the app opens with JIT.

### Edge Cases

- LiveContainer: the debugger stays attached while it runs, so the apps it starts get JIT; Selo keeps running in the background meanwhile (silent audio).
- A disk image already mounted by another tool (StikDebug, Xcode): used as it is, nothing downloaded.
- Developer Mode off: one sentence.
- The user declines the download: nothing is downloaded.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Selo MUST ask before downloading the developer disk image.
- **FR-002**: Selo MUST launch the app and attach the debugger over LocalDevVPN, serving listed apps' JIT requests.
- **FR-003**: All text in English; "device", never "iPhone".

### Key Entities

- **Developer disk image**: Apple's cryptex, personalised for the device by Apple's TSS.

## Success Criteria *(mandatory)*

- **SC-001**: JIT starts within 30 seconds once the image is installed.

## Assumptions

- The installer (002) delivered the pairing file and certificate; LocalDevVPN is connected on Wi-Fi; Developer Mode is on.
- Untested on device until the owner confirms it (device batch 2: specs/004-apple-account/quickstart.md).

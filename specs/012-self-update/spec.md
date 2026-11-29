# Feature Specification: Selo Updates Itself

**Feature Branch**: `012-self-update`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-29: the app must manage its own update, so the user never needs rootshell again.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Update Selo from inside Selo (Priority: P1)

When a newer Selo is published, the Apps tab offers Update Selo to that version. Selo downloads its unsigned package from its GitHub releases, signs it with the user's certificate under its own App ID and installs it over itself; iOS closes it and the user opens it again, with apps, sign-in and the installer's files kept. A refresh that must sign Selo again (its certificate changed) uses its own release the same way.

**Independent Test**: With alpha.N installed, publish alpha.N+1; Update Selo; Selo reopens as alpha.N+1.

**Acceptance Scenarios**:

1. **Given** a prerelease build and a newer prerelease, **When** Selo checks, **Then** it offers it; a stable build is offered only stable releases.
2. **Given** Update Selo, **When** it ends, **Then** Selo closes and opens again updated, its Documents and records kept.
3. **Given** Selo signed with a certificate that changed, **When** Refresh All, **Then** Selo is signed again from its release instead of asking for rootshell.

### Edge Cases

- GitHub does not answer: one sentence, nothing changes.
- The download is not Selo: refused.
- Checks at most once an hour (GitHub's unauthenticated limit).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Selo MUST compare its version with its releases (semantic versions; stable builds follow stable releases, prereleases follow both).
- **FR-002**: Selo MUST update itself only when the user taps Update.
- **FR-003**: The update MUST keep Selo's identifier, App ID and certificate, and its Documents.
- **FR-004**: Selo MUST record the update before installing (iOS ends Selo when the install finishes).
- **FR-005**: All text in English; "device", never "iPhone" except naming the products.

### Key Entities

- **Release**: version, Selo.ipa address, prerelease or not.

## Success Criteria *(mandatory)*

- **SC-001**: Updating takes under 2 minutes on Wi-Fi; the user never opens rootshell.

## Assumptions

- Untested on device until the owner confirms it (device batch 2: specs/004-apple-account/quickstart.md).

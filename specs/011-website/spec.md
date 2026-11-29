# Feature Specification: Project Website

**Feature Branch**: `011-website`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-29: the project's site.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Learn what Selo is and install it (Priority: P1)

A visitor opens https://fortmea.github.io/Selo/ on their device, reads what Selo does, follows the four install steps (with a Copy button for the install line) and finds answers to the usual questions.

**Independent Test**: Open the site on a phone and a computer; copy the install line.

**Acceptance Scenarios**:

1. **Given** a phone-width screen, **When** the site opens, **Then** nothing is cut off and the install line can be copied.
2. **Given** dark mode, **When** the site opens, **Then** it follows it.
3. **Given** the FAQ, **When** read, **Then** it covers free Apple IDs, the password, LocalDevVPN, Selo expiring, companion apps and the source.

### Edge Cases

- The clipboard is not allowed: the line is selected instead.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The site MUST be served by GitHub Pages from `docs/` next to `install.sh`, one static page, no third-party assets or trackers.
- **FR-002**: It MUST show the install steps and the install line with Copy.
- **FR-003**: It MUST say Selo is early alpha and not affiliated with Apple.
- **FR-004**: All text in English; "device", never "iPhone" except naming the products.

### Key Entities

- **Page**: `docs/index.html`.

## Success Criteria *(mandatory)*

- **SC-001**: The page loads with one request plus none (inline CSS, SVG and script).

## Assumptions

- Untested on device until the owner confirms it (device batch 2: specs/004-apple-account/quickstart.md).

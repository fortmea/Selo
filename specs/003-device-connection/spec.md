# Feature Specification: Device Connection in the App

**Feature Branch**: `003-device-connection`

**Created**: 2026-11-29

**Status**: Draft

**Input**: Roadmap 003: "Device connection in the app: Rust core as a static library, tunnel over LocalDevVPN with the delivered pairing file."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See that Selo reaches the device (Priority: P1)

The user opens Selo after the installer ran. A Device section tells them whether Selo can talk to
the device's own services through LocalDevVPN with the pairing file it was given: the device's
name, model, system version and whether Developer Mode is on, or one plain sentence on what to
fix (no pairing file, LocalDevVPN not connected, the device refused the pairing).

**Why this priority**: Every later feature (installing, refreshing, JIT) goes through this
connection; it is the first thing to prove on a device inside a normal app.

**Independent Test**: With the installer's files in place and LocalDevVPN connected, open Selo:
the Device section shows the device's name and system version. Disconnect LocalDevVPN and tap
Check again: it says LocalDevVPN is not connected.

**Acceptance Scenarios**:

1. **Given** a valid pairing file and LocalDevVPN connected on Wi-Fi, **When** Selo checks,
   **Then** it shows Connected with the device's name, model, system version and Developer Mode.
2. **Given** LocalDevVPN is not connected, **When** Selo checks, **Then** it shows "LocalDevVPN is
   not connected: open it and tap Connect."
3. **Given** no pairing file, **When** Selo checks, **Then** it says to run the installer line,
   without trying the network.
4. **Given** a check is running, **When** the user waits, **Then** the screen stays responsive and
   shows that it is checking; it ends within 60 seconds either way.

### Edge Cases

- The device no longer accepts the pairing (reset, other host): says to run the installer line
  again to pair anew.
- The app goes to the background during a check: the result is shown when it comes back, or the
  check is repeated.
- Checks are never run twice at the same time.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Selo MUST check the device connection when it comes to the front (after the
  delivery check) and when the user taps Check, one check at a time.
- **FR-002**: The check MUST use the delivered `Pairing.plist` and the same device code the
  installer uses (one implementation for both).
- **FR-003**: Selo MUST show, for a working connection: device name, model, system version,
  Developer Mode on/off; for a failed one, one plain sentence with what to do.
- **FR-004**: The check MUST NOT block the screen and MUST end within 60 seconds.
- **FR-005**: Selo MUST keep the host identity the device sees for its handshakes in its own
  private storage (never in Documents) and reuse it.
- **FR-006**: Nothing is sent anywhere but to the device through LocalDevVPN.
- **FR-007**: All text in English; "device", never "iPhone".

### Key Entities

- **Device status**: connected (name, model, system version, Developer Mode) or not (reason).

## Success Criteria *(mandatory)*

- **SC-001**: With LocalDevVPN connected, the Device section shows Connected within 15 seconds
  of opening Selo.
- **SC-002**: Each failure case above shows its own sentence in 100% of tries.
- **SC-003**: The screen answers touches during a check.

## Assumptions

- The installer (002) delivered `Pairing.plist`; LocalDevVPN is installed.
- Local network access may be asked by iOS on first use; Selo explains it.
- Untested on device until the owner confirms it.

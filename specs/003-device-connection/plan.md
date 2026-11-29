# Implementation Plan: Device Connection in the App

**Branch**: `003-device-connection` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

## Summary

`core/` becomes a library (`selo_core`: the device, pairing, signing and Apple modules) plus the
installer binary. The library is also built as a static library for iOS and exposes one C
function, `selo_device_status`, which reads the delivered pairing record, checks LocalDevVPN,
opens the tunnel session and returns the device's properties as JSON. The app calls it on a
background task and shows a Device section.

## Technical Context

**Language/Version**: Rust 1.97 (targets `aarch64-apple-ios`, `aarch64-apple-ios-sim`,
`wasm32-wasip1`, host), Swift 6, Xcode 26.5

**Primary Dependencies**: none new; `serde_json` (already) for the JSON answer

**Storage**: host identity (`host.plist`, `host-uuid`) in the app's Application Support

**Testing**: `cargo test` (FFI answer without a pairing file); Swift Testing for decoding;
simulator run; device batch 2

**Target Platform**: iOS/iPadOS (deployment 26.0, supported 27)

**Constraints**: one check at a time, 60 s bound, no main-thread blocking, zero warnings

## Constitution Check

| Principle | Check | Result |
|-----------|-------|--------|
| I | No extension; app stays one target | Pass |
| II | Reuses the installer's (BariStore-derived) code, credited | Pass |
| III | No Apple account use; pairing record read only | Pass |
| IV | Host tests + device batch 2; untested on device | Pass |
| V | One C function, one Swift file, no new dependency | Pass |

## Design decisions

- The core's own runtime (`rt`) and its native socket layer (`rootshell/native.rs`, std sockets
  with rootshell's rules) run on iOS as they run in host tests; tokio with threads (AGENTS.md's
  proposal) is not needed for one check at a time. Revisit when long installs need parallel work.
- A C ABI (one function + free) instead of uniffi: one call, JSON in/out; uniffi would add a
  generator and a dependency for one function.
- Xcode builds the static library in a pre-build script (`app/build-core.sh`) for the platform
  being built; the header is `app/Selo/SeloCore.h` via a bridging header.

## Project Structure

```text
core/src/lib.rs          # library root: shared modules
core/src/ffi.rs          # selo_device_status, selo_free (not on wasm)
core/src/{main,install,ui}.rs   # installer binary (uses selo_core::…)
app/build-core.sh        # cargo build for the Xcode platform
app/Selo/SeloCore.h, Selo-Bridging-Header.h
app/Selo/DeviceStatus.swift     # call, decode, state
app/Selo/StatusView.swift       # Device section
```

## Complexity Tracking

None.

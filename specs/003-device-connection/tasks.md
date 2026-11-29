---

description: "Tasks for the device connection in the app"
---

# Tasks: Device Connection in the App

**Tests**: Required (constitution IV).

## Phase 1: Setup

- [X] T001 Split `core/`: `src/lib.rs` (`selo_core`, shared modules public, `logf!` exported), `[lib] crate-type = ["staticlib", "rlib"]`; the binary keeps `main.rs`, `install.rs`, `ui.rs` and uses `selo_core::…`; `cargo test`, wasm and host builds with zero warnings
- [X] T002 `state::set_home(path)` so the app chooses the folder (Application Support/Selo); the installer keeps `~/.selo`

## Phase 2: User Story 1 - See that Selo reaches the device (P1)

- [X] T003 [P] [US1] Write `core/src/ffi.rs` (not on wasm): `selo_device_status(documents, support)` per contracts/ffi.md (pairing record from `Documents/Pairing.plist`, `session::route`, `Session::open` within 45 s, `services::developer_mode`, properties `DeviceName`, `ProductType`, `ProductVersion`), whole call bounded at 60 s; `selo_free`; test: no pairing file → `{"connected":false,"error":"No pairing file: run the installer line in rootshell."}` without network
- [X] T004 [P] [US1] Write `app/build-core.sh` (cargo build --release for `aarch64-apple-ios` or `aarch64-apple-ios-sim` by `$PLATFORM_NAME`, copy `libselo_core.a` to `$DERIVED_FILE_DIR`), `app/Selo/SeloCore.h`, `app/Selo/Selo-Bridging-Header.h`; wire them in `app/project.yml` (pre-build script, library search path, `-lselo_core`, bridging header)
- [X] T005 [US1] Write `app/Selo/DeviceStatus.swift`: `enum DeviceStatus { checking, connected(name, model, version, developerMode), failed(reason) }`, JSON decoding, `check()` off the main actor, one at a time; tests in `app/SeloTests/DeviceStatusTests.swift` (decode connected, failed, unreadable → failed "Selo could not read the answer.")
- [X] T006 [US1] Device section in `app/Selo/StatusView.swift` (status rows, Check button disabled while checking), check after the delivery check on `.active`; `NSLocalNetworkUsageDescription` in Info.plist
- [X] T007 [US1] Simulator run: no pairing file → the run-the-installer sentence

## Phase 3: Polish

- [X] T008 Release workflow: Rust iOS targets on the macOS job; README/AGENTS/roadmap; device batch 2 in `specs/003-device-connection/quickstart.md`

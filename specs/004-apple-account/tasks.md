---

description: "Tasks for apple account in the app"
---

# Tasks: Apple Account in the App

**Tests**: Required (constitution IV).

## Implementation

- [X] T001 [US1] Restore from upstream BariStore what the app needs: `p12::open`, portal `adopt`, `group_id`, `assign_group`, AppId name/features, services `uninstall`, `install_profile`, AFC `read_file`, `record::to_remote_only_xml`, `bundle::peek`, `drop_extensions` (`core/src/`)
- [X] T002 [US1] TLS bridge: `rootshell/native.rs` `Tls` callbacks and `Entry::Tls`; `app/Selo/TLS.swift` (NWConnection, blocking calls with time limits)
- [X] T003 [US1] `core/src/engine/mod.rs`: events (`step`, `progress`, `ask`, `open_url`), `call`, operations `device`, `account`, `signIn`, `signOut`, `chooseTeam`; adopt the delivered certificate
- [X] T004 [US1] `core/src/ffi.rs`: `selo_start`, `selo_call`, `selo_answer`, `selo_free`; test through the C functions (no pairing file, unknown op, refused TLS)
- [X] T005 [US1] `app/Selo/Core.swift` (operations, task state, events on the main actor), `TaskView.swift`, `Models.swift`; Settings tab with sign-in and team
- [X] T006 [US1] Simulator: real core calls in tests; the catalog fetched over the TLS bridge (42 apps, 8 sources)

## Polish

- [X] T007 `cargo test`, wasm and iOS builds and the app's tests with zero warnings; roadmap, AGENTS.md, README; device batch 2 steps in specs/004-apple-account/quickstart.md

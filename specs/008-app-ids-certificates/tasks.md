---

description: "Tasks for app ids and certificates"
---

# Tasks: App IDs and Certificates

**Tests**: Required (constitution IV).

## Implementation

- [X] T001 [US1] `engine/mod.rs`: the five operations; `signing_cert` asks before revoking when the team is full
- [X] T002 [US1] `app/Selo/SigningViews.swift`: Certificates (revoke with confirmation, export with share sheet and password, import with password) and App IDs

## Polish

- [X] T003 `cargo test`, wasm and iOS builds and the app's tests with zero warnings; roadmap, AGENTS.md, README; device batch 2 steps in specs/004-apple-account/quickstart.md

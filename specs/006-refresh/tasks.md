---

description: "Tasks for refresh"
---

# Tasks: Refresh

**Tests**: Required (constitution IV).

## Implementation

- [X] T001 [US1] `engine/apps.rs`: `refresh` (quick, then full), `forget_missing`, Selo's entry (`with_selo`, delivered certificate)
- [X] T002 [US1] `app/Selo/Reminder.swift` and tests (`ReminderTests`: two days before, none when too late)
- [X] T003 [US1] Apps tab: days left, Refresh All, refresh per app, the two-day banner

## Polish

- [X] T004 `cargo test`, wasm and iOS builds and the app's tests with zero warnings; roadmap, AGENTS.md, README; device batch 2 steps in specs/004-apple-account/quickstart.md

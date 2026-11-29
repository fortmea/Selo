---

description: "Tasks for selo updates itself"
---

# Tasks: Selo Updates Itself

## Implementation

- [X] T001 [US1] `core/src/release.rs` with tests (order, stable first for the installer, updates by channel, exact version); the installer's `download_selo` uses it
- [X] T002 [US1] `engine/apps.rs`: `check_selo`, `update_selo`, `selo_from_release`, Selo's record saved before its install, full refresh of Selo from its release
- [X] T003 [US1] App: Apps tab banner (checked at most hourly), Settings › Check for Updates

## Polish

- [X] T004 Tests and builds with zero warnings; roadmap, AGENTS.md, README

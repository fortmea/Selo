---

description: "Tasks for install ipas"
---

# Tasks: Install IPAs

**Tests**: Required (constitution IV).

## Implementation

- [X] T001 [US1] `core/src/engine/apps.rs`: registry, kinds, identifiers, `fit_app_ids` with `choose_app_id`, `prepare_and_sign`, `alt_certificate`, `install`, `peek`; tests (identifiers, kinds, fresh identifiers)
- [X] T002 [US1] `app/Selo/AppsView.swift`: list, + menu (Files, link), install sheet with Remove extensions, `onOpenURL`; Info.plist document type `com.apple.itunes.ipa`

- [X] T004 [US1] `candidates` (every team App ID but extensions', same app on the device first) and `choose_app_id` asked on every new install; test `app_ids_to_take` (owner, 2026-11-29)

## Polish

- [X] T003 `cargo test`, wasm and iOS builds and the app's tests with zero warnings; roadmap, AGENTS.md, README; device batch 2 steps in specs/004-apple-account/quickstart.md

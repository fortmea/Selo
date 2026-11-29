---

description: "Tasks for jit"
---

# Tasks: JIT

**Tests**: Required (constitution IV).

## Implementation

- [X] T001 [US1] `core/src/device/jit.rs`, `xpc.rs` file transfer and `from_plist` restored (with their tests), `http` HEAD
- [X] T002 [US1] `engine/apps.rs` `jit`; Apps tab menu Enable JIT

- [X] T003 [US1] A disk image mounted by another tool counts as installed (the debugger service listed; cryptexd's EEXIST accepted); test `a_mounted_image_is_not_an_error` (owner's device, 2026-11-29)

- [X] T004 [US1] LiveContainer keeps the debugger attached and served until it closes (its apps ask for JIT while it runs); Selo stays running behind it with silent audio (`UIBackgroundModes` audio, `KeepAlive.swift`, event `keepAlive`) (owner's device, 2026-11-29)

- [X] T005 [US1] LiveContainer: attach to the process already running (CoreDevice `listprocesses`, matched by installation_proxy's Path; test `running_app_is_found_by_its_bundle`), never relaunch it

- [X] T006 [US1] Attach to and serve every running process of LiveContainer's bundle (its own and LiveProcess, when the app does not use LiveContainer's bundle ID); log the processes found

## Polish

- [X] T003 `cargo test`, wasm and iOS builds and the app's tests with zero warnings; roadmap, AGENTS.md, README; device batch 2 steps in specs/004-apple-account/quickstart.md

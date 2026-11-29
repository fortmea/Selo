---

description: "Tasks for jit"
---

# Tasks: JIT

**Tests**: Required (constitution IV).

## Implementation

- [X] T001 [US1] `core/src/device/jit.rs`, `xpc.rs` file transfer and `from_plist` restored (with their tests), `http` HEAD
- [X] T002 [US1] `engine/apps.rs` `jit`; Apps tab menu Enable JIT

- [X] T003 [US1] A disk image mounted by another tool counts as installed (the debugger service listed; cryptexd's EEXIST accepted); test `a_mounted_image_is_not_an_error` (owner's device, 2026-11-29)

## Polish

- [X] T003 `cargo test`, wasm and iOS builds and the app's tests with zero warnings; roadmap, AGENTS.md, README; device batch 2 steps in specs/004-apple-account/quickstart.md

---

description: "Tasks for jit scripts"
---

# Tasks: JIT Scripts

- [X] T001 [US1] `core/src/device/script.rs` (JavaScriptCore C API, requests to the debugger's task) and `assets/jit/universal.js` (Selo's own, MIT) with tests on macOS
- [X] T002 [US1] `jit.rs`: `Driver`, `drive`, `run_script`, `serve_pid`, TXM from the model; legacy kept native; `jitPid` operation
- [X] T003 [US1] App: links, return to LiveContainer when serving starts, JIT help in Settings
- [X] T004 [US1] LiveContainer's link without pid (served by bundle id) and the later one with pid and script; a newer JIT request replaces the running one; script-data as base64 or text (owner's device, alpha.14 did nothing)
- [X] T005 Tests, roadmap, AGENTS.md

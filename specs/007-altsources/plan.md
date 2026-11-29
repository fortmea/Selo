# Implementation Plan: AltSources

**Branch**: `007-altsources` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

## Summary

Port BariStore's store.rs into `engine/store.rs` (picks, AltSource parsing, merge, cache, verified download), plus `catalog`, `add_source`, `remove_source`, `find`, `offer`, `updates`. `CatalogView.swift` with app pages and a sources list.

## Technical Context

**Language/Version**: Rust 1.97 (`aarch64-apple-ios`, `-sim`, `wasm32-wasip1`, host), Swift 6, Xcode 26.5

**Primary Dependencies**: none new (Network.framework, UserNotifications are system frameworks)

**Storage**: the core's private folder (Application Support/Selo): `account.plist`, `team.json`, `signing-key.der`, `installed.json`, `catalog.json`, `sources.json`, `ipas/`

**Testing**: `cargo test` (fixed vectors, the C functions), Swift Testing in the simulator (real core calls); device batch 2

**Constraints**: one operation at a time; long operations in the task sheet; zero warnings

## Constitution Check

| Principle | Check | Result |
|-----------|-------|--------|
| I | No extension; one app target | Pass |
| II | Code derived from BariStore (MIT), each file says so; StikDebug (AGPL) read for behaviour only | Pass |
| III | No password stored; revoke and sign-out only after the user confirms; free limits shown | Pass |
| IV | Host tests; untested on device; device batch 2 | Pass |
| V | System TLS and frameworks, no new dependency, no dead code | Pass |

## Contracts

The app ↔ core interface: [specs/004-apple-account/contracts/ffi.md](../004-apple-account/contracts/ffi.md).

# Implementation Plan: Selo Links

**Branch**: `017-links` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

## Summary

`selo://source?url=`, `selo://install?url=` and `selo://jit?bundle-id=&pid=` open Selo to add a source, offer an IPA, or serve a process's JIT.

## Constitution Check

| Principle | Result |
|-----------|--------|
| I No extension, one App ID | Pass |
| II Own code; StikDebug (AGPL) read for behaviour only | Pass |
| III Account changes only on the user's tap | Pass |
| IV Tests; untested on device | Pass |
| V System frameworks, no dependency | Pass |

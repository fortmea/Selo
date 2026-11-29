# Implementation Plan: JIT Scripts

**Branch**: `026-jit-scripts` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

## Summary

JIT on iOS 26+: Selo runs JIT scripts in JavaScriptCore with the functions they expect, its own universal driver (commands 0 detach, 1 prepare region, 2 run the app's script; 0x68/0x69), and answers LiveContainer's JIT enabler link (`stikdebug://enable-jit`, also `stikjit://` and `selo://jit`) with the named or given script, then opens LiveContainer again.

## Constitution Check

| Principle | Result |
|-----------|--------|
| I No extension, one App ID | Pass |
| II Own code; StikDebug (AGPL) read for behaviour only | Pass |
| III Account changes only on the user's tap | Pass |
| IV Tests; untested on device | Pass |
| V System frameworks, no dependency | Pass |

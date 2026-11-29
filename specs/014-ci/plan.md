# Implementation Plan: Continuous Integration

**Branch**: `014-ci` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

## Summary

Every push to main and every pull request runs the core's tests, the installer's build and the app's tests on macOS.

## Constitution Check

| Principle | Result |
|-----------|--------|
| I No extension, one App ID | Pass |
| II Own code; StikDebug (AGPL) read for behaviour only | Pass |
| III Account changes only on the user's tap | Pass |
| IV Tests; untested on device | Pass |
| V System frameworks, no dependency | Pass |

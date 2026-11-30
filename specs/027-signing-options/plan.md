# Implementation Plan: Signing Options

**Branch**: `027-signing-options` | **Date**: 2026-11-30 | **Spec**: [spec.md](spec.md)

## Summary

The install sheet changes the app as it is signed: name, identifier, version, any device (UISupportedDevices removed); kept for refreshes and updates (an update brings its own version).

## Constitution Check

| Principle | Result |
|-----------|--------|
| I No extension, one App ID | Pass |
| II Own code; AGPL projects read for behaviour only | Pass |
| III Account changes only on the user's tap | Pass |
| IV Tests; untested on device | Pass |
| V V Nothing extra: no dependency | Pass |

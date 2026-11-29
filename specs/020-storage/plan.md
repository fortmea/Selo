# Implementation Plan: Storage

**Branch**: `020-storage` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

## Summary

Settings shows the IPAs kept for installed apps, other downloads and the developer disk image, and clears the other downloads.

## Constitution Check

| Principle | Result |
|-----------|--------|
| I No extension, one App ID | Pass |
| II Own code; StikDebug (AGPL) read for behaviour only | Pass |
| III Account changes only on the user's tap | Pass |
| IV Tests; untested on device | Pass |
| V System frameworks, no dependency | Pass |

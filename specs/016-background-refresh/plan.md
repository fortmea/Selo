# Implementation Plan: Background Refresh

**Branch**: `016-background-refresh` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

## Summary

iOS wakes Selo every few hours (background app refresh); when an app ends within two days Selo refreshes, LocalDevVPN permitting; the reminder stays as the fallback.

## Constitution Check

| Principle | Result |
|-----------|--------|
| I No extension, one App ID | Pass |
| II Own code; StikDebug (AGPL) read for behaviour only | Pass |
| III Account changes only on the user's tap | Pass |
| IV Tests; untested on device | Pass |
| V System frameworks, no dependency | Pass |

# Implementation Plan: Refresh from Shortcuts

**Branch**: `015-refresh-shortcut` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

## Summary

A Shortcuts action "Refresh Apps" (App Intent, no extension, no App ID) refreshes the apps; usable in automations such as when charging.

## Constitution Check

| Principle | Result |
|-----------|--------|
| I No extension, one App ID | Pass |
| II Own code; StikDebug (AGPL) read for behaviour only | Pass |
| III Account changes only on the user's tap | Pass |
| IV Tests; untested on device | Pass |
| V System frameworks, no dependency | Pass |

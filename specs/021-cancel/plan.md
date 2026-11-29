# Implementation Plan: Cancel and Quiet Reads

**Branch**: `021-cancel` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

## Summary

A running task has Stop (`selo_cancel`: it ends with "Cancelled."); reads of Selo's own files (account, apps, peek, storage, pairing export) run beside a task instead of waiting.

## Constitution Check

| Principle | Result |
|-----------|--------|
| I No extension, one App ID | Pass |
| II Own code; StikDebug (AGPL) read for behaviour only | Pass |
| III Account changes only on the user's tap | Pass |
| IV Tests; untested on device | Pass |
| V System frameworks, no dependency | Pass |

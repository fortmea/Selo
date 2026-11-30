# Implementation Plan: App Data Backup

**Branch**: `030-data-backup` | **Date**: 2026-11-30 | **Spec**: [spec.md](spec.md)

## Summary

An app's container (Documents, Library; caches left out) backs up into a zip in Selo, shared or restored over the app's data (from Settings › Backups or a zip from Files). Only apps signed for development (get-task-allow) open through house_arrest.

## Constitution Check

| Principle | Result |
|-----------|--------|
| I No extension, one App ID | Pass |
| II Own code; AGPL projects read for behaviour only | Pass |
| III Account changes only on the user's tap | Pass |
| IV Tests; untested on device | Pass |
| V V Nothing extra | Pass |

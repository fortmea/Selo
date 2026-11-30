# Implementation Plan: Several Apple IDs

**Branch**: `033-several-apple-ids` | **Date**: 2026-11-30 | **Spec**: [spec.md](spec.md)

## Summary

Selo keeps more Apple IDs (session, team, signing key each in accounts/<email>/); Settings switches between them, adds and forgets one. Refreshing renews each app with the Apple ID that signed it, each in turn; the one in use comes back however that ends.

## Constitution Check

| Principle | Result |
|-----------|--------|
| I No extension, one App ID | Pass |
| II Own code; AGPL projects read for behaviour only | Pass |
| III Account changes only on the user's tap | Pass |
| IV Tests; untested on device | Pass |
| V III Never signs the user out on its own; forgetting asks first | Pass |

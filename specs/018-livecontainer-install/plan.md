# Implementation Plan: Install into LiveContainer

**Branch**: `018-livecontainer-install` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

## Summary

Catalog versions offer Install in LiveContainer (`livecontainer://install?url=`), and the install sheet offers Open in LiveContainer (share sheet) for a received IPA: no App ID used.

## Constitution Check

| Principle | Result |
|-----------|--------|
| I No extension, one App ID | Pass |
| II Own code; StikDebug (AGPL) read for behaviour only | Pass |
| III Account changes only on the user's tap | Pass |
| IV Tests; untested on device | Pass |
| V System frameworks, no dependency | Pass |

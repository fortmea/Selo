# Implementation Plan: Export the Pairing File

**Branch**: `022-export-pairing` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

## Summary

Settings shares the pairing file (RemotePairing keys only, as other tools import it).

## Constitution Check

| Principle | Result |
|-----------|--------|
| I No extension, one App ID | Pass |
| II Own code; StikDebug (AGPL) read for behaviour only | Pass |
| III Account changes only on the user's tap | Pass |
| IV Tests; untested on device | Pass |
| V System frameworks, no dependency | Pass |

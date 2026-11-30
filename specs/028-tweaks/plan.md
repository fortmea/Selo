# Implementation Plan: Tweak Injection

**Branch**: `028-tweaks` | **Date**: 2026-11-30 | **Spec**: [spec.md](spec.md)

## Summary

The install sheet adds dylibs and .deb packages (gzip, xz, lzma, zstd): libraries go into Frameworks/, tweaks get a load command in the app's executable, jailbreak paths (Substrate, the package's libraries) point into the app; a missing one is named. Kept in tweaks/ for full refreshes.

## Constitution Check

| Principle | Result |
|-----------|--------|
| I No extension, one App ID | Pass |
| II Own code; AGPL projects read for behaviour only | Pass |
| III Account changes only on the user's tap | Pass |
| IV Tests; untested on device | Pass |
| V V Two decoders added (lzma-rs, ruzstd; MIT) for .deb: justified, no system alternative | Pass |

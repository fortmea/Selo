# Implementation Plan: All Apps on the Device

**Branch**: `032-device-apps` | **Date**: 2026-11-30 | **Spec**: [spec.md](spec.md)

## Summary

Settings › All Apps lists every user app: version, size, who signed it (App Store, Selo, the user's team, another team). Delete, back up, and Keep It Refreshed for an app the user's team signed with another tool (its profiles renewed like Selo's; without an IPA a full refresh asks for one).

## Constitution Check

| Principle | Result |
|-----------|--------|
| I No extension, one App ID | Pass |
| II Own code; AGPL projects read for behaviour only | Pass |
| III Account changes only on the user's tap | Pass |
| IV Tests; untested on device | Pass |
| V III Nothing changes without the user's tap | Pass |

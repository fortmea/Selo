# Implementation Plan: Selo Updates Itself

**Branch**: `012-self-update` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

## Summary

A shared `core/src/release.rs` (versions, the installer's pick, `update_for`, `url_for`, download) used by the installer and the app; `engine/apps.rs` `check_selo`, `update_selo`, `selo_from_release` (sign and install like any app under Selo's own identifiers); Apps tab banner and Settings › Check for Updates.

## Constitution Check

| Principle | Check | Result |
|-----------|-------|--------|
| I | rootshell only for the first install and a rescue; no extension | Pass |
| II | Own code; nothing copied | Pass |
| III | Nothing on the account changes without the user's tap | Pass |
| IV | Host tests; untested on device | Pass |
| V | No dependency, one file or module each | Pass |

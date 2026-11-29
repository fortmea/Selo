# Implementation Plan: Project Website

**Branch**: `011-website` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

## Summary

One hand-written HTML page with inline CSS (light/dark, narrow screens), inline SVG icons and a ten-line copy script; GitHub Pages already serves `docs/` on `main`.

## Constitution Check

| Principle | Check | Result |
|-----------|-------|--------|
| I | rootshell only for the first install and a rescue; no extension | Pass |
| II | Own code; nothing copied | Pass |
| III | Nothing on the account changes without the user's tap | Pass |
| IV | Host tests; untested on device | Pass |
| V | No dependency, one file or module each | Pass |

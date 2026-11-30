# Implementation Plan: Entitlements

**Branch**: `029-entitlements` | **Date**: 2026-11-30 | **Spec**: [spec.md](spec.md)

## Summary

The install sheet lists what the app asks for (from its signature), marks what a free team's profile does not grant, and lets the user leave entitlements out of the signature (never application-identifier or the team's).

## Constitution Check

| Principle | Result |
|-----------|--------|
| I No extension, one App ID | Pass |
| II Own code; AGPL projects read for behaviour only | Pass |
| III Account changes only on the user's tap | Pass |
| IV Tests; untested on device | Pass |
| V V Nothing extra | Pass |

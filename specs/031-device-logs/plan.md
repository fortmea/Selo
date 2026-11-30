# Implementation Plan: Crash Logs and Device Log

**Branch**: `031-device-logs` | **Date**: 2026-11-30 | **Spec**: [spec.md](spec.md)

## Summary

Settings lists the device's crash reports (moved by crashreportmover, read through crashreportcopymobile): read, share, delete. Device Log records syslog_relay into a file, optionally filtered, until the user taps Stop.

## Constitution Check

| Principle | Result |
|-----------|--------|
| I No extension, one App ID | Pass |
| II Own code; AGPL projects read for behaviour only | Pass |
| III Account changes only on the user's tap | Pass |
| IV Tests; untested on device | Pass |
| V V Nothing extra | Pass |

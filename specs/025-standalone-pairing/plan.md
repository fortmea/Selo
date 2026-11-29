# Implementation Plan: Standalone Pairing

**Branch**: `025-standalone-pairing` | **Date**: 2026-11-29 | **Spec**: [spec.md](spec.md)

## Summary

`core/src/dnssd.rs` registers `_remotepairing-pairable-host._tcp` with `DNSServiceRegister`
(libSystem, no callback) for the port the pairing flow listens on; `pairing::flow::run` takes
`Announce::Raw` (installer) or `Announce::System` (app); the `pair` operation shows the code as a
step and a notification event and writes the record into Documents. Info.plist declares the service
type in `NSBonjourServices`.

## Constitution Check

| Principle | Result |
|-----------|--------|
| I No extension | Pass |
| II Own code over BariStore's pairing (MIT) | Pass |
| III No account change | Pass |
| IV Host tests (TXT, a registration on macOS); untested on device | Pass |
| V System Bonjour, no dependency | Pass |

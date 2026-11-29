# Feature Specification: JIT Scripts

**Feature Branch**: `026-jit-scripts`

**Created**: 2026-11-29

**Status**: Built (untested on device)

**Input**: Owner, 2026-11-29: do the review's suggestions (specs/roadmap.md, Proposed). Why: LiveContainer's apps on iOS 26+/27 send their own scripts (command 2); Selo ignored them.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - JIT Scripts (Priority: P1)

JIT on iOS 26+: Selo runs JIT scripts in JavaScriptCore with the functions they expect, its own universal driver (commands 0 detach, 1 prepare region, 2 run the app's script; 0x68/0x69), and answers LiveContainer's JIT enabler link (`stikdebug://enable-jit`, also `stikjit://` and `selo://jit`) with the named or given script, then opens LiveContainer again.

**Independent Test**: Follow device batch 2 (specs/004-apple-account/quickstart.md) for this feature.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: JIT on iOS 26+: Selo runs JIT scripts in JavaScriptCore with the functions they expect, its own universal driver (commands 0 detach, 1 prepare region, 2 run the app's script; 0x68/0x69), and answers LiveContainer's JIT enabler link (`stikdebug://enable-jit`, also `stikjit://` and `selo://jit`) with the named or given script, then opens LiveContainer again.
- **FR-002**: Nothing on the user's account changes without their tap; all text in English.

## Success Criteria *(mandatory)*

- **SC-001**: Host and simulator tests pass with zero warnings; confirmed on a device by the owner.

## Assumptions

- Untested on device until the owner confirms it.

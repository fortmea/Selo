# Selo

An app store for iPhone and iPad that is itself an app: install IPAs and
AltSource apps, keep them refreshed, and turn on JIT, all on the device,
with no computer.

Selo is installed once by its own installer, one line pasted into
rootshell (an App Store terminal); the same line reinstalls Selo if it
ever expires.

Status: early development. The app's first screen (what the installer
delivered) is built; the installer is next. Nothing is tested on a device
yet. See [AGENTS.md](AGENTS.md) for the plan and
[docs/sources.md](docs/sources.md) for the projects it builds on.

Build and test (Xcode 26.5+, `brew install xcodegen`):

```sh
cd app && xcodegen
xcodebuild test -project Selo.xcodeproj -scheme Selo \
  -destination 'platform=iOS Simulator,name=iPhone 17 Pro'
```

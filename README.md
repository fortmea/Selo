# Selo

An app store for iPhone and iPad that is itself an app: install IPAs and
AltSource apps, keep them refreshed, and turn on JIT, all on the device,
with no computer.

Selo is installed once by its own installer, one line pasted into
rootshell (an App Store terminal); the same line reinstalls Selo if it
ever expires.

Status: early development; nothing is tested on a device yet. Progress:
[specs/roadmap.md](specs/roadmap.md). See [AGENTS.md](AGENTS.md) for the plan
and [docs/sources.md](docs/sources.md) for the projects it builds on.

## Install

Once: iOS/iPadOS 27; [rootshell](https://apps.apple.com/app/id6755794662) and
[LocalDevVPN](https://apps.apple.com/app/id6755608044) from the App Store;
Settings › Privacy & Security › Developer Mode **on**; on Wi-Fi, LocalDevVPN
**Connect**; rootshell › Settings › General: Location Diary Mode and Terminal
Notifications **on**.

Paste this line into rootshell and follow it:

```sh
sh -c "$(curl -fsSL https://fortmea.github.io/Selo/install.sh)"
```

It pairs with your device, signs in with your Apple ID (your password goes
to Apple only and is never kept), signs Selo with your own certificate and
installs it. The same line reinstalls Selo if it ever expires.

## Develop

App (Xcode 26.5+, `brew install xcodegen`, the Rust targets `aarch64-apple-ios` and
`aarch64-apple-ios-sim`; the build compiles `core/` too):

```sh
cd app && xcodegen
xcodebuild test -project Selo.xcodeproj -scheme Selo \
  -destination 'platform=iOS Simulator,name=iPhone 17 Pro'
```

Installer (Rust 1.97+, `rustup target add wasm32-wasip1`):

```sh
cd core && cargo test && cargo build --release --target wasm32-wasip1
```

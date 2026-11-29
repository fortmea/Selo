# Selo

An app store for iPhone and iPad that is itself an app: install IPAs and
AltSource apps, keep them refreshed, and turn on JIT, all on the device,
with no computer.

Selo is installed once by its own installer, one line pasted into
rootshell (an App Store terminal); the same line reinstalls Selo if it
ever expires.

Site: https://fortmea.github.io/Selo/

Status: early development. The installer works on a device; the app's
features (Apple ID, installing IPAs and AltSource apps, refresh, App IDs and
certificates, JIT, companion apps) are built but untested on a device. Progress:
[specs/roadmap.md](specs/roadmap.md). See [AGENTS.md](AGENTS.md) for the plan
and [docs/sources.md](docs/sources.md) for the projects it builds on.

## Install

Once: iOS/iPadOS 27; [rootshell](https://apps.apple.com/app/id6755794662) and
[LocalDevVPN](https://apps.apple.com/app/id6755608044) from the App Store;
on Wi-Fi, LocalDevVPN
**Connect**; rootshell › Settings › General: Location Diary Mode and Terminal
Notifications **on**; Location Services › rootshell: **While Using the App**.

Paste this line into rootshell and follow it:

```sh
sh -c "$(curl -fsSL https://fortmea.github.io/Selo/install.sh)"
```

Developer Mode: if Settings › Privacy & Security does not list it yet (a
device that never had it), it appears once the line offers the pairing.
Turn it on there; the device restarts; confirm, and paste the line again.

It pairs with your device, signs in with your Apple ID (your password goes
to Apple only and is never kept), signs Selo with your own certificate and
installs it. The same line reinstalls Selo if it ever expires.

Then, in Selo: Settings › Sign In once; install apps from the Sources tab or
with + (Files, a link, or Share › Selo from another app); Refresh All before
the 7 days of a free Apple ID end (Selo reminds you two days before).
LocalDevVPN has to be connected whenever Selo installs or refreshes. New
versions of Selo install from inside Selo (Apps › Update Selo); rootshell
is only needed again to rescue a Selo that cannot open.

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

## Licence

MIT ([LICENSE](LICENSE)). Code derived from BariStore (MIT): see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

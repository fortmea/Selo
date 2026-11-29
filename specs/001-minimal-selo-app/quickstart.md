# Quickstart: Minimal Selo App

## Host (Mac)

Prerequisites: Xcode 26.5+, XcodeGen (`brew install xcodegen`).

```sh
cd app && xcodegen
xcodebuild test -project Selo.xcodeproj -scheme Selo \
  -destination 'platform=iOS Simulator,name=iPhone 17 Pro'
```
Expected: all tests pass, zero warnings.

Unsigned package, as CI makes it:
```sh
xcodebuild build -project Selo.xcodeproj -scheme Selo -sdk iphoneos -configuration Release \
  -derivedDataPath build CODE_SIGNING_ALLOWED=NO
mkdir -p Payload && cp -R build/Build/Products/Release-iphoneos/Selo.app Payload/
zip -qry Selo.ipa Payload
```
Expected: `Payload/Selo.app` with no `_CodeSignature`, `embedded.mobileprovision` or `PlugIns`.

Simulator check: run Selo; every item shows missing, identity shows team and expiry unknown.
Copy fixtures from `app/SeloTests/Fixtures/` into the simulator app's Documents
(`xcrun simctl get_app_container booted io.github.fortmea.Selo data`), return to Selo: items
turn valid.

## Device (owner's batch, needs the installer feature)

1. Paste the installer line into rootshell and finish it.
2. Open Selo.
3. Report: each item's verdict, the identifier's ending, the expiry date shown.

Expected: Pairing file valid, Signing certificate valid, identifier ends in your team, expiry
about 7 days ahead (free account). Untested on device.

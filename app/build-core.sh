#!/bin/sh
# Builds the core (../core) as a static library for the platform Xcode is
# building, into $DERIVED_FILE_DIR/core (Xcode's pre-build step).
set -e
case "$PLATFORM_NAME" in
  iphonesimulator) target=aarch64-apple-ios-sim ;;
  *) target=aarch64-apple-ios ;;
esac
export PATH="$HOME/.cargo/bin:$PATH"
cd "$SRCROOT/../core"
# Xcode's SDKROOT is the device's: the build scripts of the core's
# dependencies run on the Mac and must not link against it.
env -u SDKROOT cargo build --release --lib --target "$target"
mkdir -p "$DERIVED_FILE_DIR/core"
cp "target/$target/release/libselo_core.a" "$DERIVED_FILE_DIR/core/"

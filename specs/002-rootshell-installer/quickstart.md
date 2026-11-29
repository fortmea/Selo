# Quickstart: rootshell Installer

## Host (Mac)

```sh
cd core
cargo test                                         # 60 tests
cargo build --release --target wasm32-wasip1       # zero warnings
```

## Device batch 1 (owner) — confirms 001 and 002

Before (once): iOS/iPadOS 27; rootshell and LocalDevVPN from the App Store; on Wi-Fi, LocalDevVPN **Connect**; rootshell › Settings ›
General: Location Diary Mode **on**, Terminal Notifications **on**; allow Local Network when
rootshell asks.

1. In rootshell paste and press Return:
   `sh -c "$(curl -fsSL https://fortmea.github.io/Selo/install.sh)"`
2. Follow the lines: tap **Pair with Selo** at the bottom of Developer Mode, type the code (a
   device that never had Developer Mode lists it only now: turn it on, it restarts, paste the line
   again);
   back in rootshell type your Apple ID email, password, then the verification code.
3. When it says **Selo is installed**, trust your Apple ID in Settings › General › VPN & Device
   Management, then open Selo.
4. Paste the same line again (the rescue): it should ask for nothing and end the same way.

Report:

- How far step 2 got, and the last lines on screen if it stopped (a screenshot is enough).
- Whether the password stayed visible after you pressed Return.
- Selo's screen: Pairing file and Signing certificate (valid or not), the identifier's ending,
  the expiry date, and the Device section (Connected with your device's name and system, or
  the sentence it shows). If iOS asks about the local network, tap Allow. Then turn
  LocalDevVPN off, come back to Selo, tap Check again: which sentence it shows (feature 003).
- Step 4: whether anything was asked, and whether it ended with "Selo is installed".
- If anything failed: `cat ~/.selo/selo.log` in rootshell (it holds no password).

Untested on device.

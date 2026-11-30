# AGENTS.md: Selo

## Goal

An app store and sideloading tool for iPhone and iPad that is **itself a
normal app**, installed from an IPA, not a program running inside another
app. On the device, with no computer, it:

- installs apps from IPAs (Files, share sheet, a link) and from AltSources,
  signing them with the user's Apple ID (free or paid);
- refreshes them before the 7 days of a free account run out, and refreshes
  itself;
- turns on JIT for apps that need it (built in, no separate JIT app);
- installs apps into LiveContainer and gives LiveContainer, SideStore,
  AltStore and StikDebug their pairing file or certificate;
- manages App IDs, certificates and the free account's limits.

Selo is a separate project from **BariStore** (`~/dev/BariStore`,
barismd/BariStore, MIT), which does all of this as a WebAssembly program
inside rootshell (an App Store terminal). Selo exists because running there
proved painful: every socket and file call is a round trip through a web
view, 32 KB at a time, on one thread; the page lives in Safari; uploads, long
computations and installs held the page up ("BariStore is not running")
while the program still ran. A native app has threads, real sockets, the
CPU's AES/SHA instructions, direct file access and its own UI.

Status (2026-11-30): features tracked in specs/roadmap.md; 027–035 and a JIT fix built, untested on device (batch 3: specs/027-signing-options/quickstart.md). 002 (the
rootshell installer) is confirmed on a device (owner installed Selo with it,
alpha.5). 001, 003 and 004–010 (Apple ID in the app, installing IPAs,
refresh, AltSources, App IDs and certificates, JIT, companion apps) are built
with host and simulator tests passing; untested on device (device batch 2:
specs/004-apple-account/quickstart.md).
This file records the plan, what carries over from BariStore, and what must
be checked on a device first.

## What a native app loses, and how Selo keeps it

Measured against BariStore on rootshell:

1. **First install without a computer.** Something must install Selo
   itself. Decision (owner, 2026-11-29): BariStore is used for nothing;
   Selo has its **own installer**, `selo-install.wasm`, a terminal-only
   WebAssembly program for rootshell (App Store, never expires), started
   with one line, `sh -c "$(curl -fsSL https://fortmea.github.io/Selo/install.sh)"`, as BariStore's.
   It pairs (rootshell's multicast entitlement, raw mDNS as BariStore's
   `mdns.rs`), signs in with the user's Apple ID (asked in the terminal),
   gets the certificate, App ID and profile, downloads the unsigned
   Selo.ipa from Selo's releases, signs it with the user's certificate,
   installs it, and writes into Selo's Documents (house_arrest) the pairing
   file and the signing key and certificate (.p12), so Selo signs with the
   same certificate and never asks for a new one. Run again, the same line
   is the rescue tool. After that the user only uses Selo. No page, no
   Safari, no store: one run, one sequence of steps.
2. **Never expiring.** With a free account Selo expires after 7 days like
   any sideloaded app; a revoked certificate (e.g. another device asking for
   a new one) or a failed self-update leaves it unable to open. Selo
   refreshes itself ahead of time; the installer line reinstalls it when
   that failed.
3. **One of the 3 app slots.** Selo takes one of the free account's 3
   active apps and one of its 10 App IDs a week. Selo has **no app
   extensions** (each would take another App ID). Recommending LiveContainer
   for the user's other apps works around the limit.
4. **Pairing on the device.** Pairing works in rootshell because it has
   Apple's multicast entitlement and the program sends the pairable host's
   mDNS announcement itself. A free-signed app cannot get that entitlement.
   The installer pairs and hands Selo the pairing file, so Selo does not
   need to pair. Pairing inside Selo (to stand alone) would need the system's
   Bonjour (`NWListener` service, `NSBonjourServices`, no entitlement):
   **unverified**, see Unknowns.

What does not change: JIT (StikDebug does it as a sideloaded app over
LocalDevVPN), sources, updates, LiveContainer, certificates, App IDs.

## Proposed decisions (to confirm with the owner)

- **Core in Rust, reused from BariStore.** BariStore's protocol code is MIT
  and already builds natively (Open Minis 1.1.x was a native aarch64 build):
  `src/pairing` (pair-setup, SRP, TLV8, OPACK), `src/device` (RPPairing,
  TLS-PSK tunnel, userspace TCP, RemoteXPC, AFC, installation_proxy,
  misagent, house_arrest, JIT), `src/apple` (anisette, GrandSlam, developer
  services), `src/sign` (code signing, IPA, .p12), `src/srp.rs`, `der.rs`,
  `store.rs` (AltSources). Dropped: `src/rootshell`, `src/rt` (BariStore's
  one-thread runtime: use tokio with threads), `mdns.rs`, `web.rs`'s knocking,
  `install.rs`'s rootshell setup, `update.rs`. Built for
  `aarch64-apple-ios` as a static library, credited in
  THIRD_PARTY_NOTICES.md ("derived from BariStore, MIT"). The installer
  builds the same core for `wasm32-wasip1` and keeps what rootshell needs
  (`src/rootshell`, `src/rt`, `mdns.rs`) behind its own target only.
- **UI in SwiftUI**, the core called through a thin FFI (uniffi or a small
  C ABI; pick one when the prototype shows what is needed). The alternative,
  BariStore's page (`ui/index.html`) in a WKWebView over a local server, is
  less work but keeps the web page's limits; decide after the prototype.
- **TLS through the system** (Network.framework / URLSession) for Apple's
  servers, anisette servers and sources; the device tunnel's TLS-PSK stays
  the core's own (as in BariStore).
- **Minimum iOS/iPadOS**: 27, as BariStore, unless the owner wants older.
- **Licences**: our own code. MIT/BSD/Apache projects may be read as code
  (and BariStore's reused); AGPL/GPL/non-commercial projects only for
  behaviour and docs, never copied. Record every source in
  THIRD_PARTY_NOTICES.md. The list is in docs/sources.md.
- Everything in English (owner, 2026-11-29): code, comments, commits,
  docs, the app's UI and the installer's lines; the owner writes Portuguese.
  The app's screens also come in Brazilian Portuguese (035, owner 2026-11-30):
  `app/Selo/Localizable.xcstrings`; add every new UI string there. The core's
  steps and errors stay in English.
- Repository `fortmea/Selo` (public), the `fortmea` account in `gh` (not
  the active one: `GH_TOKEN=$(gh auth token --user fortmea)`); commits as
  `fortmea <33238565+fortmea@users.noreply.github.com>`. GitHub Pages
  serves `install.sh` at https://fortmea.github.io/Selo/; releases carry
  `selo-install.wasm` and the unsigned `Selo.ipa`.
- Device tests come in batches the owner runs; keep their effort low.
- Every install may take an App ID the team has instead of a new one, the
  user picking (owner, 2026-11-29): in the app any of them, an installed
  app's too (it is installed over, the same app keeping its data); in the
  installer those of apps not on the device.
- Spec Kit for every feature (owner, 2026-11-29): principles in
  `.specify/memory/constitution.md`, features under `specs/`.

## Unknowns to check on a device first (prototype)

1. **Bootstrap**: `selo-install.wasm` in rootshell pairs, signs in from
   the terminal (stdin read_line works there: BariStore's `main.rs`; the
   password's echo is to be checked), installs a Selo IPA and writes Selo's
   Documents (house_arrest needs the app's identifier as installed:
   identifier.TEAM).
2. **Background**: how long an install or refresh may run with Selo in the
   background under free signing, and which `UIBackgroundModes` work there.
   Until known, installs ask to stay in the foreground.
3. **Self-update and self-refresh** (built, 012): Selo signs its newer
   release and installs it over itself; installing over the running app
   ends it, so its record is saved first. To confirm: installd finishes
   the install after Selo is ended. Refreshing its own profile through
   misagent does not reinstall.
4. **Standalone pairing** (built as an experiment, 025): Settings › Device ›
   Pair Again registers the pairable host with `DNSServiceRegister`
   (`core/src/dnssd.rs`, `NSBonjourServices`); to confirm: whether Developer
   Mode lists "Pair with Selo" for it.
5. **LocalDevVPN + Selo**: the VPN check (a datagram to 10.7.0.1 at the
   socket's own port comes back) and the tunnel from a native app.

## Facts learnt on the device

- 2026-11-29: rootshell must have Location "While Using the App" with
  Location Diary Mode, or iOS suspends it while the user is in Settings
  typing the pairing code (BariStore 1.2.1–1.2.3 fixes ported, alpha.4).
- 2026-11-29: a free Apple ID used by other tools can have all 10 App IDs
  taken; the installer then offers one of an app not on the device (alpha.5).

- 2026-11-29: JIT with a developer disk image already mounted by another
  tool: cryptexd's install answers "mkdir custom mount path:
  /System/Developer [17: File exists]"; the image counts as installed when
  the debugger service (`com.apple.internal.dt.remote.debugproxy`) is
  listed (alpha.9).

- 2026-11-29: LiveContainer with JIT: attach and detach is not enough; its
  apps showed "use your favorite way to enable JIT for the current
  container". Selo now stays attached and serves until LiveContainer
  closes, kept running behind it by silent audio (alpha.11). Still the
  same message: LiveContainer restarts itself to run one of its apps, so a
  process launched by Selo is gone by then. Selo attaches to the running
  LiveContainer instead (alpha.12, to confirm): the user starts the app in
  LiveContainer, then taps Enable JIT in Selo while it waits.

- 2026-11-29 (read, not device-proven): JIT for LiveContainer on iOS 26+.
  LiveContainer's docs: only StikDebug (or StikDebug inside another
  LiveContainer) works on iOS 26+; SideStore's JIT URL scheme is not
  implemented (enable by hand) and built-in SideStore is not supported. On
  A15+/M2+ (TXM) each app needs a JIT script; LiveContainer opens
  `stikdebug://enable-jit?bundle-id=…&pid=…` plus `script-name=universal.js`
  /`legacy.js` or `script-data=<base64>` (StikJIT INTEGRATION.md); the app
  waits for CS_DEBUGGED, then asks for RX regions with `brk #0xf00d`
  (x16 = 1 prepare, 0 detach). "Use LiveContainer's Bundle ID" is
  recommended on iOS 26 (else a black screen). Nothing found confirmed for
  iOS 27. StikDebug's universal.js (read 2026-11-29, behaviour only) has a
  command 2 (x16 = 2): the app sends a JavaScript script (x0/x1) that the
  debugger evaluates in the same context; scripts call `send_command`,
  `get_pid`, `log`, `prepare_memory_region`, `hasTXM`, `resume_app`,
  `take_screenshot`. Selo runs scripts in JavaScriptCore with these
  (`device/script.rs`, its own driver `assets/jit/universal.js`) and answers
  `stikdebug://enable-jit` (026, alpha.14). On the device (alpha.14) Selo
  did nothing: LiveContainer (read 2026-11-29, behaviour only) opens
  `stikjit://enable-jit?bundle-id=<its own id>` with no pid when an app
  starts (the enabler finds the process), and later, from the app's
  process, `…&pid=<pid>&script-data=<script>`. Selo now takes both: no pid
  serves the bundle's running processes; a newer request replaces the
  running JIT session (alpha.15, to confirm). Sources: livecontainer.github.io/docs/guides/jit-support,
  github.com/StikDebug/StikJIT/blob/main/INTEGRATION.md.

- 2026-11-29: a new device (Developer Mode never on) does not list
  Developer Mode before something offers a pairing: the install line's
  announcement makes it appear (BariStore's fact); turning it on restarts
  the device, so the line runs twice. Docs and the installer's lines say so.

- 2026-11-29: GitHub's API rate-limited the owner's tests (60 requests an
  hour per address without a token). Releases now come from releases.json
  on the site, refreshed by the Pages workflow (every 6 hours and after
  each release); the API is only a fallback.

- 2026-11-30 (code review, not device-proven): JIT broke with alpha.15's
  "a newer request replaces the session": the old session was dropped with
  the debugger attached (debugserver may end the app when its connection
  goes). A cancelled JIT session (or log recording) now stops itself: the
  app is interrupted (0x03) and detached ("D") before the task ends.

## Facts carried over from BariStore (device-proven unless marked)

Read BariStore's AGENTS.md for the full record; these are the ones Selo
needs from day one.

- **Free accounts**: 10 App IDs at a time (each lasts 7 days after it was
  made), 3 active apps, one development certificate per team (error 7460
  when it exists). A paid team is told apart by listTeams' memberships and
  gets none of these limits.
- **App IDs** (as AltStore/SideStore): the app's own identifier + "." +
  team, extensions under it (iOS requires an extension's identifier to
  start with its app's); register one only when missing; refresh renews
  profiles, never App IDs; forget apps deleted on the device.
- **Refresh**: an app signed with the certificate still in use gets fresh
  profiles through misagent (`com.apple.misagent.shim.remote`) and is
  neither re-signed nor uploaded.
- **Certificates**: never revoke without asking; a certificate another
  device made cannot be shared (the key never leaves that device): import
  its .p12 instead.
- **Increased Memory Limit** comes from the app's code signature, never its
  profile: turning it on means signing again.
- **Apple sign-in (GrandSlam)**, checked live 2026-11-27: advertise a
  current Mac spelt `<MacBookPro18,3> <Mac OS X;26.6;25F84>` (spelt
  `<macOS;…>` Apple answers HTTP 503), the old
  `<MacBookPro13,3> <Mac OS X;10.12.6;16G29>` as fallback; a fresh HTTP/1.1
  connection per GSA request; one anisette identity per (server, client
  info); email lowercased; -20101/-20970/-22406 stop sign-in.
- **SRP**: M1 hashes H(N) xor H(PAD(g)); unpadded g gives -22406 for a right
  password. Pair-setup keeps unpadded g.
- **Second factor**: offer every way Apple offers (devices, each trusted
  number by text or call, again); a refused text message (403, -28248) means
  try the other client info; an account with nowhere to send a code is told
  to add a number at account.apple.com or sign in once on an Apple device.
- **Developer Mode must be on**; offering a pairing makes it appear in
  Settings when it is not listed.
- **iOS 27.2+**: every RemoteXPC handshake on a tunnel presents the same
  host UUID (keep one per install).
- **Pairing service port**: usually 49152, can be another dynamic port.
- **LocalDevVPN** swaps source and destination of every IPv4 packet for
  10.7.0.1, ports unchanged. On mobile data the device's services refuse
  it: Wi-Fi first.
- **Tunnel TCP**: MSS = min(MTU, 8192) - 60, window scale honoured, at most
  1 MiB in flight; AFC writes of 1 MiB, filled completely before each write.
- **Pairing files**: SideStore nightlies read
  `Documents/PairingFile_RemoteRP.plist` (prefs `isPairingReset=false`,
  `activePairingProtocol=rppairing`); LiveContainer+SideStore
  `SideStore/Documents/ALTPairingFile.mobiledevicepairing`; AltStore 2.3.1+
  `Documents/ALTPairingFile.plist`; StikDebug `Documents/pairingFile.plist`.
- **SideStore/AltStore** refresh with `ALTCertificate.p12` (password = the
  portal's machineId) and `ALTCertificateID` (serial) in their bundle.
- **LiveContainer**: `livecontainer://install?url=`,
  `livecontainer://source?url=`,
  `livecontainer://certificate?cert=<base64 p12>&password=`; plain
  LiveContainer reads no pairing file. What an app is (SideStore,
  LiveContainer, …) comes from its IPA, never the identifier it was
  installed under.
- **JIT** (as StikDebug): iOS 26.4+ installs the DDI as a cryptex through
  cryptexd with a TSS ticket (files from doronz88/DeveloperDiskImage); then
  CoreDevice appservice launches the app, debugserver attaches; apps listed
  for universal.js / legacy.js get their breakpoint requests served. On TXM
  devices attach/detach alone only marks the app debugged. Apps only
  attached and detached are launched running (stopped ones froze).
- **IPA extensions** can be counted before download from the zip directory
  with range requests (`bytes=0-0` first: GitHub's storage answers suffix
  ranges with 501).

## Rules

- No dead code, no unused options, no extra files; zero warnings.
- Never commit secrets, pairing records, keys, profiles or IPAs.
- `docs/install.sh` runs in rootshell's sh: no pipelines of external
  commands (owner, 2026-11-29: "not supported: pipelines with external
  commands"); write to a file, then grep the file.
- Selo answers `stikdebug://` and `stikjit://` (LiveContainer's JIT enabler
  link): with StikDebug installed too, iOS gives the link to one of them.
- Never store the Apple ID password; never sign the user out on our own.
- The UI says "device", never "iPhone".
- Mark everything "untested on device" until the owner confirms it.

## Layout

`core/` the Rust crate: library `selo_core` (modules derived from
BariStore, each file says so; `ffi.rs` the C functions the app calls and
`engine/` the operations behind them (account, `apps.rs` install/refresh/
JIT/companions, `store.rs` catalog), see specs/004-apple-account/contracts/
ffi.md; on iOS it runs on the native socket layer `rootshell/native.rs`, whose
TLS sockets are the app's Network.framework connections (`app/Selo/TLS.swift`),
and the one-thread `rt`, tokio not used)
`release.rs` Selo's own releases (installer and self-update)
and the installer binary `selo-install.wasm` (wasm32-wasip1; `main.rs` the terminal run,
`install.rs` Selo's sign/install/delivery, `ui.rs` 34-column lines) ·
`docs/install.sh` the install line's script and `docs/index.html` the site, published by
`.github/workflows/pages.yml` with `releases.json` (Selo's and the picks' releases: devices never
call GitHub's API, 60 requests an hour per address) ·
`app/` the SwiftUI app: `project.yml` (XcodeGen; run `xcodegen` in `app/`,
the generated `Selo.xcodeproj` is not committed), `Selo/`, `SeloTests/`
(Swift Testing, self-signed `test-*` fixtures) · `.github/workflows/
release.yml` (tag `v*` → tests, unsigned `Selo.ipa` on the release; tags
with `-` are prereleases) · `specs/` Spec Kit features · `docs/` sources
and design notes. `THIRD_PARTY_NOTICES.md` BariStore's licence and the crates. The app's
pre-build step `app/build-core.sh` builds the core for the platform
(rustup targets aarch64-apple-ios, aarch64-apple-ios-sim).

- App identifier `io.github.fortmea.Selo`, installed as
  `io.github.fortmea.Selo.<TEAM>` (or, for a free team out of App IDs, a
  spare App ID the user picks, saved in `~/.selo/selo-id`). Deployment target 26.0 because the
  installed Xcode is 26.5 (iOS 26.5 SDK); 27 stays the supported minimum;
  raise the target with Xcode 27. Icon: `app/Selo/Assets.xcassets` (one 1024 px image).

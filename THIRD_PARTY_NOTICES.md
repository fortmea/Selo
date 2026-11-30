# Third-party notices

## BariStore (code in `core/src/`)

The core's modules in `core/src/` (`apple/`, `device/` with `jit.rs`, `pairing/`, `rootshell/`,
`rt/`, `sign/`, `engine/apps.rs`, `engine/store.rs`, `der.rs`, `http.rs`, `log.rs`, `mdns.rs`,
`net.rs`, `siphash.rs`, `srp.rs`, `state.rs`) and the Apple certificates in `core/assets/certs/` are derived from
[BariStore](https://github.com/barismd/BariStore) (copied 2026-11-29, then trimmed and
renamed; `engine/`, `jit.rs` and the rest of BariStore 1.2.3's install, store and JIT code ported
on 2026-11-29); `core/src/install.rs` and `core/src/engine/mod.rs` follow its install steps and
app.rs. Each such file says so in its first
line. BariStore's licence:

```text
MIT License

Copyright (c) 2026 BariStore contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

BariStore's own notices (the protocol references it read, and which were read for behaviour
only) apply to the derived code: see its
[THIRD_PARTY_NOTICES.md](https://github.com/barismd/BariStore/blob/main/THIRD_PARTY_NOTICES.md).
Selo's list of sources is [docs/sources.md](docs/sources.md).

## Libraries in the installer

All permissive. `cargo tree -e normal --target wasm32-wasip1` in `core/` lists 102 crates
(2026-11-29): MIT and/or Apache-2.0 (with 0BSD, BSD-2-Clause, Unlicense or Zlib alternatives
for some), BSD-3-Clause (`curve25519-dalek`, `ed25519-dalek`, `x25519-dalek`, `subtle`), Zlib
(`zlib-rs`), Unicode-3.0 with MIT OR Apache-2.0 (`unicode-ident`, build time), Apache-2.0 WITH
LLVM-exception alternatives (`wasi`). Each crate's licence text is in its source package on
crates.io. TLS is rootshell's; the program carries none.

For tweak packages (028): `lzma-rs` (MIT) and `ruzstd` (MIT) unpack .deb files.

Test-only: `idevice-srp` (MIT OR Apache-2.0) and `smoltcp` (0BSD).

## Apple certificates (`core/assets/certs/`)

Apple Root CA, Apple Root CA - G3 and the Apple Worldwide Developer Relations intermediates
G2–G6: Apple's public CA certificates, to complete code-signing chains.

## The app (`app/`)

System frameworks (SwiftUI, Network for the core's TLS, UserNotifications, AVFoundation,
BackgroundTasks, AppIntents; JavaScriptCore runs JIT scripts in the core) and the core above
(linked as a static library); no other third-party code.

## Behaviour read, nothing copied

StikDebug (AGPL-3.0): the JIT script functions and the universal.js protocol, read for behaviour
only; Selo's driver `core/assets/jit/universal.js` is its own (MIT).

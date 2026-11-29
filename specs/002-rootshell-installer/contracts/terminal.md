# Contract: the install line and the terminal run

Line: `sh -c "$(curl -fsSL https://fortmea.github.io/Selo/install.sh)"`

`install.sh`: `cd ~`; `mkdir` `bin` and `.selo` when missing; download
`https://github.com/fortmea/Selo/releases/latest/download/selo-install.wasm` to
`bin/selo-install.wasm` (else the newest prerelease's, from the GitHub releases API);
`ifconfig > .selo/ifconfig.txt`; run `bin/selo-install.wasm`.

Run (each step prints one short line; every line ≤ 34 columns):

1. Checking Wi-Fi and LocalDevVPN — stop with the fix when either is missing.
2. Pairing — skipped while the saved pairing opens a tunnel; else the code in large digits and a
   notification; wrong codes get a new code with tries left.
3. Apple ID — skipped while the saved session works; else `Email:`, `Password:` (line erased
   after), code prompt listing every way (numbers), `Team:` choice when several.
4. Certificate, App ID, profile — revocation only on a numbered pick; Cancel stops.
5. Downloading Selo — progress in percent.
6. Signing, Installing — progress in percent.
7. Delivering files — `Pairing.plist`, `Certificate.p12`, `Certificate.password` into Selo's
   Documents (contract: specs/001-minimal-selo-app/contracts/documents-folder.md).
8. Done — on a first install, the trust reminder (Settings › General › VPN & Device Management).

Exit 0 on success, 1 with one plain sentence on failure.

Files in `~/.selo/` (rootshell's Documents, hidden from Files): `host.plist` (host identity),
`pairing.plist` (pairing record), `account.plist` (Apple session tokens, no password), the
anisette identity, `team`, `signing-key.der` (the certificate's private key), `ifconfig.txt`,
`selo.log`; `selo.ipa` and `signed.ipa` only while a run installs (removed after).

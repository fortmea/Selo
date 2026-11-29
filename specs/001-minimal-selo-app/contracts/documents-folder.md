# Contract: Selo's Documents folder (installer → Selo)

The installer writes these files through house_arrest (`VendDocuments`) into the app installed as
`<base identifier>.<TEAM>`, at the top of `Documents/`. Selo only reads them.

| File | Content | Written by |
|------|---------|------------|
| `Pairing.plist` | XML property list, RemotePairing record: `identifier` (string, host UUID), `public_key` (data, 32-byte Ed25519), `private_key` (data, 32-byte Ed25519 seed), `alt_irk` (data, 16 bytes); optional `peer_udid`, `peer_identifier`, `peer_name`, `peer_model`, `peer_alt_irk`, `peer_public_key` | installer, after pairing |
| `Certificate.p12` | PKCS#12: the development certificate and its private key, PBES2 (PBKDF2-HMAC-SHA256, AES-256-CBC), MAC HMAC-SHA256 | installer, after getting the certificate |
| `Certificate.password` | UTF-8 text, the .p12 password; surrounding whitespace ignored | installer, with the .p12 |

Rules:
- The installer replaces all three on every run; Selo never writes or deletes them.
- Base identifier: `io.github.fortmea.Selo`; installed as `io.github.fortmea.Selo.<TEAM>`, or under another App ID of the team when a free team had none left (feature 002, FR-005).
- The folder is not shown in the Files app.

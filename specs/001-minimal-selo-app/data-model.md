# Data Model: Minimal Selo App

All values are computed on each check; nothing is stored.

## Verdict

One of:
- `valid(details)`: the item is present and usable; `details` are safe label/value pairs.
- `invalid(reason)`: present but unusable; `reason` is one English sentence.
- `missing`: not in the folder.

## DeliveredItem

| Field | Type | Notes |
|-------|------|-------|
| title | String | "Pairing file", "Signing certificate" |
| fileNames | [String] | expected names (see contracts/documents-folder.md) |
| verdict | Verdict | |

### Pairing file rules (FR-004, FR-005)

1. Missing → `missing`.
2. Size 0 → invalid "The file is empty."
3. Size > 1 MB → invalid "The file is too large to be a pairing file."
4. Not a dictionary property list → invalid "The file is not a property list."
5. Any required key absent or wrong type/length → invalid "Missing or malformed: <keys>."
6. Else valid: File, Size, Host identifier, Device (peer_name, when present).

### Signing certificate rules (FR-006)

1. `Certificate.p12` missing → `missing`; `Certificate.password` missing → invalid
   "The password file is missing."
2. Either empty → invalid.
3. Password does not open it → invalid "The password does not open the certificate."
4. No identity (certificate + private key) → invalid "No certificate with its private key."
5. Else valid: Name, Serial (hex, uppercase), Expires (local date), and "Expired" when past.
   Expiry unreadable → Expires "unknown".

## InstalledIdentity (FR-007)

| Field | Source | Unknown when |
|-------|--------|--------------|
| identifier | bundle identifier | never |
| team | profile `TeamIdentifier[0]` | no profile |
| version | `CFBundleShortVersionString` (`CFBundleVersion`) | never |
| expires | profile `ExpirationDate`, days left (floor, ≥ 0) | no profile |

The profile is absent on the simulator and in the unsigned package: shown as unknown.

# Contract: Selo.ipa (releases → installer)

- Address: `https://github.com/fortmea/Selo/releases/latest/download/Selo.ipa` (latest stable
  release); a specific one at `…/releases/download/v<version>/Selo.ipa`.
- Built by `.github/workflows/release.yml` from the tag `v<version>`; tags containing `-` are
  prereleases (not "latest").
- Layout: a zip with `Payload/Selo.app/`; `CFBundleIdentifier` `io.github.fortmea.Selo`,
  `CFBundleShortVersionString` = `<version>`, `CFBundleExecutable` `Selo`, arm64.
- Holds no `_CodeSignature/`, no `embedded.mobileprovision`, no `PlugIns/` or `Extensions/`,
  no secrets, no pairing file.
- The installer sets the identifier to `<base>.<TEAM>`, adds the profile, entitlements
  (`application-identifier`, `com.apple.developer.team-identifier`, `get-task-allow`) and signs.

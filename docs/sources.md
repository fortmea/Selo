# Sources

What Selo is built from and checked against. Licences as BariStore recorded
them (THIRD_PARTY_NOTICES.md, 2026-11-28); check again before reading code.

**Rule**: MIT/BSD/Apache sources may be read as code (BariStore's may be
reused, with credit). AGPL, GPL and non-commercial projects are read for
behaviour and documentation only: nothing is copied or translated from them.

## Code Selo starts from

| Project | Licence | Use |
|---|---|---|
| BariStore (`~/dev/BariStore`, [barismd/BariStore](https://github.com/barismd/BariStore)) | MIT | the Rust core: pairing, tunnel, RemoteXPC, services, JIT, Apple sign-in and developer services, code signing, AltSources. Its AGENTS.md holds the device-proven facts and their sources; its THIRD_PARTY_NOTICES.md the crates and their licences |

## Protocol references (may be read as code)

| Project | Licence | For |
|---|---|---|
| [jkcoxson/idevice](https://github.com/jkcoxson/idevice) | MIT | RemotePairing, TLS-PSK tunnel, RemoteXPC, AFC, installation_proxy, misagent, house_arrest, cryptexd, TSS, CoreDevice app service, debugserver; `jktcp` (userspace TCP) |
| [nab138/isideload](https://github.com/nab138/isideload) | MIT | anisette v3, GrandSlam, second factor, developer services, app groups, Increased Memory Limit, ALTCertificate.p12 |
| [nab138/iloader](https://github.com/nab138/iloader) | MIT | client info Apple accepts; its issues (#1203, #1205, #1304) on Apple's refusals |
| [xtool-org/xtool](https://github.com/xtool-org/xtool) | MIT | its issues: text-message codes refused (#345), phone number ids (#424) |
| [FrizzleM/siboot](https://github.com/FrizzleM/siboot) | MIT | the pairable host's announcement (only if Selo pairs by itself) |
| [kitknox/rootshell](https://github.com/kitknox/rootshell) | MIT | only for the bootstrap: how BariStore runs there |
| [nanofuxion/Whetstone](https://github.com/nanofuxion/Whetstone) | MIT | JITProbe, to test JIT results |

## Behaviour only (copyleft or restricted: never copy)

| Project | Licence | For |
|---|---|---|
| [SideStore/SideStore](https://github.com/SideStore/SideStore) | AGPL-3.0 | the closest model of Selo: a sideloaded app that refreshes apps and itself over LocalDevVPN; certificate handling, refresh through misagent, App IDs, source format (`releaseChannels`) |
| [altstoreio/AltStore](https://github.com/altstoreio/AltStore) | AGPL-3.0 | App IDs, free-team limits, certificate choice, forgetting deleted apps, AltSource format |
| [LiveContainer/LiveContainer](https://github.com/LiveContainer/LiveContainer) | AGPL-3.0 | its URL scheme (install, source, certificate), where it keeps sources |
| StikDebug/StikDebug | AGPL-3.0 | JIT flow, DDI, universal.js / legacy.js, pairing file place |
| [seomin0610/LocalDevVPN](https://github.com/seomin0610/LocalDevVPN) | StosVPN License | how the VPN loops packets back (the VPN check) |
| FrizzleM/SideInstaller | non-commercial | documented pairing-file places and client info |
| [atelierstore/atelier-install](https://github.com/atelierstore/atelier-install) | GPL-3.0 | only for the bootstrap on rootshell |

## Downloaded at use time (never redistributed)

| What | From |
|---|---|
| Developer disk images (cryptex) | [doronz88/DeveloperDiskImage](https://github.com/doronz88/DeveloperDiskImage) |
| Apple's CA certificates | Apple (BariStore keeps them in `assets/certs/`) |
| Apps the user installs | their publishers' sources |

## Apple documentation

- [NWListener](https://developer.apple.com/documentation/network/nwlistener):
  Bonjour advertising from an app (standalone pairing, unverified).
- [TN3179: Understanding local network privacy](https://developer.apple.com/documentation/technotes/tn3179-understanding-local-network-privacy):
  `NSLocalNetworkUsageDescription`, `NSBonjourServices`.
- [Multicast networking entitlement](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.developer.networking.multicast):
  what rootshell has and a free-signed app cannot get.
- [Background execution](https://developer.apple.com/documentation/backgroundtasks):
  limits for long installs and refreshes.

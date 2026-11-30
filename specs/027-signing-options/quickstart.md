# Quickstart: Device batch 3 (owner) — JIT fix and features 027–035

Needs batch 2's setup (paired, signed in, LocalDevVPN on Wi-Fi).

1. JIT (fix): in LiveContainer, launch an app with JIT (batch 2 step 8). LiveContainer asks
   twice (first without, then with the app's process); the second request now detaches the
   first cleanly instead of dropping the debugger. Expect the app to open with JIT, not close.
   Also: Selo › Apps › an emulator › Enable JIT, then Stop in the sheet: the app keeps running.
2. 027: Apps › + › an IPA. Set Name "Test", Version "9.9", Allow any device on; Install. The
   home screen shows "Test"; Apps shows 9.9.
3. 028: install an app with a tweak (.dylib, or a .deb with ElleKit's .deb added for Substrate
   tweaks). The tweak's effect shows in the app. A Substrate tweak alone is refused, naming
   CydiaSubstrate.
4. 029: the install sheet lists the app's entitlements; turn off keychain-access-groups,
   install: the app opens.
5. 030: Apps › an app (long-press) › Back Up Data; Settings › Backups lists it; delete
   something in the app, then Restore into it: the data is back.
6. 031: Settings › Crash Logs lists reports (open one). Device Log › Record, open an app,
   Stop: the recorded file shares.
7. 032: Settings › All Apps lists App Store apps too. An app SideStore installed with your Apple
   ID: Keep It Refreshed, then refresh it in Apps.
8. 033: Settings › Add Another Apple ID; sign in with a second one; install an app; switch back
   to the first one (tap it under Other Apple IDs); Refresh All renews both Apple IDs' apps.
9. 034: Settings › Make a Source: name, a link, two apps; Save the Folder… to Files: apps.json
   and the IPAs are there.
10. 035: device language Portuguese: Selo's screens are in Portuguese.

Report how far each step got and the sentence shown when something failed, and Settings ›
Share the Log.

Untested on device.

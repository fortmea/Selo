# Quickstart: Device batch 2 (owner) — features 003–010

Before: Selo installed by the installer line (batch 1), LocalDevVPN connected on Wi-Fi, Developer
Mode on. Update Selo first: paste the installer line in rootshell again (it installs the newest
release over the old one).

1. Settings › Sign In: your Apple ID, then the code. Expect the Apple ID and team shown.
   Settings › Certificates: one marked "Selo signs with it".
2. Settings › Device: Connected with the device's name.
3. Sources: the list loads. Open LiveContainer › Install (stable). When asked for an App ID,
   try "A new App ID" or one of an app not on this device. At the end LiveContainer opens to
   store the certificate (tap Open LiveContainer).
4. Apps: LiveContainer listed with 7 days. Tap Refresh All: it ends with "refreshed" and no
   reinstall. Selo itself shows its days left.
5. Apps › + › From Files: an IPA of an app already on the device (your modified YouTube);
   Install; pick "Replace … keeping its data". No new App ID is made.
6. Settings › App IDs: count left and which are on this device.
7. Self-update (012): when a newer release is out, Apps shows "Update Selo to …": tap it; Selo
   closes; open it again and check Settings › This app › Version. Nothing asked in rootshell.
8. JIT with LiveContainer (installed through Selo): in LiveContainer › Settings set JIT Enabler
   to StikDebug and turn on Use LiveContainer's Bundle ID (Selo answers StikDebug's link; with
   StikDebug installed too, iOS picks one of them); long-press the app that needs JIT › Settings › Launch with JIT on
   (JIT launch script: universal.js when it asks); tap the app: LiveContainer opens Selo, Selo
   serves JIT and opens LiveContainer again (do not close Selo). If Selo does not open: switch to
   Selo › Apps › LiveContainer (long-press) › Enable JIT while LiveContainer waits. Check: an
   emulator runs at full speed, or JITProbe (Whetstone) reports JIT available.
9. Experiment (025): Settings › Device › Pair Again (Experimental). Does Settings › Privacy &
   Security › Developer Mode list Pair with Selo? If so, type the code from the notification;
   Device should then show Connected. Report what you saw either way.
10. Optional: an emulator from Sources, then its menu › Enable JIT (asks before downloading
   the disk image).

Report: how far each step got and the sentence shown when something failed (a screenshot of
the task sheet), and Settings › Share the Log (it holds no password).

Untested on device.

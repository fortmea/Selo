# Contract: core ↔ app (C ABI)

```c
// Returns a NUL-terminated UTF-8 JSON object; free it with selo_free.
// documents: Selo's Documents folder (holds Pairing.plist).
// support: a private folder for the host identity (Application Support/Selo).
char *selo_device_status(const char *documents, const char *support);
void selo_free(char *text);
```

Answer:

- Connected: `{"connected": true, "name": "…", "model": "iPhone17,1", "version": "27.1",
  "developerMode": true}` (`developerMode` is `null` when the device does not say).
- Not connected: `{"connected": false, "error": "…one sentence…"}`.

Blocking: the call runs to completion on the calling thread (at most 60 s); the app calls it
off the main thread, one at a time.

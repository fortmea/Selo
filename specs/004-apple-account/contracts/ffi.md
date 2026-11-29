# Contract: core ↔ app (C ABI)

Replaces feature 003's `selo_device_status` (now the `device` operation). Header:
`app/Selo/SeloCore.h`; implementation: `core/src/ffi.rs`, `core/src/engine/`.

```c
typedef struct {            // the app's TLS (TLS.swift), called on the core's thread
    int64_t (*open)(const char *host, uint16_t port);          // handle > 0, or 0
    int32_t (*send)(int64_t h, const uint8_t *data, size_t len);  // 0 done, -1 failed
    int32_t (*recv)(int64_t h, uint8_t *buf, size_t len, uint32_t timeout_ms, size_t *got);
                                                                  // 0 (got 0 = end), 1 timeout, -1
    void (*close)(int64_t h);
} SeloTls;
void selo_start(const char *setup, SeloTls tls, void (*event)(const char *json));
char *selo_call(const char *request);            // blocks; one at a time
void selo_answer(uint64_t id, const char *answer); // NULL cancels
void selo_free(char *text);
```

`setup`: `{"documents", "support", "selfId", "selfVersion", "selfExpires"}`.

Answer: `{"ok": true, "value": …}` or `{"ok": false, "error": "one sentence"}`.

Events: `{"kind": "step", "text"}`, `{"kind": "progress", "text", "percent"}`,
`{"kind": "ask", "id", "title", "message", "options": [...]}` (answer: an option),
`{"kind": "code", "id", "message", "ways": [{"value", "label"}]}` (answer: the code or a way's value),
`{"kind": "open", "id", "message", "label", "url"}` (answer: `"opened"` once iOS opened it).

| op | request | value |
|----|---------|-------|
| device | — | `{name, model, version, developerMode}` |
| account | — | `{signedIn, email, team: {id, name, free}}` |
| signIn | email, password | as account |
| signOut / chooseTeam | — | as account |
| certificates | — | `[{serial, name, expires, current}]` |
| revokeCertificate | serial | sentence |
| exportCertificate | folder | `{path, password}` |
| importCertificate | path, password | sentence |
| appIds | — | `{list: [{identifier, name, expires, onDevice}], free, max, left}` |
| apps | — | `[{bundleId, name, version, expires, kind, iconURL, update, readsPairing, takesCertificate}]` |
| peek | path | `{name, bundleId, version, extensions, removable}` |
| install | path, removeExtensions | sentence |
| installVersion | key, source, channel | sentence |
| refresh | bundleId (optional) | sentence |
| update / delete / jit / givePairing | bundleId | sentence |
| giveCertificate | — | sentence |
| catalog | reload | `{apps, sources, suggested}` |
| addSource / removeSource | url | as catalog |

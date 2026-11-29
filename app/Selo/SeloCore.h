// The core's C functions (core/src/ffi.rs,
// specs/004-apple-account/contracts/ffi.md).

#include <stddef.h>
#include <stdint.h>

// The app's TLS connections (TLS.swift), called from the core's thread:
// open answers a handle above 0, or 0; send and recv answer 0 when done
// (recv with *got = 0 at the end of the stream), 1 when timeout_ms (0: none)
// passed, -1 when the connection failed.
typedef struct {
    int64_t (*open)(const char *host, uint16_t port);
    int32_t (*send)(int64_t handle, const uint8_t *data, size_t len);
    int32_t (*recv)(int64_t handle, uint8_t *buf, size_t len, uint32_t timeout_ms, size_t *got);
    void (*close)(int64_t handle);
} SeloTls;

// Once, at launch. setup: {"documents", "support", "selfId", "selfVersion"}.
// event gets JSON events while an operation runs, on the core's thread.
void selo_start(const char *setup, SeloTls tls, void (*event)(const char *json));

// Runs one operation ({"op": ...}) to completion on the calling thread, one
// at a time: {"ok": true, "value": ...} or {"ok": false, "error": "..."}.
// Free it with selo_free.
char *selo_call(const char *request);

// Stops the running operation: it answers "Cancelled.".
void selo_cancel(void);

// The answer to the question with this id; NULL cancels.
void selo_answer(uint64_t id, const char *answer);

void selo_free(char *text);

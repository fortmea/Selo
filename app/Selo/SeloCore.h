// The core's C functions (core/src/ffi.rs,
// specs/003-device-connection/contracts/ffi.md).

// Whether Selo reaches the device with the pairing file in `documents`;
// `support` keeps the host's files. Blocks up to 60 s. JSON; free it with
// selo_free.
char *selo_device_status(const char *documents, const char *support);

void selo_free(char *text);

// What the Contact Provider extension calls in the Rust library
// (src/ios/push.rs, src/ios/bridge.rs). Strings go as UTF-8 bytes and a
// length, copied before the call returns.
#pragma once

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

// The App Group container's path, the keychain access group shared with
// the app, and the app's bundle ID; before anything else.
void picacho_ios_set_shared(const uint8_t *container, size_t container_len,
                            const uint8_t *keychain_group, size_t keychain_group_len,
                            const uint8_t *bundle, size_t bundle_len);

// A request (JSON: provider_page, provider_done, provider_changes); `answer`
// is called with the reply (JSON) before this returns.
typedef void (*PicachoAnswer)(void *context, const uint8_t *json, size_t len);
void picacho_ios_contacts_call(const uint8_t *request, size_t len, PicachoAnswer answer,
                               void *context);

// The extension is ending: the library lets the store go.
void picacho_ios_contacts_release(void);

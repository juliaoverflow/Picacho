// What the Notification Service Extension calls in the Rust library
// (src/ios/push.rs). Strings go as UTF-8 bytes and a length, copied before
// the call returns.
#pragma once

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

// The App Group container's path, the keychain access group shared with
// the app, and the app's bundle ID; before anything else.
void picacho_ios_set_shared(const uint8_t *container, size_t container_len,
                            const uint8_t *keychain_group, size_t keychain_group_len,
                            const uint8_t *bundle, size_t bundle_len);

// A push (the notification's userInfo as JSON). `done` is called once,
// from any thread, with what to show (JSON), or with null.
typedef void (*PicachoNSEDone)(void *context, const uint8_t *json, size_t len);
void picacho_nse_receive(const uint8_t *payload, size_t len, PicachoNSEDone done, void *context);

// iOS's time for the push is up.
void picacho_nse_expire(void);

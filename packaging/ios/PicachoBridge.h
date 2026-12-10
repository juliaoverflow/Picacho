// What the Swift side calls in the Rust library (src/ios.rs, src/ios/*.rs).
// Strings go as UTF-8 bytes and a length, and are copied before the call
// returns. Completions (`PicachoDone`) are called once, from any thread.
#pragma once

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

typedef void (*PicachoDone)(void *context, bool ok);

// A notification was tapped (src/ios.rs).
void picacho_ios_notification_tapped(const uint8_t *target, size_t len);
// A notification's button was pressed (src/ios.rs).
void picacho_ios_notification_action(const uint8_t *target, size_t target_len,
                                     const uint8_t *action, size_t action_len,
                                     PicachoDone done, void *context);

// Instant notifications (src/ios/push.rs): the App Group container, the
// keychain access group shared with the Notification Service Extension and
// the bundle ID, before anything else; the data directory (written to
// `out`, its length returned); the device's APNs token; the app coming to
// the front (what the extension wrote is read again).
void picacho_ios_set_shared(const uint8_t *container, size_t container_len,
                            const uint8_t *keychain_group, size_t keychain_group_len,
                            const uint8_t *bundle, size_t bundle_len);
size_t picacho_ios_data_dir(uint8_t *out, size_t cap);
void picacho_ios_push_token(const uint8_t *token, size_t len, bool sandbox);
void picacho_ios_became_active(void);

// Background app refresh (src/ios.rs).
bool picacho_ios_background_enabled(void);
void picacho_ios_background_refresh(PicachoDone done, void *context);
void picacho_ios_background_expire(void);
// Picacho is leaving the screen: the next delivery of held mail's
// announcement is scheduled as things are now (src/ios.rs). Off the main
// thread: it reads the store.
void picacho_ios_left_screen(void);

// An answer to a request Rust is waiting on (src/ios/requests.rs); a null
// `value` says there is nothing more.
void picacho_ios_answer(int32_t id, const uint8_t *value, size_t len);

// The view controller to show a sheet over (main.m): the mail window's, if
// its scene is on screen (an iPad shows several of Picacho's windows), else
// null.
void *picacho_ios_presenting_controller(void);

// Something for the window to open: `mailto:…`, `attach:<path>`,
// `file:<path>` (an email file Documents.swift copied), or a message's
// `picacho://widget/message` link (a Spotlight result, main.m).
void picacho_ios_launch(const uint8_t *request, size_t len);

// Whether a hardware keyboard is connected (Keyboards.swift; src/ios.rs).
void picacho_ios_hardware_keyboard(bool connected);

// The app's managed configuration (an organization's device management),
// as JSON, read as policy (src/ios.rs); before anything else.
void picacho_ios_set_managed(const uint8_t *json, size_t len);

// The iPhone's own apps (src/ios/bridge.rs): a request of a pass (JSON);
// `answer` is called with the reply (JSON) before this returns. Off the
// main thread: it reads and writes the store.
void picacho_ios_bridge_call(const uint8_t *request, size_t len,
                             void (*answer)(void *context, const uint8_t *json, size_t len),
                             void *context);

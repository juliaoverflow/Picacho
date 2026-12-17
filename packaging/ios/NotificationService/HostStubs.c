// The Notification Service Extension and the Contact Provider extension
// link the same Rust library as the app (libpicacho.a), which calls
// functions the app's Swift implements (src/ios.rs, src/ios/keys.rs,
// src/ios/cards.rs, src/ios/bridge.rs, src/manage/{translate,summarize}/system.rs,
// src/manage/speech/engine/apple.rs, src/manage/speech/dictation/apple.rs).
// None of them is reached while a push is handled or contacts are listed;
// these stand in for them
// here (weak, should the extension ever implement one itself). A test (src/manage/apns_push.rs,
// `the_extension_has_every_host_function`) keeps this list complete: a
// function the library gains is a link error here otherwise.

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#define WEAK __attribute__((weak))

typedef void (*PicachoAnswer)(void *context, const uint8_t *answer, size_t len);

// src/ios.rs
WEAK void picacho_ios_publish_widgets(const uint8_t *json, size_t len) {
    (void)json;
    (void)len;
}
WEAK void picacho_ios_notify(const uint8_t *json, size_t len) {
    (void)json;
    (void)len;
}
WEAK void picacho_ios_withdraw_notification(const uint8_t *key, size_t len) {
    (void)key;
    (void)len;
}
WEAK void picacho_ios_notification_categories(const uint8_t *json, size_t len) {
    (void)json;
    (void)len;
}
WEAK void picacho_ios_set_background(bool on) { (void)on; }
// NSEHost.swift schedules a delivery's announcement itself (strong, so
// this stands in only should it ever be left out).
WEAK void picacho_ios_schedule_notifications(const uint8_t *json, size_t len) {
    (void)json;
    (void)len;
}
// The extension sets the icon's count from its answer (`badge`) instead.
WEAK void picacho_ios_set_badge(intptr_t count) { (void)count; }
// No screen to speak for in an extension.
WEAK void picacho_ios_announce(const uint8_t *text, size_t len, bool assertive) {
    (void)text;
    (void)len;
    (void)assertive;
}
WEAK bool picacho_ios_verify_start(int32_t id, const uint8_t *url, size_t len, const uint8_t *title,
                                   size_t title_len) {
    (void)id;
    (void)url;
    (void)len;
    (void)title;
    (void)title_len;
    return false;
}
WEAK void picacho_ios_verify_close(int32_t id) { (void)id; }
WEAK void picacho_ios_open_app_settings(void) {}
// The iPhone's own apps are the app's to bring up to date.
WEAK void picacho_ios_bridge_changed(void) {}
WEAK void picacho_ios_write_begin(void) {}
WEAK void picacho_ios_write_end(void) {}
// No print dialog in an extension (1: printing isn't available).
WEAK bool picacho_ios_print_available(void) { return false; }
WEAK int32_t picacho_ios_print(const uint8_t *pdf, size_t len, const uint8_t *title,
                               size_t title_len, bool landscape) {
    (void)pdf;
    (void)len;
    (void)title;
    (void)title_len;
    (void)landscape;
    return 1;
}

// src/ios/keys.rs: no NFC in an extension.
WEAK bool picacho_ios_nfc_available(void) { return false; }
WEAK bool picacho_ios_nfc_begin(const uint8_t *message, size_t len, const uint8_t *not_key,
                                size_t not_key_len, const uint8_t *hold_still,
                                size_t hold_still_len) {
    (void)message;
    (void)len;
    (void)not_key;
    (void)not_key_len;
    (void)hold_still;
    (void)hold_still_len;
    return false;
}
// 3: the session ended.
WEAK int32_t picacho_ios_nfc_poll(void) { return 3; }
// -1: the key was lost.
WEAK intptr_t picacho_ios_nfc_transceive(const uint8_t *apdu, size_t len, uint8_t *out,
                                         size_t cap) {
    (void)apdu;
    (void)len;
    (void)out;
    (void)cap;
    return -1;
}
WEAK void picacho_ios_nfc_message(const uint8_t *message, size_t len) {
    (void)message;
    (void)len;
}
WEAK void picacho_ios_nfc_end(const uint8_t *error, size_t len) {
    (void)error;
    (void)len;
}

// src/ios/cards.rs: no security key is plugged in here.
WEAK bool picacho_ios_cards_available(void) { return false; }
WEAK intptr_t picacho_ios_cards_slots(uint8_t *out, size_t cap) {
    (void)out;
    (void)cap;
    return 0;
}
WEAK int64_t picacho_ios_cards_open(const uint8_t *name, size_t len) {
    (void)name;
    (void)len;
    return 0;
}
WEAK intptr_t picacho_ios_cards_transmit(int64_t id, const uint8_t *apdu, size_t len,
                                         uint8_t *out, size_t cap) {
    (void)id;
    (void)apdu;
    (void)len;
    (void)out;
    (void)cap;
    return -1;
}
WEAK void picacho_ios_cards_close(int64_t id) { (void)id; }

// src/manage/translate/system.rs and src/manage/summarize/system.rs: the
// system's models aren't offered here; a request is answered with nothing.
WEAK bool picacho_translation_available(void) { return false; }
WEAK void picacho_translation_request(const uint8_t *json, size_t len, PicachoAnswer done,
                                      void *context) {
    (void)json;
    (void)len;
    done(context, NULL, 0);
}
WEAK bool picacho_summarize_available(void) { return false; }
WEAK void picacho_summarize_request(const uint8_t *json, size_t len, PicachoAnswer done,
                                    void *context) {
    (void)json;
    (void)len;
    done(context, NULL, 0);
}

// src/manage/speech/engine/apple.rs: nothing is read aloud from an
// extension; an utterance is never queued.
typedef void (*PicachoSpeechCallback)(uint64_t id, int32_t kind, int64_t location,
                                      int64_t length);
WEAK bool picacho_speech_available(void) { return false; }
WEAK bool picacho_speech_speak(uint64_t id, const uint8_t *text, size_t len,
                               const uint8_t *language, size_t language_len, float rate,
                               PicachoSpeechCallback callback) {
    (void)id;
    (void)text;
    (void)len;
    (void)language;
    (void)language_len;
    (void)rate;
    (void)callback;
    return false;
}
WEAK bool picacho_speech_pause(void) { return false; }
WEAK bool picacho_speech_resume(void) { return false; }
WEAK void picacho_speech_stop(void) {}
WEAK void picacho_speech_idle(void) {}
WEAK void picacho_speech_now_playing(const uint8_t *title, size_t len) {
    (void)title;
    (void)len;
}

// src/manage/speech/dictation/apple.rs: no dictation in an extension.
typedef void (*PicachoDictationCallback)(uint64_t id, int32_t kind, const uint8_t *text,
                                         size_t len);
WEAK bool picacho_dictation_available(void) { return false; }
WEAK bool picacho_dictation_start(uint64_t id, const uint8_t *language, size_t len,
                                  PicachoDictationCallback callback) {
    (void)id;
    (void)language;
    (void)len;
    (void)callback;
    return false;
}
WEAK void picacho_dictation_stop(uint64_t id) { (void)id; }

// src/manage/voice_note.rs: no recording in an extension.
typedef void (*PicachoVoiceNoteCallback)(uint64_t id, int32_t kind, const float *samples,
                                         size_t len, uint32_t rate);
WEAK bool picacho_voice_note_start(uint64_t id, PicachoVoiceNoteCallback callback) {
    (void)id;
    (void)callback;
    return false;
}
WEAK void picacho_voice_note_stop(uint64_t id) { (void)id; }

// src/ios/scenes.rs: the extension has no windows, let alone scenes.
WEAK bool picacho_ios_supports_multiple_windows(void) { return false; }
WEAK void picacho_ios_scene_failed(uint64_t token) { (void)token; }

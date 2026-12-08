package tech.pinal.picacho;

import android.Manifest;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.speech.RecognitionListener;
import android.speech.RecognizerIntent;
import android.speech.SpeechRecognizer;
import java.util.ArrayList;

/**
 * Dictating a message, for Rust (src/android.rs, {@code dictation_*};
 * src/manage/speech/dictation), with the system's {@link SpeechRecognizer}:
 * the on-device recognizer where the phone has one (Android 12 and later),
 * else the system's recognizer asked to keep to the device
 * ({@code EXTRA_PREFER_OFFLINE}).
 *
 * <p>Rust starts a session with an id; what is heard comes back through
 * {@link Native#dictationEvent}: words still being recognized (1), words
 * settled (2), the end (3), or a failure (4, with why: "denied",
 * "language", "microphone", "busy" or "failed"). Android's recognizer
 * stops after each pause in speaking: each phrase's result is reported and
 * listening starts again until Rust stops it. The microphone permission is
 * asked for (through {@link PicachoActivity}) the first time.
 *
 * <p>The recognizer is used on the main thread only, as Android requires.
 */
final class Dictation {
    static final int PARTIAL = 1;
    static final int FINAL = 2;
    static final int ENDED = 3;
    static final int FAILED = 4;

    /** The request code of the microphone permission's prompt. */
    static final int PERMISSION_REQUEST = 7301;
    /** How long stopping waits for the last phrase's result, in ms. */
    private static final long STOP_WAIT_MS = 3000;
    /** The longest language tag accepted. */
    private static final int MAX_LANGUAGE = 32;

    private static final Handler MAIN = new Handler(Looper.getMainLooper());

    // All on the main thread.
    private static SpeechRecognizer recognizer;
    private static long current;
    private static boolean stopping;
    private static String language = "";
    private static Context app;
    /** The session waiting for the permission prompt's answer. */
    private static long waitingForPermission;

    private Dictation() {}

    private static void report(long id, int kind, String text) {
        Native.dictationEvent(id, kind, text == null ? "" : text);
    }

    /** Whether the phone can recognize speech. From any thread. */
    static boolean available(Context context) {
        try {
            if (Build.VERSION.SDK_INT >= 31
                    && SpeechRecognizer.isOnDeviceRecognitionAvailable(context)) {
                return true;
            }
            return SpeechRecognizer.isRecognitionAvailable(context);
        } catch (RuntimeException e) {
            return false;
        }
    }

    /**
     * Starts dictation session {@code id} in {@code tag} (a BCP 47 tag, or
     * "" for the phone's language), in place of any. From any thread.
     */
    static boolean start(Context context, long id, String tag) {
        if (id <= 0) {
            return false;
        }
        final Context application = context.getApplicationContext();
        final String wanted = tag == null || tag.length() > MAX_LANGUAGE ? "" : tag;
        MAIN.post(
                () -> {
                    if (current != 0) {
                        finish(null);
                    }
                    app = application;
                    current = id;
                    stopping = false;
                    language = wanted;
                    if (app.checkSelfPermission(Manifest.permission.RECORD_AUDIO)
                            == PackageManager.PERMISSION_GRANTED) {
                        begin();
                        return;
                    }
                    PicachoActivity activity = PicachoActivity.current();
                    if (activity == null) {
                        finish("denied");
                        return;
                    }
                    waitingForPermission = id;
                    activity.requestPermissions(
                            new String[] {Manifest.permission.RECORD_AUDIO}, PERMISSION_REQUEST);
                });
        return true;
    }

    /** The permission prompt's answer, from {@link PicachoActivity}. UI thread. */
    static void permissionResult(int[] results) {
        long id = waitingForPermission;
        waitingForPermission = 0;
        if (id == 0 || id != current) {
            return;
        }
        if (results.length > 0 && results[0] == PackageManager.PERMISSION_GRANTED) {
            begin();
        } else {
            finish("denied");
        }
    }

    private static void begin() {
        try {
            if (recognizer == null) {
                if (Build.VERSION.SDK_INT >= 31
                        && SpeechRecognizer.isOnDeviceRecognitionAvailable(app)) {
                    recognizer = SpeechRecognizer.createOnDeviceSpeechRecognizer(app);
                } else {
                    recognizer = SpeechRecognizer.createSpeechRecognizer(app);
                }
                recognizer.setRecognitionListener(listener(current));
            }
            listen();
        } catch (RuntimeException e) {
            finish("failed");
        }
    }

    private static void listen() {
        Intent intent = new Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH);
        intent.putExtra(
                RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM);
        intent.putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true);
        intent.putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE, true);
        intent.putExtra(RecognizerIntent.EXTRA_CALLING_PACKAGE, app.getPackageName());
        if (!language.isEmpty()) {
            intent.putExtra(RecognizerIntent.EXTRA_LANGUAGE, language);
        }
        recognizer.startListening(intent);
    }

    private static String first(Bundle results) {
        if (results == null) {
            return "";
        }
        ArrayList<String> heard = results.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION);
        return heard == null || heard.isEmpty() || heard.get(0) == null ? "" : heard.get(0);
    }

    private static RecognitionListener listener(long id) {
        return new RecognitionListener() {
            @Override
            public void onReadyForSpeech(Bundle params) {}

            @Override
            public void onBeginningOfSpeech() {}

            @Override
            public void onRmsChanged(float rms) {}

            @Override
            public void onBufferReceived(byte[] buffer) {}

            @Override
            public void onEndOfSpeech() {}

            @Override
            public void onEvent(int type, Bundle params) {}

            @Override
            public void onPartialResults(Bundle results) {
                if (current == id) {
                    report(id, PARTIAL, first(results));
                }
            }

            @Override
            public void onResults(Bundle results) {
                if (current != id) {
                    return;
                }
                String text = first(results);
                if (!text.isEmpty()) {
                    report(id, FINAL, text);
                }
                phraseEnded();
            }

            @Override
            public void onError(int error) {
                if (current != id) {
                    return;
                }
                switch (error) {
                    case SpeechRecognizer.ERROR_NO_MATCH:
                    case SpeechRecognizer.ERROR_SPEECH_TIMEOUT:
                        // Silence: listen on, unless stopping.
                        phraseEnded();
                        break;
                    case SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS:
                        finish("denied");
                        break;
                    case SpeechRecognizer.ERROR_LANGUAGE_NOT_SUPPORTED:
                    case SpeechRecognizer.ERROR_LANGUAGE_UNAVAILABLE:
                        finish("language");
                        break;
                    case SpeechRecognizer.ERROR_AUDIO:
                        finish("microphone");
                        break;
                    case SpeechRecognizer.ERROR_RECOGNIZER_BUSY:
                        finish("busy");
                        break;
                    default:
                        finish("failed");
                }
            }
        };
    }

    /** A phrase ended: listen on, or (stopping) end. */
    private static void phraseEnded() {
        if (stopping) {
            finish(null);
            return;
        }
        try {
            listen();
        } catch (RuntimeException e) {
            finish("failed");
        }
    }

    /** Stops session {@code id}: what was being said settles, then it ends. */
    static void stop(long id) {
        MAIN.post(
                () -> {
                    if (current != id || stopping) {
                        return;
                    }
                    stopping = true;
                    if (recognizer == null) {
                        finish(null);
                        return;
                    }
                    recognizer.stopListening();
                    MAIN.postDelayed(
                            () -> {
                                if (current == id) {
                                    finish(null);
                                }
                            },
                            STOP_WAIT_MS);
                });
    }

    /** Ends the session, the recognizer let go, reporting why (null: ended). */
    private static void finish(String failure) {
        long id = current;
        current = 0;
        stopping = false;
        waitingForPermission = 0;
        if (recognizer != null) {
            try {
                recognizer.destroy();
            } catch (RuntimeException e) {
                // Already gone with its service.
            }
            recognizer = null;
        }
        if (id == 0) {
            return;
        }
        if (failure == null) {
            report(id, ENDED, "");
        } else {
            report(id, FAILED, failure);
        }
    }
}

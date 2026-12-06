package tech.pinal.picacho;

import android.content.Context;
import android.media.AudioAttributes;
import android.media.AudioFocusRequest;
import android.media.AudioManager;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.speech.tts.TextToSpeech;
import android.speech.tts.UtteranceProgressListener;
import android.speech.tts.Voice;
import java.util.Locale;
import java.util.MissingResourceException;
import java.util.Set;

/**
 * Reading messages and daily digests aloud, for Rust (src/android.rs,
 * {@code speech_*}; src/manage/speech/engine/android.rs), with the system's
 * {@link TextToSpeech}.
 *
 * <p>Rust speaks one utterance at a time, each with an id; what happens to
 * it comes back through {@link Native#speechEvent}: started (1), a word's
 * range in UTF-16 code units (2), finished (3), interrupted by another
 * app taking the sound (5), failed (6), no voice on the device (7).
 *
 * <p>The engine starts when first asked (asynchronously: an utterance asked
 * for meanwhile waits for it) and is shut down by {@link #release} when
 * Rust has had nothing to read for a while. Only voices that run on the
 * device are used: mail is never sent to a network voice. While reading,
 * Picacho holds transient audio focus (other apps pause), given back by
 * {@link #idle}.
 */
final class Speech {
    static final int STARTED = 1;
    static final int WORD = 2;
    static final int FINISHED = 3;
    static final int INTERRUPTED = 5;
    static final int FAILED = 6;
    static final int NO_VOICE = 7;

    private static final int NONE = 0;
    private static final int STARTING = 1;
    private static final int READY = 2;

    private static final AudioAttributes ATTRIBUTES =
            new AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                    .build();

    private static final Object LOCK = new Object();

    /** The engine, once started; guarded by {@code LOCK}, as is the rest. */
    private static TextToSpeech tts;
    private static int state = NONE;
    /** Counts releases, so an engine started before one is shut down. */
    private static int generation;
    /** The utterance waiting for the engine to start. */
    private static Pending pending;
    /** The utterance being spoken; 0 for none. */
    private static long current;
    /** The language whose voice is set ("" for the phone's own). */
    private static String voiceFor;
    private static AudioManager audio;
    private static AudioFocusRequest focus;
    private static boolean focused;

    private Speech() {}

    private static final class Pending {
        final long id;
        final String text;
        final String language;
        final float rate;

        Pending(long id, String text, String language, float rate) {
            this.id = id;
            this.text = text;
            this.language = language;
            this.rate = rate;
        }
    }

    private static void report(long id, int kind, int start, int end) {
        Native.speechEvent(id, kind, start, end);
    }

    private static void report(long id, int kind) {
        report(id, kind, 0, 0);
    }

    private static long idOf(String utterance) {
        try {
            return Long.parseLong(utterance);
        } catch (NumberFormatException | NullPointerException e) {
            return 0;
        }
    }

    private static final UtteranceProgressListener PROGRESS =
            new UtteranceProgressListener() {
                @Override
                public void onStart(String utterance) {
                    report(idOf(utterance), STARTED);
                }

                @Override
                public void onDone(String utterance) {
                    long id = idOf(utterance);
                    synchronized (LOCK) {
                        if (current == id) {
                            current = 0;
                        }
                    }
                    report(id, FINISHED);
                }

                @Override
                @Deprecated
                public void onError(String utterance) {
                    report(idOf(utterance), FAILED);
                }

                @Override
                public void onError(String utterance, int errorCode) {
                    report(idOf(utterance), FAILED);
                }

                @Override
                public void onStop(String utterance, boolean interrupted) {
                    // Stopped by Rust (or by losing the sound, reported
                    // there): Rust no longer waits for it.
                }

                @Override
                public void onRangeStart(String utterance, int start, int end, int frame) {
                    report(idOf(utterance), WORD, start, end);
                }
            };

    /**
     * Starts speaking {@code text} in {@code language} (a BCP 47 tag, or ""
     * for the phone's language) at {@code rate} (1 is normal), in place of
     * anything being spoken. From any thread; false where it can't be asked.
     */
    static boolean speak(Context context, long id, String text, String language, float rate) {
        if (text == null || id <= 0) {
            return false;
        }
        Pending utterance = new Pending(id, text, language == null ? "" : language, rate);
        synchronized (LOCK) {
            current = id;
            if (state == READY && tts != null) {
                say(context, utterance);
                return true;
            }
            pending = utterance;
            if (state == NONE) {
                start(context.getApplicationContext());
            }
            return true;
        }
    }

    /** Starts the engine, on the main thread (its callbacks' thread). */
    private static void start(Context app) {
        state = STARTING;
        final int startedIn = generation;
        new Handler(Looper.getMainLooper())
                .post(
                        () -> {
                            synchronized (LOCK) {
                                if (generation != startedIn || state != STARTING) {
                                    return;
                                }
                                // onInit comes later on this thread, after
                                // `tts` is set.
                                tts = new TextToSpeech(app, status -> started(app, startedIn, status));
                            }
                        });
    }

    private static void started(Context app, int startedIn, int status) {
        synchronized (LOCK) {
            if (generation != startedIn || tts == null) {
                return;
            }
            Pending waiting = pending;
            pending = null;
            if (status != TextToSpeech.SUCCESS) {
                tts.shutdown();
                tts = null;
                state = NONE;
                if (waiting != null) {
                    report(waiting.id, FAILED);
                }
                return;
            }
            state = READY;
            tts.setOnUtteranceProgressListener(PROGRESS);
            tts.setAudioAttributes(ATTRIBUTES);
            if (waiting != null && waiting.id == current) {
                say(app, waiting);
            }
        }
    }

    /** Speaks {@code utterance}, with {@code LOCK} held and the engine ready. */
    private static void say(Context context, Pending utterance) {
        if (!chooseVoice(utterance.language)) {
            report(utterance.id, NO_VOICE);
            return;
        }
        requestFocus(context);
        tts.setSpeechRate(Math.max(0.25f, Math.min(4f, utterance.rate)));
        String text = utterance.text;
        int most = TextToSpeech.getMaxSpeechInputLength();
        if (text.length() > most) {
            int end = most;
            if (Character.isHighSurrogate(text.charAt(end - 1))) {
                end--;
            }
            text = text.substring(0, end);
        }
        int result =
                tts.speak(text, TextToSpeech.QUEUE_FLUSH, new Bundle(), Long.toString(utterance.id));
        if (result != TextToSpeech.SUCCESS) {
            report(utterance.id, FAILED);
        }
    }

    /**
     * Sets a voice for {@code language} that runs on the device (the
     * phone's own language's where none speaks it); false where there is
     * none.
     */
    private static boolean chooseVoice(String language) {
        if (language.equals(voiceFor)) {
            return true;
        }
        Set<Voice> voices;
        try {
            voices = tts.getVoices();
        } catch (RuntimeException e) {
            voices = null;
        }
        if (voices == null) {
            return false;
        }
        Locale phone = Locale.getDefault();
        Voice chosen = language.isEmpty() ? null : pick(voices, Locale.forLanguageTag(language));
        if (chosen == null) {
            chosen = pick(voices, phone);
        }
        if (chosen == null || tts.setVoice(chosen) != TextToSpeech.SUCCESS) {
            return false;
        }
        voiceFor = language;
        return true;
    }

    /** A locale's language as ISO 639-2, so "he" and "iw" are one. */
    private static String language(Locale locale) {
        try {
            return locale.getISO3Language();
        } catch (MissingResourceException e) {
            return locale.getLanguage();
        }
    }

    /** The best installed, offline voice of {@code wanted}'s language. */
    private static Voice pick(Set<Voice> voices, Locale wanted) {
        String want = language(wanted);
        if (want.isEmpty()) {
            return null;
        }
        String phoneCountry = Locale.getDefault().getCountry();
        Voice best = null;
        int bestScore = Integer.MIN_VALUE;
        for (Voice voice : voices) {
            if (voice == null || voice.isNetworkConnectionRequired()) {
                continue;
            }
            Set<String> features = voice.getFeatures();
            if (features != null
                    && features.contains(TextToSpeech.Engine.KEY_FEATURE_NOT_INSTALLED)) {
                continue;
            }
            Locale locale = voice.getLocale();
            if (locale == null || !want.equals(language(locale))) {
                continue;
            }
            int score = voice.getQuality();
            if (!wanted.getCountry().isEmpty() && wanted.getCountry().equals(locale.getCountry())) {
                score += 2000;
            } else if (phoneCountry.equals(locale.getCountry())) {
                score += 1000;
            }
            if (score > bestScore) {
                best = voice;
                bestScore = score;
            }
        }
        return best;
    }

    private static void requestFocus(Context context) {
        if (focused) {
            return;
        }
        if (audio == null) {
            audio = context.getApplicationContext().getSystemService(AudioManager.class);
        }
        if (audio == null) {
            return;
        }
        if (focus == null) {
            focus =
                    new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN_TRANSIENT)
                            .setAudioAttributes(ATTRIBUTES)
                            .setOnAudioFocusChangeListener(Speech::focusChanged)
                            .build();
        }
        focused = audio.requestAudioFocus(focus) == AudioManager.AUDIOFOCUS_REQUEST_GRANTED;
    }

    private static void abandonFocus() {
        if (focused && audio != null && focus != null) {
            audio.abandonAudioFocusRequest(focus);
        }
        focused = false;
    }

    /** Another app took the sound: stop, and tell Rust (which pauses). */
    private static void focusChanged(int change) {
        if (change != AudioManager.AUDIOFOCUS_LOSS
                && change != AudioManager.AUDIOFOCUS_LOSS_TRANSIENT) {
            return;
        }
        long id;
        synchronized (LOCK) {
            id = current;
            current = 0;
            if (change == AudioManager.AUDIOFOCUS_LOSS) {
                abandonFocus();
            }
            if (tts != null && state == READY) {
                tts.stop();
            }
        }
        if (id != 0) {
            report(id, INTERRUPTED);
        }
    }

    /** Stops speaking. From any thread. */
    static void stop() {
        synchronized (LOCK) {
            current = 0;
            pending = null;
            if (tts != null && state == READY) {
                tts.stop();
            }
        }
    }

    /** Nothing more to read for now: the sound is given back. */
    static void idle() {
        synchronized (LOCK) {
            current = 0;
            pending = null;
            abandonFocus();
        }
    }

    /** Shuts the engine down until reading starts again. */
    static void release() {
        synchronized (LOCK) {
            generation++;
            current = 0;
            pending = null;
            voiceFor = null;
            abandonFocus();
            if (tts != null) {
                tts.shutdown();
                tts = null;
            }
            state = NONE;
        }
    }
}

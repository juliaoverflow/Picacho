package tech.pinal.picacho;

import android.content.Context;
import android.media.AudioAttributes;
import android.media.AudioFocusRequest;
import android.media.AudioFormat;
import android.media.AudioManager;
import android.media.AudioTrack;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.speech.tts.TextToSpeech;
import android.speech.tts.UtteranceProgressListener;
import android.speech.tts.Voice;
import java.io.File;
import java.util.ArrayList;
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
 * range in UTF-16 code units (2), finished (3), interrupted by another app
 * taking the sound (5), failed (6), no voice on the device (7).
 *
 * <p>Each utterance is synthesized into memory first, not to the speaker:
 * {@code synthesizeToFile} into {@code /dev/null} (nothing of the mail is
 * written anywhere), its sound collected from {@code onAudioAvailable} and
 * the frame each word starts at from {@code onRangeStart}. It is then
 * played with an {@link AudioTrack}, which pauses and goes on where it
 * was ({@link #pause}, {@link #resume}); the playing position, read every
 * {@code TICK_MS}, says which word is heard and when it ends.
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

    /** The most sound one utterance may make, in bytes (minutes of it). */
    private static final int MAX_AUDIO = 32 * 1024 * 1024;
    /** The most word boundaries kept for one utterance. */
    private static final int MAX_WORDS = 4096;
    /** How often the playing position is read, in milliseconds. */
    private static final long TICK_MS = 50;
    /** Where synthesis is written: nowhere; its sound is collected in memory. */
    private static final File NOWHERE = new File("/dev/null");

    private static final AudioAttributes ATTRIBUTES =
            new AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                    .build();

    private static final Object LOCK = new Object();
    private static final Handler MAIN = new Handler(Looper.getMainLooper());

    /** The engine, once started; guarded by {@code LOCK}, as is the rest. */
    private static TextToSpeech tts;
    private static int state = NONE;
    /** Counts releases, so an engine started before one is shut down. */
    private static int generation;
    /** The utterance waiting for the engine to start. */
    private static Pending pending;
    /** The utterance being synthesized or played; 0 for none. */
    private static long current;
    /** Its synthesis, while it lasts. */
    private static Synthesis synthesis;
    /** Its playing. */
    private static Playing playing;
    /** The language whose voice is set ("" for the phone's own). */
    private static String voiceFor;
    private static AudioManager audio;
    private static AudioFocusRequest focus;
    private static boolean focused;
    private static Context app;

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

    /** An utterance's sound and word boundaries, as they are synthesized. */
    private static final class Synthesis {
        final long id;
        /**
         * The sound, as it came: a list of pieces rather than a growing
         * buffer, which doubled as it grew and was copied again whole to be
         * played (a long utterance's 32 MB held four times over at once).
         */
        final ArrayList<byte[]> sound = new ArrayList<>();
        /** Bytes of sound in {@code sound}. */
        int size;
        /** Each word's frame, start and end, in order. */
        final ArrayList<int[]> words = new ArrayList<>();
        int sampleRate;
        int encoding = AudioFormat.ENCODING_PCM_16BIT;
        int channels = 1;
        boolean tooLong;

        Synthesis(long id) {
            this.id = id;
        }
    }

    /** An utterance being played. */
    private static final class Playing {
        final long id;
        final AudioTrack track;
        final int frames;
        final ArrayList<int[]> words;
        int next;
        boolean paused;

        Playing(long id, AudioTrack track, int frames, ArrayList<int[]> words) {
            this.id = id;
            this.track = track;
            this.frames = frames;
            this.words = words;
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

    /** The synthesis of {@code utterance}, with {@code LOCK} held; null if stale. */
    private static Synthesis synthesisOf(String utterance) {
        long id = idOf(utterance);
        return synthesis != null && synthesis.id == id ? synthesis : null;
    }

    private static final UtteranceProgressListener PROGRESS =
            new UtteranceProgressListener() {
                @Override
                public void onStart(String utterance) {}

                @Override
                public void onBeginSynthesis(
                        String utterance, int sampleRate, int audioFormat, int channelCount) {
                    synchronized (LOCK) {
                        Synthesis s = synthesisOf(utterance);
                        if (s != null) {
                            s.sampleRate = sampleRate;
                            s.encoding = audioFormat;
                            s.channels = channelCount;
                        }
                    }
                }

                @Override
                public void onAudioAvailable(String utterance, byte[] chunk) {
                    synchronized (LOCK) {
                        Synthesis s = synthesisOf(utterance);
                        if (s == null || chunk == null || s.tooLong) {
                            return;
                        }
                        if (s.size + chunk.length > MAX_AUDIO) {
                            s.tooLong = true;
                            s.sound.clear();
                            return;
                        }
                        // The engine may use its array again.
                        s.sound.add(chunk.clone());
                        s.size += chunk.length;
                    }
                }

                @Override
                public void onRangeStart(String utterance, int start, int end, int frame) {
                    synchronized (LOCK) {
                        Synthesis s = synthesisOf(utterance);
                        if (s != null && s.words.size() < MAX_WORDS) {
                            s.words.add(new int[] {frame, start, end});
                        }
                    }
                }

                @Override
                public void onDone(String utterance) {
                    synchronized (LOCK) {
                        Synthesis s = synthesisOf(utterance);
                        if (s == null) {
                            return;
                        }
                        synthesis = null;
                        play(s);
                    }
                }

                @Override
                @Deprecated
                public void onError(String utterance) {
                    failed(utterance);
                }

                @Override
                public void onError(String utterance, int errorCode) {
                    failed(utterance);
                }

                @Override
                public void onStop(String utterance, boolean interrupted) {
                    // Stopped by Rust: it no longer waits for it.
                }
            };

    private static void failed(String utterance) {
        long id;
        synchronized (LOCK) {
            Synthesis s = synthesisOf(utterance);
            if (s == null) {
                return;
            }
            synthesis = null;
            id = s.id;
        }
        report(id, FAILED);
    }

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
            app = context.getApplicationContext();
            stopLocked();
            current = id;
            if (state == READY && tts != null) {
                synthesize(utterance);
                return true;
            }
            pending = utterance;
            if (state == NONE) {
                start(app);
            }
            return true;
        }
    }

    /** Starts the engine, on the main thread (its callbacks' thread). */
    private static void start(Context app) {
        state = STARTING;
        final int startedIn = generation;
        MAIN.post(
                () -> {
                    synchronized (LOCK) {
                        if (generation != startedIn || state != STARTING) {
                            return;
                        }
                        // onInit comes later on this thread, after `tts` is set.
                        tts = new TextToSpeech(app, status -> started(startedIn, status));
                    }
                });
    }

    private static void started(int startedIn, int status) {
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
            if (waiting != null && waiting.id == current) {
                synthesize(waiting);
            }
        }
    }

    /** Synthesizes {@code utterance} into memory, with {@code LOCK} held. */
    private static void synthesize(Pending utterance) {
        if (!chooseVoice(utterance.language)) {
            report(utterance.id, NO_VOICE);
            return;
        }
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
        synthesis = new Synthesis(utterance.id);
        int result =
                tts.synthesizeToFile(text, new Bundle(), NOWHERE, Long.toString(utterance.id));
        if (result != TextToSpeech.SUCCESS) {
            synthesis = null;
            report(utterance.id, FAILED);
        }
    }

    /** Bytes in one frame of {@code s}'s sound. */
    private static int frameBytes(Synthesis s) {
        int sample;
        switch (s.encoding) {
            case AudioFormat.ENCODING_PCM_8BIT:
                sample = 1;
                break;
            case AudioFormat.ENCODING_PCM_FLOAT:
                sample = 4;
                break;
            default:
                sample = 2;
        }
        return sample * Math.max(1, s.channels);
    }

    /** Plays what {@code s} synthesized, with {@code LOCK} held. */
    private static void play(Synthesis s) {
        if (s.id != current) {
            return;
        }
        if (s.tooLong || s.sampleRate <= 0) {
            s.sound.clear();
            report(s.id, FAILED);
            return;
        }
        int frame = frameBytes(s);
        int frames = s.size / frame;
        // One array the track's size (a static track is written at once),
        // each piece let go of as it's copied in.
        byte[] sound = new byte[frames * frame];
        int at = 0;
        for (int i = 0; i < s.sound.size(); i++) {
            byte[] piece = s.sound.get(i);
            s.sound.set(i, null);
            int n = Math.min(piece.length, sound.length - at);
            System.arraycopy(piece, 0, sound, at, n);
            at += n;
        }
        s.sound.clear();
        if (frames == 0) {
            // Nothing to hear (only punctuation): done at once.
            report(s.id, STARTED);
            report(s.id, FINISHED);
            current = 0;
            return;
        }
        AudioTrack track;
        try {
            track =
                    new AudioTrack.Builder()
                            .setAudioAttributes(ATTRIBUTES)
                            .setAudioFormat(
                                    new AudioFormat.Builder()
                                            .setEncoding(s.encoding)
                                            .setSampleRate(s.sampleRate)
                                            .setChannelMask(
                                                    s.channels >= 2
                                                            ? AudioFormat.CHANNEL_OUT_STEREO
                                                            : AudioFormat.CHANNEL_OUT_MONO)
                                            .build())
                            .setTransferMode(AudioTrack.MODE_STATIC)
                            .setBufferSizeInBytes(frames * frame)
                            .build();
            track.write(sound, 0, frames * frame);
        } catch (RuntimeException e) {
            report(s.id, FAILED);
            return;
        }
        requestFocus();
        playing = new Playing(s.id, track, frames, s.words);
        track.play();
        report(s.id, STARTED);
        MAIN.postDelayed(Speech::tick, TICK_MS);
    }

    /** Reads where the playing got to: the word heard, and its end. */
    private static void tick() {
        long id;
        int[] word = null;
        boolean done = false;
        synchronized (LOCK) {
            Playing p = playing;
            if (p == null) {
                return;
            }
            id = p.id;
            int head;
            try {
                head = p.track.getPlaybackHeadPosition();
            } catch (IllegalStateException e) {
                head = p.frames;
            }
            while (p.next < p.words.size() && p.words.get(p.next)[0] <= head) {
                word = p.words.get(p.next);
                p.next++;
            }
            if (head >= p.frames) {
                done = true;
                p.track.release();
                playing = null;
                current = 0;
            } else if (!p.paused) {
                MAIN.postDelayed(Speech::tick, TICK_MS);
            }
        }
        if (word != null) {
            report(id, WORD, word[1], word[2]);
        }
        if (done) {
            report(id, FINISHED);
        }
    }

    /** Pauses where it is; false when nothing is being played. From any thread. */
    static boolean pause() {
        synchronized (LOCK) {
            Playing p = playing;
            if (p == null || p.paused) {
                return false;
            }
            try {
                p.track.pause();
            } catch (IllegalStateException e) {
                return false;
            }
            p.paused = true;
            return true;
        }
    }

    /** Goes on from where it paused; false when nothing is paused. From any thread. */
    static boolean resume() {
        synchronized (LOCK) {
            Playing p = playing;
            if (p == null || !p.paused) {
                return false;
            }
            requestFocus();
            try {
                p.track.play();
            } catch (IllegalStateException e) {
                return false;
            }
            p.paused = false;
            MAIN.postDelayed(Speech::tick, TICK_MS);
            return true;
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

    private static void requestFocus() {
        if (focused || app == null) {
            return;
        }
        if (audio == null) {
            audio = app.getSystemService(AudioManager.class);
        }
        if (audio == null) {
            return;
        }
        if (focus == null) {
            focus =
                    new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN_TRANSIENT)
                            .setAudioAttributes(ATTRIBUTES)
                            .setOnAudioFocusChangeListener(Speech::focusChanged, MAIN)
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

    /** Another app took the sound: pause there, and tell Rust. */
    private static void focusChanged(int change) {
        if (change != AudioManager.AUDIOFOCUS_LOSS
                && change != AudioManager.AUDIOFOCUS_LOSS_TRANSIENT) {
            return;
        }
        long id;
        synchronized (LOCK) {
            id = current;
            if (change == AudioManager.AUDIOFOCUS_LOSS) {
                abandonFocus();
            }
        }
        if (id != 0) {
            report(id, INTERRUPTED);
        }
    }

    /** Stops what is synthesized or played, with {@code LOCK} held. */
    private static void stopLocked() {
        current = 0;
        pending = null;
        synthesis = null;
        if (playing != null) {
            try {
                playing.track.stop();
            } catch (IllegalStateException e) {
                // Not playing: nothing to stop.
            }
            playing.track.release();
            playing = null;
        }
        if (tts != null && state == READY) {
            tts.stop();
        }
    }

    /** Stops speaking. From any thread. */
    static void stop() {
        synchronized (LOCK) {
            stopLocked();
        }
    }

    /** Nothing more to read for now: the sound is given back. */
    static void idle() {
        synchronized (LOCK) {
            stopLocked();
            abandonFocus();
        }
    }

    /** Shuts the engine down until reading starts again. */
    static void release() {
        synchronized (LOCK) {
            generation++;
            stopLocked();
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

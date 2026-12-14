package tech.pinal.picacho;

import android.Manifest;
import android.annotation.SuppressLint;
import android.content.Context;
import android.content.pm.PackageManager;
import android.media.AudioFormat;
import android.media.AudioRecord;
import android.media.MediaRecorder;
import android.os.Handler;
import android.os.Looper;

/**
 * Recording a voice note, for Rust (src/android.rs, {@code voice_note_*};
 * src/manage/voice_note.rs), with {@link AudioRecord}: the microphone as
 * 16-bit mono PCM at {@link #RATE}, read on a thread of its own and handed
 * over every {@link #BLOCK_MS} ms through {@link Native#voiceNoteSamples}.
 *
 * <p>Rust starts a session with an id and stops it; when the microphone is
 * let go, {@link Native#voiceNoteEvent} says how: ended (1), or failed
 * because the permission was refused (2), the microphone couldn't be used
 * (3) or another app has it (4). The microphone permission is asked for
 * (through {@link PicachoActivity}) the first time, as dictation does.
 */
final class VoiceRecorder {
    static final int ENDED = 1;
    static final int DENIED = 2;
    static final int MICROPHONE = 3;
    static final int BUSY = 4;

    /** The request code of the microphone permission's prompt. */
    static final int PERMISSION_REQUEST = 7302;
    /** The one rate every Android phone records at. */
    private static final int RATE = 44100;
    /** How much is handed to Rust at a time, in ms. */
    private static final int BLOCK_MS = 100;

    private static final Handler MAIN = new Handler(Looper.getMainLooper());

    // On the main thread.
    private static long current;
    private static Capture capture;
    private static Context app;
    /** The session waiting for the permission prompt's answer. */
    private static long waitingForPermission;

    private VoiceRecorder() {}

    /** Starts session {@code id}, in place of any. From any thread. */
    static boolean start(Context context, long id) {
        if (id <= 0) {
            return false;
        }
        final Context application = context.getApplicationContext();
        MAIN.post(
                () -> {
                    if (current != 0) {
                        end();
                    }
                    app = application;
                    current = id;
                    if (app.checkSelfPermission(Manifest.permission.RECORD_AUDIO)
                            == PackageManager.PERMISSION_GRANTED) {
                        begin();
                        return;
                    }
                    PicachoActivity activity = PicachoActivity.current();
                    if (activity == null) {
                        current = 0;
                        Native.voiceNoteEvent(id, DENIED);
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
            current = 0;
            Native.voiceNoteEvent(id, DENIED);
        }
    }

    private static void begin() {
        capture = new Capture(current);
        capture.start();
    }

    /** Stops session {@code id}: the microphone is let go, then it ends. */
    static void stop(long id) {
        MAIN.post(
                () -> {
                    if (current == id) {
                        end();
                    }
                });
    }

    /** Ends the current session; its thread reports when it let go. */
    private static void end() {
        long id = current;
        current = 0;
        if (capture != null) {
            capture.stopping = true;
            capture = null;
        } else if (id != 0) {
            // Still waiting for the permission: nothing was opened.
            waitingForPermission = 0;
            Native.voiceNoteEvent(id, ENDED);
        }
    }

    private static final class Capture extends Thread {
        private final long id;
        volatile boolean stopping;

        Capture(long id) {
            super("voice-note");
            this.id = id;
        }

        // The permission was checked, or granted, before this starts.
        @SuppressLint("MissingPermission")
        @Override
        public void run() {
            int block = RATE * BLOCK_MS / 1000 * 2;
            int least =
                    AudioRecord.getMinBufferSize(
                            RATE, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT);
            if (least <= 0) {
                Native.voiceNoteEvent(id, MICROPHONE);
                return;
            }
            AudioRecord record;
            try {
                record =
                        new AudioRecord(
                                MediaRecorder.AudioSource.MIC,
                                RATE,
                                AudioFormat.CHANNEL_IN_MONO,
                                AudioFormat.ENCODING_PCM_16BIT,
                                Math.max(least, block * 4));
            } catch (SecurityException e) {
                Native.voiceNoteEvent(id, DENIED);
                return;
            } catch (RuntimeException e) {
                Native.voiceNoteEvent(id, MICROPHONE);
                return;
            }
            if (record.getState() != AudioRecord.STATE_INITIALIZED) {
                record.release();
                Native.voiceNoteEvent(id, MICROPHONE);
                return;
            }
            int kind = ENDED;
            try {
                record.startRecording();
                if (record.getRecordingState() != AudioRecord.RECORDSTATE_RECORDING) {
                    kind = BUSY;
                } else {
                    byte[] buffer = new byte[block];
                    while (!stopping) {
                        int n = record.read(buffer, 0, buffer.length);
                        if (n < 0) {
                            kind = MICROPHONE;
                            break;
                        }
                        if (n > 0) {
                            Native.voiceNoteSamples(id, buffer, n, RATE);
                        }
                    }
                }
            } catch (RuntimeException e) {
                kind = MICROPHONE;
            } finally {
                try {
                    record.stop();
                } catch (IllegalStateException e) {
                    // Never started.
                }
                record.release();
            }
            Native.voiceNoteEvent(id, kind);
        }
    }
}

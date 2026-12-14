package tech.pinal.picacho;

import android.content.Context;

/**
 * The Rust side (libpicacho.so, src/android.rs). The activity and the
 * service each load it before calling in; loading it twice in a process
 * gives the same library, whose state they share.
 */
final class Native {
    static {
        System.loadLibrary("picacho");
    }

    private Native() {}

    /** Hands over the application's context; first thing in each component. */
    static native void attach(Context context);

    /** The process's first activity is about to start its window. */
    static native void beforeActivity();

    /** {@link MailService} started; {@code dataDir} holds the mail store. */
    static native void serviceStarted(String dataDir);

    /** {@link MailService} ended. */
    static native void serviceStopped();

    /** The process is about to be ended: stop checking and save what's pending. */
    static native void shutdown();

    /**
     * Back, from PicachoActivity's back callback: {@code phase} 0 a swipe
     * started, 1 it moved ({@code progress} 0 to 1), 2 go back, 3 the swipe
     * was let go of without going back.
     */
    static native void back(int phase, float progress);

    /**
     * The system bars', display cutout's and keyboard's insets, in points,
     * from PicachoActivity's window insets.
     */
    static native void insets(float top, float bottom, float left, float right, float keyboard);

    /** Whether the system is in dark mode, from PicachoActivity's configuration. */
    static native void nightMode(boolean dark);

    /**
     * Whether a hardware keyboard is connected and open (not folded away),
     * from PicachoActivity's configuration.
     */
    static native void hardwareKeyboard(boolean connected);

    /** A notification was tapped: {@code target} is where it goes (see Notifier). */
    static native void open(String target);

    /**
     * A new-mail notification's button was pressed (Mark as Read, Archive,
     * Delete): {@code target} names the messages and the button (see
     * Notifier).
     */
    static native void quick(String target);

    /**
     * Another app handed Picacho something to open (see {@link Shared}): a
     * mailto: link, an email file's path, "attach:" and a shared file's, or
     * a {@code picacho://widget/...} deep link from a home-screen widget.
     */
    static native void launch(String request);

    /**
     * Rebuilds {@code widget-snapshot.json} from the local mail store at
     * {@code dataDir} and refreshes all placed home-screen widgets.
     */
    static native void refreshWidgets(String dataDir);

    /**
     * An answer to a request Rust made ({@link VerifyActivity}, {@link Passkeys}):
     * {@code value} is the answer, or null when there is nothing more.
     */
    static native void answer(int id, String value);

    /**
     * A UnifiedPush distributor gave the instance {@code token} (a JMAP
     * account's connection token) an endpoint, for its server's push
     * subscription. Blocks.
     */
    static native void pushEndpoint(String dataDir, String token, String endpoint);

    /** A push for {@code token}, encrypted (RFC 8291). Blocks while handled. */
    static native void pushMessage(String dataDir, String token, byte[] body);

    /**
     * The distributor dropped {@code token}'s endpoint. Blocks. Whether
     * {@code token} was one of this app's subscriptions.
     */
    static native boolean pushUnregistered(String dataDir, String token);

    /** The distributor couldn't register {@code token}. Blocks. */
    static native void pushRegistrationFailed(String dataDir, String token);

    /** Registers the JMAP accounts with the distributor again. Blocks. */
    static native void pushRegister(String dataDir);

    /**
     * What happened to an utterance read aloud ({@link Speech}): its id, the
     * event's kind, and for a word its range in UTF-16 code units.
     */
    static native void speechEvent(long id, int kind, int start, int end);

    /**
     * What a dictation session heard ({@link Dictation}): its id, the
     * event's kind, and its text (or why it failed).
     */
    static native void dictationEvent(long id, int kind, String text);

    /**
     * What a voice note's recording heard ({@link VoiceRecorder}): its id,
     * the first {@code length} bytes of {@code pcm} (16-bit mono,
     * little-endian) at {@code rate} Hz.
     */
    static native void voiceNoteSamples(long id, byte[] pcm, int length, int rate);

    /**
     * A voice note's recording let go of the microphone ({@link
     * VoiceRecorder}): its id and how it ended.
     */
    static native void voiceNoteEvent(long id, int kind);

    /**
     * A request of the phone's apps' bridge ({@link Bridge}), JSON; its
     * answer, JSON. Opens the store at {@code dataDir} where it isn't yet.
     * Blocks.
     */
    static native String bridgeCall(String dataDir, String request);
}

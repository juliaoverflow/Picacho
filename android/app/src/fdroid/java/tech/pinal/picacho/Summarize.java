package tech.pinal.picacho;

import android.content.Context;

/**
 * The F-Droid build's system model for summaries: none. The Play build's
 * (src/play) uses Gemini Nano through Google's ML Kit, which F-Droid
 * doesn't allow; here Picacho summarizes, and helps write
 * (src/manage/compose_assist), with its own model, Qwen3
 * (src/manage/summarize), and Rust never asks for either here.
 */
final class Summarize {
    private Summarize() {}

    /** Gemini Nano is never available: this build has no ML Kit. */
    public static boolean available(Context context) {
        return false;
    }

    /** Answers nothing (Rust reads null as "unsupported"). */
    public static String request(Context context, String json) {
        return null;
    }
}

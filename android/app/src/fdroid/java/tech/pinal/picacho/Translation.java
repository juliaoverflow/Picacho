package tech.pinal.picacho;

import android.content.Context;

/**
 * The F-Droid build's translation on the device: none. The Play build's
 * (src/play) uses Google's ML Kit, which F-Droid doesn't allow; here
 * Picacho translates with its own models or a service with an API key
 * (src/manage/translate).
 */
final class Translation {
    private Translation() {}

    public static boolean available(Context context) {
        return false;
    }

    public static String request(Context context, String json) {
        return null;
    }
}

package tech.pinal.picacho;

import android.app.ActivityManager;
import android.app.UiModeManager;
import android.content.Context;
import android.os.Build;
import android.provider.Settings;
import android.view.accessibility.AccessibilityEvent;
import android.view.accessibility.AccessibilityManager;

/**
 * Announcements for TalkBack and other screen readers, for Rust
 * (src/android.rs, announce; src/display/announce.rs): GPUI's Android
 * platform has no accessibility tree, so notices, sync progress and errors
 * are handed to the system as announcement events instead of live regions.
 * Also whether the system asks for more contrast, for emails'
 * {@code prefers-contrast} (src/display/motion.rs).
 */
final class Accessibility {
    /** The most characters announced; Rust already cuts text shorter. */
    private static final int MAX_CHARS = 1000;

    private Accessibility() {}

    /**
     * The secure setting behind Settings → Accessibility → High contrast
     * text ({@code Settings.Secure.ACCESSIBILITY_HIGH_TEXT_CONTRAST_ENABLED},
     * hidden from the SDK but readable by apps).
     */
    private static final String HIGH_TEXT_CONTRAST = "high_text_contrast_enabled";

    /** {@code text}, cut to {@code MAX_CHARS} without splitting a character. */
    private static String shortened(String text) {
        if (text.length() <= MAX_CHARS) {
            return text;
        }
        int end = MAX_CHARS;
        if (Character.isHighSurrogate(text.charAt(end - 1))) {
            end--;
        }
        return text.substring(0, end);
    }

    /**
     * Says {@code text}, only while a screen reader is on and Picacho is
     * in front (an announcement from the background would interrupt
     * another app). From any thread.
     *
     * <p>Android 16 deprecates announcement events in favor of live regions
     * and pane titles, which need views in the accessibility tree; GPUI draws
     * Picacho into one surface without them, so announcements are the only
     * way TalkBack hears of a notice. They are still delivered.
     */
    @SuppressWarnings("deprecation")
    public static void announce(Context context, String text) {
        if (text == null || text.isEmpty()) {
            return;
        }
        try {
            AccessibilityManager manager = context.getSystemService(AccessibilityManager.class);
            if (manager == null || !manager.isEnabled()) {
                return;
            }
            ActivityManager.RunningAppProcessInfo state =
                    new ActivityManager.RunningAppProcessInfo();
            ActivityManager.getMyMemoryState(state);
            if (state.importance
                    != ActivityManager.RunningAppProcessInfo.IMPORTANCE_FOREGROUND) {
                return;
            }
            AccessibilityEvent event;
            if (Build.VERSION.SDK_INT >= 30) {
                event = new AccessibilityEvent(AccessibilityEvent.TYPE_ANNOUNCEMENT);
            } else {
                event = AccessibilityEvent.obtain(AccessibilityEvent.TYPE_ANNOUNCEMENT);
            }
            event.setPackageName(context.getPackageName());
            event.setClassName(Accessibility.class.getName());
            event.getText().add(shortened(text));
            manager.sendAccessibilityEvent(event);
        } catch (RuntimeException e) {
            // Turned off meanwhile (IllegalStateException), or the service
            // gone: nothing to say it to.
        }
    }

    /**
     * Whether the system asks for more contrast: Settings → Accessibility →
     * Color and motion → Contrast level above standard (Android 14 and
     * later), or High contrast text. From any thread.
     */
    public static boolean moreContrast(Context context) {
        try {
            if (Build.VERSION.SDK_INT >= 34) {
                UiModeManager modes = context.getSystemService(UiModeManager.class);
                // -1 to 1: 0 is standard, 0.5 medium and 1 high.
                if (modes != null && modes.getContrast() > 0f) {
                    return true;
                }
            }
            return Settings.Secure.getInt(
                    context.getContentResolver(), HIGH_TEXT_CONTRAST, 0) == 1;
        } catch (RuntimeException e) {
            // A system that doesn't let apps read the setting
            // (SecurityException): not known, so no preference.
            return false;
        }
    }
}

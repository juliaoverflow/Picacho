package tech.pinal.picacho;

import android.content.Context;
import android.content.RestrictionsManager;
import android.os.Bundle;
import android.os.Parcelable;
import android.util.Log;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * The app restrictions an organization's device management sets
 * (res/xml/app_restrictions.xml), as JSON for manage/policy.rs, which reads
 * it as it reads a computer's policy file.
 */
final class ManagedConfig {
    private static final String TAG = "picacho";
    // The policy's groups are one level deep.
    private static final int MAX_DEPTH = 4;

    private ManagedConfig() {}

    /** Called from Rust as the process first attaches; "" without any. */
    static String read(Context context) {
        try {
            RestrictionsManager manager = context.getSystemService(RestrictionsManager.class);
            if (manager == null) {
                return "";
            }
            Bundle restrictions = manager.getApplicationRestrictions();
            if (restrictions == null || restrictions.isEmpty()) {
                return "";
            }
            return toJson(restrictions, 0).toString();
        } catch (RuntimeException | JSONException e) {
            Log.w(TAG, "the managed configuration couldn't be read", e);
            return "";
        }
    }

    private static JSONObject toJson(Bundle bundle, int depth) throws JSONException {
        JSONObject out = new JSONObject();
        if (depth > MAX_DEPTH) {
            return out;
        }
        for (String key : bundle.keySet()) {
            Object value = value(bundle.get(key), depth);
            if (value != null) {
                out.put(key, value);
            }
        }
        return out;
    }

    private static Object value(Object value, int depth) throws JSONException {
        if (value instanceof Boolean
                || value instanceof Integer
                || value instanceof Long
                || value instanceof String) {
            return value;
        }
        if (value instanceof Bundle) {
            return toJson((Bundle) value, depth + 1);
        }
        if (value instanceof String[]) {
            JSONArray out = new JSONArray();
            for (String s : (String[]) value) {
                out.put(s);
            }
            return out;
        }
        if (value instanceof Parcelable[]) {
            JSONArray out = new JSONArray();
            for (Parcelable p : (Parcelable[]) value) {
                if (p instanceof Bundle) {
                    out.put(toJson((Bundle) p, depth + 1));
                }
            }
            return out;
        }
        return null;
    }
}

package tech.pinal.picacho;

import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.util.Log;

/**
 * Opens DAVx⁵'s login filled in for Picacho's CalDAV/CardDAV server. The
 * password goes as an extra (DAVx⁵'s EXTRA_PASSWORD), never in the address.
 */
final class DavSetup {
    private static final String TAG = "picacho";
    private static final String[] DAVX5 = {"at.bitfire.davdroid", "com.davdroid"};

    private DavSetup() {}

    private static String davx5(Context context) {
        PackageManager pm = context.getPackageManager();
        for (String p : DAVX5) {
            try {
                pm.getPackageInfo(p, 0);
                return p;
            } catch (PackageManager.NameNotFoundException e) {
                // Not this one.
            }
        }
        return null;
    }

    /** Called from Rust: whether DAVx⁵ is installed. */
    static boolean hasDavx5(Context context) {
        return davx5(context) != null;
    }

    /** Called from Rust: opens DAVx⁵'s login, filled in; whether it opened. */
    static boolean openDavx5(Context context, int port, String user, String password) {
        String app = davx5(context);
        if (app == null) {
            return false;
        }
        // caldav:// is DAVx⁵'s own scheme for http://.
        Intent intent = new Intent(Intent.ACTION_VIEW, Uri.parse("caldav://127.0.0.1:" + port + "/dav/"));
        intent.setPackage(app);
        intent.putExtra("username", user);
        intent.putExtra("password", password);
        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        try {
            context.startActivity(intent);
            return true;
        } catch (RuntimeException e) {
            Log.w(TAG, "DAVx5 couldn't be opened", e);
            return false;
        }
    }
}

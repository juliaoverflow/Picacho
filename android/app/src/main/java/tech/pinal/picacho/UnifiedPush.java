package tech.pinal.picacho;

import android.app.BroadcastOptions;
import android.app.PendingIntent;
import android.app.Service;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.content.pm.ResolveInfo;
import android.os.Binder;
import android.os.Build;
import android.os.IBinder;
import java.io.File;
import java.util.List;
import java.util.concurrent.ArrayBlockingQueue;
import java.util.concurrent.RejectedExecutionException;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;

/**
 * Push through a UnifiedPush distributor (unifiedpush.org; ntfy, NextPush,
 * Sunup…), for JMAP accounts' push subscriptions (RFC 8620 §7.2): the
 * distributor gives each account (an "instance", named by its connection
 * token, chosen in Rust) an endpoint, which the account's server POSTs its
 * encrypted pushes to (RFC 8291, decrypted in Rust); the distributor hands
 * them to {@link Receiver}. The protocol is UnifiedPush's Android
 * broadcasts (unifiedpush.org/developers/spec/android), used directly, so
 * no library is needed. Without a distributor installed, nothing happens:
 * the mail service's connection carries changes as before.
 */
final class UnifiedPush {
    private UnifiedPush() {}

    private static final String REGISTER = "org.unifiedpush.android.distributor.REGISTER";
    private static final String UNREGISTER = "org.unifiedpush.android.distributor.UNREGISTER";
    private static final String MESSAGE_ACK = "org.unifiedpush.android.distributor.MESSAGE_ACK";
    private static final String NEW_ENDPOINT = "org.unifiedpush.android.connector.NEW_ENDPOINT";
    private static final String MESSAGE = "org.unifiedpush.android.connector.MESSAGE";
    private static final String UNREGISTERED = "org.unifiedpush.android.connector.UNREGISTERED";
    private static final String REGISTRATION_FAILED =
            "org.unifiedpush.android.connector.REGISTRATION_FAILED";
    private static final String TEMP_UNAVAILABLE =
            "org.unifiedpush.android.connector.TEMP_UNAVAILABLE";
    /** The broadcast the identifying pending intent asks for (the spec's dummy app). */
    private static final String DUMMY_APP = "org.unifiedpush.dummy_app";
    /** Where the distributor in use is kept. */
    private static final String PREFERENCES = "unifiedpush";
    private static final String DISTRIBUTOR = "distributor";

    /**
     * Where the distributor's broadcasts are handled: two threads at most,
     * with a bounded queue, so that a flood of broadcasts (the receiver is
     * exported: any app can send them) can't start a thread each.
     * Broadcasts past the queue are dropped.
     */
    private static final ThreadPoolExecutor WORKERS =
            new ThreadPoolExecutor(
                    2,
                    2,
                    30,
                    TimeUnit.SECONDS,
                    new ArrayBlockingQueue<>(32),
                    r -> new Thread(r, "picacho-push"));

    static {
        WORKERS.allowCoreThreadTimeOut(true);
    }

    private static boolean installed(Context context, String pkg) {
        Intent intent = new Intent(REGISTER);
        intent.setPackage(pkg);
        return !context.getPackageManager().queryBroadcastReceivers(intent, 0).isEmpty();
    }

    /**
     * The distributor's package: the one in use while it is installed,
     * else the first installed (then kept, so every broadcast goes to the
     * same one); null without one.
     */
    static String distributor(Context context) {
        SharedPreferences prefs = context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE);
        String kept = prefs.getString(DISTRIBUTOR, null);
        if (kept != null && installed(context, kept)) {
            return kept;
        }
        PackageManager pm = context.getPackageManager();
        List<ResolveInfo> found = pm.queryBroadcastReceivers(new Intent(REGISTER), 0);
        for (ResolveInfo r : found) {
            String pkg = r.activityInfo == null ? null : r.activityInfo.packageName;
            if (pkg != null && !pkg.equals(context.getPackageName())) {
                prefs.edit().putString(DISTRIBUTOR, pkg).apply();
                return pkg;
            }
        }
        return null;
    }

    /**
     * Whether a distributor is installed. Without one, a self-hosted push
     * relay reaches the app through its own FCM connection instead (Rust's
     * {@code relay_push}).
     */
    static boolean hasDistributor(Context context) {
        return distributor(context) != null;
    }

    /** Uses {@code pkg} as the distributor from now on (an UNREGISTERED's useDistributor). */
    private static void useDistributor(Context context, String pkg) {
        context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)
                .edit()
                .putString(DISTRIBUTOR, pkg)
                .apply();
    }

    /**
     * Sends {@code intent} to the distributor {@code pkg}, saying which app
     * sends it: with a pending intent for the dummy app (how distributors
     * learn it below Android 14), and from Android 14 by sharing this app's
     * identity, as the spec asks.
     */
    private static void send(Context context, String pkg, Intent intent) {
        intent.setPackage(pkg);
        intent.putExtra(
                "pi",
                PendingIntent.getBroadcast(
                        context, 0, new Intent(DUMMY_APP), PendingIntent.FLAG_IMMUTABLE));
        if (Build.VERSION.SDK_INT >= 34) {
            BroadcastOptions options = BroadcastOptions.makeBasic();
            options.setShareIdentityEnabled(true);
            context.sendBroadcast(intent, null, options.toBundle());
        } else {
            context.sendBroadcast(intent);
        }
    }

    /**
     * Asks the distributor for an endpoint for {@code token}, whose pushes
     * are signed with {@code vapid} (RFC 8292) when not null. Called from
     * Rust (src/android.rs).
     */
    static void register(Context context, String token, String vapid) {
        String pkg = distributor(context);
        if (pkg == null) {
            return;
        }
        Intent intent = new Intent(REGISTER);
        intent.putExtra("token", token);
        // Distributors of the spec's first versions want the package too.
        intent.putExtra("application", context.getPackageName());
        intent.putExtra("message", "Picacho");
        if (vapid != null) {
            intent.putExtra("vapid", vapid);
        }
        send(context, pkg, intent);
    }

    /** Gives up {@code token}'s endpoint. Called from Rust. */
    static void unregister(Context context, String token) {
        String pkg = distributor(context);
        if (pkg == null) {
            return;
        }
        Intent intent = new Intent(UNREGISTER);
        intent.putExtra("token", token);
        intent.putExtra("application", context.getPackageName());
        send(context, pkg, intent);
    }

    /** Acknowledges the message {@code id} (a push, or a new endpoint). */
    private static void acknowledge(Context context, String token, String id) {
        String pkg = distributor(context);
        if (id == null || pkg == null) {
            return;
        }
        Intent ack = new Intent(MESSAGE_ACK);
        ack.putExtra("token", token);
        ack.putExtra("id", id);
        send(context, pkg, ack);
    }

    private static String dataDir(Context context) {
        return new File(context.getFilesDir(), "picacho").getPath();
    }

    private static boolean handled(String action) {
        switch (action) {
            case NEW_ENDPOINT:
            case MESSAGE:
            case UNREGISTERED:
            case REGISTRATION_FAILED:
                return true;
            default:
                return false;
        }
    }

    /**
     * Whether the broadcast may come from the distributor in use. The
     * receiver is exported, so any app can send to it: from Android 14 the
     * sender's package is known when it shares its identity (as the spec
     * asks distributors to), and one that isn't the distributor in use is
     * refused. Otherwise (older Android, or a sender that doesn't say) only
     * the token, a secret between this app and its distributor, vouches.
     */
    private static boolean fromDistributor(BroadcastReceiver receiver, Context context) {
        if (Build.VERSION.SDK_INT < 34) {
            return true;
        }
        String sender = receiver.getSentFromPackage();
        if (sender == null) {
            return true;
        }
        String pkg = distributor(context);
        return pkg != null && pkg.equals(sender);
    }

    /** The distributor's broadcasts: endpoints, messages, and endings. */
    public static final class Receiver extends BroadcastReceiver {
        @Override
        public void onReceive(Context context, Intent intent) {
            if (intent == null) {
                return;
            }
            String action = intent.getAction();
            String token;
            try {
                // The first extra read unparcels them all: any app can send
                // one this app has no class for, which throws.
                token = intent.getStringExtra("token");
            } catch (RuntimeException e) {
                return;
            }
            if (action == null || token == null || !handled(action)) {
                return;
            }
            final Context app = context.getApplicationContext();
            if (!fromDistributor(this, app)) {
                return;
            }
            Native.attach(app);
            final String dir = dataDir(context);
            final PendingResult pending = goAsync();
            Runnable work = () -> {
                try {
                    switch (action) {
                        case NEW_ENDPOINT: {
                            String endpoint = intent.getStringExtra("endpoint");
                            // Acknowledged at once: a distributor may drop an
                            // endpoint not acknowledged within 30 seconds.
                            acknowledge(app, token, intent.getStringExtra("id"));
                            if (endpoint != null) {
                                Native.pushEndpoint(dir, token, endpoint);
                            }
                            break;
                        }
                        case MESSAGE: {
                            byte[] bytes = intent.getByteArrayExtra("bytesMessage");
                            if (bytes == null) {
                                // The spec's first versions sent text.
                                String text = intent.getStringExtra("message");
                                bytes = text == null ? null : text.getBytes("ISO-8859-1");
                            }
                            acknowledge(app, token, intent.getStringExtra("id"));
                            if (bytes != null) {
                                Native.pushMessage(dir, token, bytes);
                            }
                            break;
                        }
                        case UNREGISTERED: {
                            // Moved to another distributor: registered there,
                            // but only when the token was one of this app's
                            // subscriptions (which only the distributor in
                            // use knows): anyone else's UNREGISTERED would
                            // otherwise make their app the distributor and
                            // hand it every account's token.
                            boolean known = Native.pushUnregistered(dir, token);
                            String next = intent.getStringExtra("useDistributor");
                            if (known
                                    && next != null
                                    && !next.equals(app.getPackageName())
                                    && installed(app, next)) {
                                useDistributor(app, next);
                                Native.pushRegister(dir);
                            }
                            break;
                        }
                        case REGISTRATION_FAILED:
                            Native.pushRegistrationFailed(dir, token);
                            break;
                        case TEMP_UNAVAILABLE:
                            // The distributor sends a new endpoint once its
                            // server is back; the mail service's own checks
                            // carry changes meanwhile.
                            break;
                        default:
                            break;
                    }
                } catch (Exception e) {
                    // Nothing to tell: the mail service's own checks go on.
                } finally {
                    pending.finish();
                }
            };
            try {
                WORKERS.execute(work);
            } catch (RejectedExecutionException e) {
                // Too many waiting: dropped (the mail service's checks go on).
                pending.finish();
            }
        }
    }

    /**
     * The service a distributor may bind to for a few seconds when it
     * delivers a message, raising this app to the foreground's importance
     * (the spec's RAISE_TO_FOREGROUND); it does nothing itself.
     */
    public static final class RaiseService extends Service {
        private final IBinder binder = new Binder();

        @Override
        public IBinder onBind(Intent intent) {
            return binder;
        }
    }
}

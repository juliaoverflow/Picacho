package tech.pinal.picacho;

import android.Manifest;
import android.accounts.Account;
import android.accounts.AccountManager;
import android.content.ContentProviderClient;
import android.content.ContentResolver;
import android.content.Context;
import android.content.SyncResult;
import android.content.pm.PackageManager;
import android.os.Bundle;
import android.util.Log;
import java.io.File;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * The phone's own apps, both ways (Settings → Connected Apps, off by
 * default): Picacho's calendars in the system's Calendar, its address books
 * in Contacts, its task lists in OpenTasks, Tasks.org or jtx Board, its
 * notebooks in jtx Board. One account per Picacho source (this app's account
 * type, {@link BridgeAuthenticator}), one sync adapter per provider
 * ({@link BridgeSyncAdapter}), one row per item.
 *
 * <p>What to show and each item's fields come from Rust ({@code
 * Native.bridgeCall}, manage/android_bridge.rs), which also takes what the
 * phone's apps changed: rows marked dirty or deleted are handed back first,
 * then the rows are brought to what Picacho has, by each item's name and
 * ETag. A row changed on the phone over a version Picacho no longer has
 * keeps Picacho's, and the phone's change becomes an item of its own.
 */
final class Bridge {
    static final String TAG = "picacho-bridge";
    static final String CALENDAR = "com.android.calendar";
    static final String CONTACTS = "com.android.contacts";
    static final String OPEN_TASKS = "org.dmfs.tasks";
    static final String TASKS_ORG = "org.tasks.opentasks";
    static final String JTX = "at.techbee.jtx.provider";
    /** The permission request's code, answered in PicachoActivity. */
    static final int PERMISSION_REQUEST = 4207;

    private static final ExecutorService WORK = Executors.newSingleThreadExecutor();

    private Bridge() {}

    /** A failure Rust said. */
    static final class Failure extends Exception {
        Failure(String message) {
            super(message);
        }
    }

    static String accountType(Context context) {
        return context.getString(R.string.bridge_account_type);
    }

    private static String dataDir(Context context) {
        return new File(context.getFilesDir(), "picacho").getPath();
    }

    /** Asks Rust; its answer, or a {@link Failure} for an error it said. */
    static JSONObject call(Context context, JSONObject request) throws JSONException, Failure {
        String answer = Native.bridgeCall(dataDir(context), request.toString());
        JSONObject out = new JSONObject(answer == null ? "{}" : answer);
        if (out.has("error")) {
            throw new Failure(out.optString("error"));
        }
        return out;
    }

    /** The provider's authority a target names (Rust's {@code Target::name}). */
    static String authority(String target) {
        switch (target) {
            case "calendar":
                return CALENDAR;
            case "contacts":
                return CONTACTS;
            case "open_tasks":
                return OPEN_TASKS;
            case "tasks_org":
                return TASKS_ORG;
            case "jtx":
                return JTX;
            default:
                return null;
        }
    }

    static String[] permissions(String authority) {
        switch (authority) {
            case CALENDAR:
                return new String[] {
                    Manifest.permission.READ_CALENDAR, Manifest.permission.WRITE_CALENDAR
                };
            case CONTACTS:
                return new String[] {
                    Manifest.permission.READ_CONTACTS, Manifest.permission.WRITE_CONTACTS
                };
            case OPEN_TASKS:
                return new String[] {
                    "org.dmfs.permission.READ_TASKS", "org.dmfs.permission.WRITE_TASKS"
                };
            case TASKS_ORG:
                return new String[] {
                    "org.tasks.permission.READ_TASKS", "org.tasks.permission.WRITE_TASKS"
                };
            case JTX:
                return new String[] {
                    "at.techbee.jtx.permission.READ", "at.techbee.jtx.permission.WRITE"
                };
            default:
                return new String[0];
        }
    }

    private static final String[] AUTHORITIES = {CALENDAR, CONTACTS, OPEN_TASKS, TASKS_ORG, JTX};

    /** The task and note apps installed, comma-separated (Rust's target names). */
    static String installed(Context context) {
        PackageManager pm = context.getPackageManager();
        StringBuilder out = new StringBuilder();
        String[][] apps = {{OPEN_TASKS, "open_tasks"}, {TASKS_ORG, "tasks_org"}, {JTX, "jtx"}};
        for (String[] app : apps) {
            if (pm.resolveContentProvider(app[0], 0) != null) {
                if (out.length() > 0) {
                    out.append(',');
                }
                out.append(app[1]);
            }
        }
        return out.toString();
    }

    /** Called from Rust when the bridge's settings or Picacho's items changed. */
    static void changed(Context context) {
        final Context app = context.getApplicationContext();
        WORK.execute(
                () -> {
                    try {
                        apply(app);
                    } catch (Exception e) {
                        Log.w(TAG, "the phone's apps weren't brought up to date", e);
                    }
                });
    }

    /** The permission prompt's answer, from PicachoActivity: apply again. */
    static void permissionResult(Context context) {
        changed(context);
    }

    /**
     * Makes the accounts the plan names (and removes the others, which takes
     * their rows), asks for the permissions the providers need, and asks for
     * a sync of each.
     */
    static synchronized void apply(Context context) throws Exception {
        JSONObject plan = call(context, new JSONObject().put("op", "plan"));
        AccountManager accounts = AccountManager.get(context);
        PackageManager pm = context.getPackageManager();
        String type = accountType(context);
        Map<String, Set<String>> wanted = new HashMap<>();
        Set<String> missing = new HashSet<>();
        JSONArray planned = plan.optJSONArray("accounts");
        for (int i = 0; planned != null && i < planned.length(); i++) {
            JSONObject a = planned.getJSONObject(i);
            Set<String> authorities = new HashSet<>();
            JSONArray collections = a.getJSONArray("collections");
            for (int j = 0; j < collections.length(); j++) {
                String authority = authority(collections.getJSONObject(j).optString("target"));
                // An app chosen and uninstalled since: nothing to sync with
                // (Android would fail each sync) until it's back and this
                // runs again: at the next start, or the next change.
                if (authority == null || pm.resolveContentProvider(authority, 0) == null) {
                    continue;
                }
                authorities.add(authority);
                for (String p : permissions(authority)) {
                    if (context.checkSelfPermission(p) != PackageManager.PERMISSION_GRANTED) {
                        missing.add(p);
                    }
                }
            }
            wanted.put(a.getString("name"), authorities);
        }
        for (Account existing : accounts.getAccountsByType(type)) {
            if (!wanted.containsKey(existing.name)) {
                // jtx Board and OpenTasks keep rows of accounts gone: taken first.
                forget(context, existing);
                accounts.removeAccountExplicitly(existing);
            }
        }
        if (!missing.isEmpty()) {
            PicachoActivity activity = PicachoActivity.current();
            if (activity != null) {
                String[] asked = missing.toArray(new String[0]);
                activity.runOnUiThread(() -> activity.requestPermissions(asked, PERMISSION_REQUEST));
            }
        }
        for (Map.Entry<String, Set<String>> entry : wanted.entrySet()) {
            Account account = new Account(entry.getKey(), type);
            accounts.addAccountExplicitly(account, null, null);
            for (String authority : AUTHORITIES) {
                boolean used = entry.getValue().contains(authority);
                ContentResolver.setIsSyncable(account, authority, used ? 1 : 0);
                if (!used) {
                    continue;
                }
                ContentResolver.setSyncAutomatically(account, authority, true);
                ContentResolver.addPeriodicSync(account, authority, new Bundle(), 60 * 60);
                Bundle now = new Bundle();
                now.putBoolean(ContentResolver.SYNC_EXTRAS_MANUAL, true);
                now.putBoolean(ContentResolver.SYNC_EXTRAS_EXPEDITED, true);
                ContentResolver.requestSync(account, authority, now);
            }
        }
    }

    /** Removes what account {@code account} put in the task and note apps. */
    private static void forget(Context context, Account account) {
        for (String authority : new String[] {OPEN_TASKS, TASKS_ORG, JTX}) {
            try (ContentProviderClient client =
                    context.getContentResolver().acquireContentProviderClient(authority)) {
                if (client != null) {
                    store(authority, client).prune(account, new HashSet<>());
                }
            } catch (Exception e) {
                Log.w(TAG, "an account's lists weren't removed from " + authority, e);
            }
        }
    }

    /** The rows of a provider. */
    static RowStore store(String authority, ContentProviderClient client) {
        switch (authority) {
            case CALENDAR:
                return new BridgeCalendars(client);
            case CONTACTS:
                return new BridgeContacts(client);
            case JTX:
                return new BridgeJtx(client);
            default:
                return new BridgeTasks(client, authority);
        }
    }

    /** One sync of {@code account}'s collections in {@code authority}'s provider. */
    static void sync(
            Context context,
            Account account,
            String authority,
            ContentProviderClient client,
            SyncResult result) {
        try {
            JSONObject plan = call(context, new JSONObject().put("op", "plan"));
            List<JSONObject> mine = new ArrayList<>();
            JSONArray planned = plan.optJSONArray("accounts");
            for (int i = 0; planned != null && i < planned.length(); i++) {
                JSONObject a = planned.getJSONObject(i);
                if (!a.getString("name").equals(account.name)) {
                    continue;
                }
                JSONArray collections = a.getJSONArray("collections");
                for (int j = 0; j < collections.length(); j++) {
                    JSONObject c = collections.getJSONObject(j);
                    if (authority.equals(authority(c.optString("target")))) {
                        mine.add(c);
                    }
                }
            }
            RowStore store = store(authority, client);
            Set<String> ids = new HashSet<>();
            for (JSONObject c : mine) {
                ids.add(c.getString("id"));
            }
            store.prune(account, ids);
            for (int i = 0; i < mine.size(); i++) {
                JSONObject c = mine.get(i);
                RowStore.Place place = new RowStore.Place();
                place.account = account;
                place.collection = c.getString("id");
                place.first = i == 0;
                place.container = store.container(account, c);
                syncCollection(context, store, place, result);
            }
        } catch (SecurityException e) {
            // A permission not (yet) granted: asked for when applied.
            result.stats.numAuthExceptions++;
            Log.w(TAG, "no permission for " + authority, e);
        } catch (Exception e) {
            result.stats.numIoExceptions++;
            Log.w(TAG, "the phone's " + authority + " wasn't synced", e);
        }
    }

    /** Hands back what the phone changed, then brings the rows to Picacho's. */
    private static void syncCollection(
            Context context, RowStore store, RowStore.Place place, SyncResult result)
            throws Exception {
        for (RowStore.Row row : store.rows(place)) {
            if (!row.dirty && !row.deleted) {
                continue;
            }
            try {
                if (row.deleted) {
                    if (row.name != null) {
                        call(
                                context,
                                new JSONObject()
                                        .put("op", "delete")
                                        .put("collection", place.collection)
                                        .put("name", row.name)
                                        .put("etag", row.etag == null ? "" : row.etag));
                    }
                    store.delete(place, row.id);
                    result.stats.numDeletes++;
                    continue;
                }
                JSONObject put =
                        new JSONObject()
                                .put("op", "put")
                                .put("collection", place.collection)
                                .put("fields", store.fields(place, row.id));
                if (row.name != null) {
                    put.put("name", row.name).put("etag", row.etag == null ? "" : row.etag);
                }
                JSONObject saved = call(context, put);
                if (saved.optBoolean("conflict")) {
                    // Picacho's version comes back in its place below; the
                    // phone's is an item of its own, added with the rest.
                    store.clean(place, row.id, row.name, "");
                } else {
                    store.clean(place, row.id, saved.getString("name"), saved.getString("etag"));
                }
                result.stats.numUpdates++;
            } catch (Failure e) {
                // Refused (read-only, out of bounds): left for the next try.
                Log.w(TAG, "a change on the phone wasn't taken: " + e.getMessage());
                result.stats.numSkippedEntries++;
            }
        }
        JSONObject listed =
                call(
                        context,
                        new JSONObject().put("op", "items").put("collection", place.collection));
        JSONArray items = listed.getJSONArray("items");
        Map<String, JSONObject> byName = new HashMap<>();
        for (int i = 0; i < items.length(); i++) {
            JSONObject item = items.getJSONObject(i);
            byName.put(item.getString("name"), item);
        }
        Set<String> have = new HashSet<>();
        for (RowStore.Row row : store.rows(place)) {
            if (row.dirty || row.deleted || row.name == null) {
                continue;
            }
            JSONObject item = byName.get(row.name);
            if (item == null) {
                store.delete(place, row.id);
                result.stats.numDeletes++;
            } else {
                have.add(row.name);
                String etag = item.getString("etag");
                if (!etag.equals(row.etag)) {
                    store.update(place, row.id, row.name, etag, item.getJSONObject("fields"));
                    result.stats.numUpdates++;
                }
            }
        }
        for (Map.Entry<String, JSONObject> entry : byName.entrySet()) {
            if (have.contains(entry.getKey())) {
                continue;
            }
            JSONObject item = entry.getValue();
            store.insert(
                    place, entry.getKey(), item.getString("etag"), item.getJSONObject("fields"));
            result.stats.numInserts++;
        }
    }
}

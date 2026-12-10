package tech.pinal.picacho;

import android.accounts.Account;
import android.content.ContentProviderClient;
import android.content.ContentValues;
import android.database.Cursor;
import android.net.Uri;
import java.util.ArrayList;
import java.util.List;
import java.util.Set;
import java.util.TimeZone;
import org.json.JSONObject;

/**
 * Picacho's task lists in OpenTasks ({@code org.dmfs.tasks}) or Tasks.org
 * ({@code org.tasks.opentasks}), both of OpenTasks' contract: a list per
 * collection ({@code _sync_id} its id), a task per item ({@code _sync_id}
 * its name, {@code sync1} its ETag).
 */
final class BridgeTasks implements RowStore {
    private static final int DEFAULT_COLOR = 0xff3f7bd6;
    private final ContentProviderClient client;
    private final Uri lists;
    private final Uri tasks;

    BridgeTasks(ContentProviderClient client, String authority) {
        this.client = client;
        this.lists = Uri.parse("content://" + authority + "/tasklists");
        this.tasks = Uri.parse("content://" + authority + "/tasks");
    }

    @Override
    public void prune(Account account, Set<String> ids) throws Exception {
        Uri uri = RowStore.asSyncAdapter(lists, account);
        try (Cursor c =
                client.query(
                        uri,
                        new String[] {"_id", "_sync_id"},
                        "account_name=? AND account_type=?",
                        new String[] {account.name, account.type},
                        null)) {
            while (c != null && c.moveToNext()) {
                if (!ids.contains(c.getString(1))) {
                    String[] list = {c.getString(0)};
                    client.delete(RowStore.asSyncAdapter(tasks, account), "list_id=?", list);
                    client.delete(uri, "_id=?", list);
                }
            }
        }
    }

    @Override
    public long container(Account account, JSONObject c) throws Exception {
        Uri uri = RowStore.asSyncAdapter(lists, account);
        ContentValues v = new ContentValues();
        v.put("list_name", c.optString("name"));
        v.put("list_color", RowStore.color(c.optString("color"), DEFAULT_COLOR));
        v.put("visible", 1);
        v.put("sync_enabled", 1);
        v.put("list_owner", account.name);
        try (Cursor found =
                client.query(
                        uri,
                        new String[] {"_id"},
                        "account_name=? AND account_type=? AND _sync_id=?",
                        new String[] {account.name, account.type, c.getString("id")},
                        null)) {
            if (found != null && found.moveToFirst()) {
                long id = found.getLong(0);
                client.update(uri, v, "_id=?", new String[] {String.valueOf(id)});
                return id;
            }
        }
        v.put("account_name", account.name);
        v.put("account_type", account.type);
        v.put("_sync_id", c.getString("id"));
        return Long.parseLong(client.insert(uri, v).getLastPathSegment());
    }

    private Uri tasks(Account account) {
        return RowStore.asSyncAdapter(tasks, account);
    }

    @Override
    public List<Row> rows(Place place) throws Exception {
        List<Row> out = new ArrayList<>();
        try (Cursor c =
                client.query(
                        tasks(place.account),
                        new String[] {"_id", "_sync_id", "sync1", "_dirty", "_deleted"},
                        "list_id=? AND original_instance_id IS NULL",
                        new String[] {String.valueOf(place.container)},
                        null)) {
            while (c != null && c.moveToNext()) {
                Row r = new Row();
                r.id = c.getLong(0);
                r.name = c.getString(1);
                r.etag = c.getString(2);
                r.dirty = c.getInt(3) != 0;
                r.deleted = c.getInt(4) != 0;
                out.add(r);
            }
        }
        return out;
    }

    @Override
    public JSONObject fields(Place place, long id) throws Exception {
        try (Cursor c =
                client.query(
                        tasks(place.account),
                        new String[] {
                            "title",
                            "description",
                            "location",
                            "url",
                            "due",
                            "is_allday",
                            "tz",
                            "priority",
                            "status",
                            "completed",
                            "rrule"
                        },
                        "_id=?",
                        new String[] {String.valueOf(id)},
                        null)) {
            if (c == null || !c.moveToFirst()) {
                throw new IllegalStateException("task " + id + " is gone");
            }
            JSONObject f = new JSONObject();
            f.put("title", c.isNull(0) ? "" : c.getString(0));
            f.put("description", c.isNull(1) ? "" : c.getString(1));
            f.put("location", c.isNull(2) ? "" : c.getString(2));
            f.put("url", c.isNull(3) ? "" : c.getString(3));
            f.put("due", c.isNull(4) ? JSONObject.NULL : c.getLong(4));
            f.put("allDay", !c.isNull(5) && c.getInt(5) != 0);
            f.put("tz", c.isNull(6) ? "" : c.getString(6));
            f.put("priority", c.isNull(7) ? 0 : c.getInt(7));
            f.put("status", c.isNull(8) ? 0 : c.getInt(8));
            f.put("completed", c.isNull(9) ? JSONObject.NULL : c.getLong(9));
            f.put("rrule", c.isNull(10) ? "" : c.getString(10));
            return f;
        }
    }

    private ContentValues values(Place place, String name, String etag, JSONObject f) {
        ContentValues v = new ContentValues();
        v.put("list_id", place.container);
        v.put("_sync_id", name);
        v.put("sync1", etag);
        v.put("title", f.optString("title"));
        v.put("description", f.optString("description"));
        v.put("location", f.optString("location"));
        v.put("url", f.optString("url").isEmpty() ? null : f.optString("url"));
        Long due = RowStore.millis(f, "due");
        boolean allDay = f.optBoolean("allDay");
        v.put("due", due);
        v.put("is_allday", due == null ? null : allDay ? 1 : 0);
        String tz = f.optString("tz");
        v.put(
                "tz",
                due == null || allDay ? null : tz.isEmpty() ? TimeZone.getDefault().getID() : tz);
        int priority = f.optInt("priority");
        v.put("priority", priority);
        v.put("status", f.optInt("status"));
        v.put("completed", RowStore.millis(f, "completed"));
        String rrule = f.optString("rrule");
        v.put("rrule", rrule.isEmpty() ? null : rrule);
        v.put("_dirty", 0);
        return v;
    }

    @Override
    public void insert(Place place, String name, String etag, JSONObject fields) throws Exception {
        client.insert(tasks(place.account), values(place, name, etag, fields));
    }

    @Override
    public void update(Place place, long id, String name, String etag, JSONObject fields)
            throws Exception {
        client.update(
                tasks(place.account),
                values(place, name, etag, fields),
                "_id=?",
                new String[] {String.valueOf(id)});
    }

    @Override
    public void delete(Place place, long id) throws Exception {
        client.delete(tasks(place.account), "_id=?", new String[] {String.valueOf(id)});
    }

    @Override
    public void clean(Place place, long id, String name, String etag) throws Exception {
        ContentValues v = new ContentValues();
        v.put("_sync_id", name);
        v.put("sync1", etag);
        v.put("_dirty", 0);
        client.update(tasks(place.account), v, "_id=?", new String[] {String.valueOf(id)});
    }
}

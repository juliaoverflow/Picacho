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
import org.json.JSONArray;
import org.json.JSONObject;

/**
 * Picacho's task lists and notebooks in jtx Board ({@code
 * at.techbee.jtx.provider}): a collection per Picacho collection ({@code url}
 * its id), an iCalendar object per item ({@code filename} its name, {@code
 * etag} its ETag), a note's tags as jtx's categories.
 */
final class BridgeJtx implements RowStore {
    private static final String AUTHORITY = "content://at.techbee.jtx.provider/";
    private static final Uri COLLECTIONS = Uri.parse(AUTHORITY + "collection");
    private static final Uri OBJECTS = Uri.parse(AUTHORITY + "icalobject");
    private static final Uri CATEGORIES = Uri.parse(AUTHORITY + "category");
    /** jtx's time zone for a date without a time. */
    private static final String ALL_DAY = "ALLDAY";
    private static final int DEFAULT_COLOR = 0xff3f7bd6;
    private final ContentProviderClient client;
    /** Whether the collection being synced holds notes (VJOURNAL). */
    private boolean notes;

    BridgeJtx(ContentProviderClient client) {
        this.client = client;
    }

    @Override
    public void prune(Account account, Set<String> ids) throws Exception {
        Uri uri = RowStore.asSyncAdapter(COLLECTIONS, account);
        try (Cursor c =
                client.query(
                        uri,
                        new String[] {"_id", "url"},
                        "accountname=? AND accounttype=?",
                        new String[] {account.name, account.type},
                        null)) {
            while (c != null && c.moveToNext()) {
                if (!ids.contains(c.getString(1))) {
                    client.delete(uri, "_id=?", new String[] {c.getString(0)});
                }
            }
        }
    }

    @Override
    public long container(Account account, JSONObject c) throws Exception {
        notes = "notes".equals(c.optString("holds"));
        Uri uri = RowStore.asSyncAdapter(COLLECTIONS, account);
        ContentValues v = new ContentValues();
        v.put("displayname", c.optString("name"));
        v.put("color", RowStore.color(c.optString("color"), DEFAULT_COLOR));
        v.put("supportsVEVENT", 0);
        v.put("supportsVTODO", notes ? 0 : 1);
        v.put("supportsVJOURNAL", notes ? 1 : 0);
        v.put("readonly", c.optBoolean("writable") ? 0 : 1);
        try (Cursor found =
                client.query(
                        uri,
                        new String[] {"_id"},
                        "accountname=? AND accounttype=? AND url=?",
                        new String[] {account.name, account.type, c.getString("id")},
                        null)) {
            if (found != null && found.moveToFirst()) {
                long id = found.getLong(0);
                client.update(uri, v, "_id=?", new String[] {String.valueOf(id)});
                return id;
            }
        }
        v.put("accountname", account.name);
        v.put("accounttype", account.type);
        v.put("url", c.getString("id"));
        return Long.parseLong(client.insert(uri, v).getLastPathSegment());
    }

    private static Uri objects(Account account) {
        return RowStore.asSyncAdapter(OBJECTS, account);
    }

    @Override
    public List<Row> rows(Place place) throws Exception {
        List<Row> out = new ArrayList<>();
        try (Cursor c =
                client.query(
                        objects(place.account),
                        new String[] {"_id", "filename", "etag", "dirty", "deleted"},
                        "collectionId=? AND recurid IS NULL",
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
        JSONObject f = new JSONObject();
        try (Cursor c =
                client.query(
                        objects(place.account),
                        new String[] {
                            "summary",
                            "description",
                            "location",
                            "url",
                            "dtstart",
                            "dtstarttimezone",
                            "due",
                            "duetimezone",
                            "priority",
                            "status",
                            "completed",
                            "rrule"
                        },
                        "_id=?",
                        new String[] {String.valueOf(id)},
                        null)) {
            if (c == null || !c.moveToFirst()) {
                throw new IllegalStateException("jtx object " + id + " is gone");
            }
            String summary = c.isNull(0) ? "" : c.getString(0);
            String description = c.isNull(1) ? "" : c.getString(1);
            String url = c.isNull(3) ? "" : c.getString(3);
            if (notes) {
                f.put("summary", summary);
                f.put("description", description);
                f.put("url", url);
                f.put("dtstart", c.isNull(4) ? JSONObject.NULL : c.getLong(4));
            } else {
                f.put("title", summary);
                f.put("description", description);
                f.put("location", c.isNull(2) ? "" : c.getString(2));
                f.put("url", url);
                f.put("due", c.isNull(6) ? JSONObject.NULL : c.getLong(6));
                String tz = c.isNull(7) ? "" : c.getString(7);
                f.put("allDay", ALL_DAY.equals(tz));
                f.put("tz", ALL_DAY.equals(tz) ? "UTC" : tz);
                f.put("priority", c.isNull(8) ? 0 : c.getInt(8));
                String status = c.isNull(9) ? "" : c.getString(9);
                f.put(
                        "status",
                        "COMPLETED".equals(status)
                                ? 2
                                : "IN-PROCESS".equals(status)
                                        ? 1
                                        : "CANCELLED".equals(status) ? 3 : 0);
                f.put("completed", c.isNull(10) ? JSONObject.NULL : c.getLong(10));
                f.put("rrule", c.isNull(11) ? "" : c.getString(11));
            }
        }
        JSONArray categories = new JSONArray();
        try (Cursor c =
                client.query(
                        RowStore.asSyncAdapter(CATEGORIES, place.account),
                        new String[] {"text"},
                        "icalObjectId=?",
                        new String[] {String.valueOf(id)},
                        null)) {
            while (c != null && c.moveToNext()) {
                if (!c.isNull(0)) {
                    categories.put(c.getString(0));
                }
            }
        }
        f.put("categories", categories);
        return f;
    }

    /**
     * The row's columns. A notebook's item is a journal entry where {@code journal} says so
     * (Picacho's is: about a day of its own) and a note otherwise, without a date; null keeps
     * the module an existing row has, as jtx Board lets one be turned into the other.
     */
    private ContentValues values(
            Place place, String name, String etag, JSONObject f, Boolean journal) {
        ContentValues v = new ContentValues();
        v.put("collectionId", place.container);
        v.put("filename", name);
        v.put("etag", etag);
        v.put("dirty", 0);
        v.put("description", f.optString("description"));
        v.put("url", f.optString("url").isEmpty() ? null : f.optString("url"));
        if (notes) {
            Long start = RowStore.millis(f, "dtstart");
            boolean dated = journal != null ? journal : f.optBoolean("journal", start != null);
            if (!dated) {
                start = null;
            }
            v.put("component", "VJOURNAL");
            if (journal == null) {
                v.put("module", dated ? "JOURNAL" : "NOTE");
            }
            v.put("summary", f.optString("summary"));
            v.put("dtstart", start);
            v.put("dtstarttimezone", start == null ? null : ALL_DAY);
            v.put("status", "FINAL");
        } else {
            Long due = RowStore.millis(f, "due");
            boolean allDay = f.optBoolean("allDay");
            String tz = f.optString("tz");
            v.put("component", "VTODO");
            v.put("module", "TODO");
            v.put("summary", f.optString("title"));
            v.put("location", f.optString("location"));
            v.put("due", due);
            v.put(
                    "duetimezone",
                    due == null
                            ? null
                            : allDay ? ALL_DAY : tz.isEmpty() ? TimeZone.getDefault().getID() : tz);
            v.put("priority", f.optInt("priority"));
            int status = f.optInt("status");
            v.put(
                    "status",
                    status == 2
                            ? "COMPLETED"
                            : status == 1 ? "IN-PROCESS" : status == 3 ? "CANCELLED" : "NEEDS-ACTION");
            v.put("percent", status == 2 ? 100 : null);
            v.put("completed", RowStore.millis(f, "completed"));
            String rrule = f.optString("rrule");
            v.put("rrule", rrule.isEmpty() ? null : rrule);
        }
        return v;
    }

    private void categories(Place place, long id, JSONObject f) throws Exception {
        Uri uri = RowStore.asSyncAdapter(CATEGORIES, place.account);
        client.delete(uri, "icalObjectId=?", new String[] {String.valueOf(id)});
        JSONArray categories = f.optJSONArray("categories");
        for (int i = 0; categories != null && i < categories.length(); i++) {
            ContentValues v = new ContentValues();
            v.put("icalObjectId", id);
            v.put("text", categories.getString(i));
            client.insert(uri, v);
        }
    }

    @Override
    public void insert(Place place, String name, String etag, JSONObject fields) throws Exception {
        ContentValues v = values(place, name, etag, fields, null);
        v.put("uid", name.endsWith(".ics") ? name.substring(0, name.length() - 4) : name);
        long id = Long.parseLong(client.insert(objects(place.account), v).getLastPathSegment());
        categories(place, id, fields);
    }

    @Override
    public void update(Place place, long id, String name, String etag, JSONObject fields)
            throws Exception {
        client.update(
                objects(place.account),
                values(place, name, etag, fields, notes ? isJournal(place, id) : null),
                "_id=?",
                new String[] {String.valueOf(id)});
        categories(place, id, fields);
    }

    /** Whether row {@code id} is a journal entry in jtx Board (else a note). */
    private boolean isJournal(Place place, long id) throws Exception {
        try (Cursor c =
                client.query(
                        objects(place.account),
                        new String[] {"module"},
                        "_id=?",
                        new String[] {String.valueOf(id)},
                        null)) {
            return c != null && c.moveToFirst() && "JOURNAL".equals(c.getString(0));
        }
    }

    @Override
    public void delete(Place place, long id) throws Exception {
        client.delete(objects(place.account), "_id=?", new String[] {String.valueOf(id)});
    }

    @Override
    public void clean(Place place, long id, String name, String etag) throws Exception {
        ContentValues v = new ContentValues();
        v.put("filename", name);
        v.put("etag", etag);
        v.put("dirty", 0);
        client.update(objects(place.account), v, "_id=?", new String[] {String.valueOf(id)});
    }
}

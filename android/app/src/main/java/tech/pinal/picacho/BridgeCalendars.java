package tech.pinal.picacho;

import android.accounts.Account;
import android.content.ContentProviderClient;
import android.content.ContentValues;
import android.database.Cursor;
import android.net.Uri;
import android.provider.CalendarContract.Attendees;
import android.provider.CalendarContract.Calendars;
import android.provider.CalendarContract.Events;
import android.provider.CalendarContract.Reminders;
import java.text.ParseException;
import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.TimeZone;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * Picacho's calendars in the system's (CalendarContract): a calendar per
 * collection ({@code _SYNC_ID} its id), an event per item ({@code _SYNC_ID}
 * its name, {@code SYNC_DATA1} its ETag), its changed and cancelled
 * occurrences as the provider keeps them (rows with {@code ORIGINAL_ID}),
 * its reminders, and its guests to show.
 */
final class BridgeCalendars implements RowStore {
    private static final int DEFAULT_COLOR = 0xff3f7bd6;
    private final ContentProviderClient client;

    BridgeCalendars(ContentProviderClient client) {
        this.client = client;
    }

    @Override
    public void prune(Account account, Set<String> ids) throws Exception {
        Uri uri = RowStore.asSyncAdapter(Calendars.CONTENT_URI, account);
        try (Cursor c =
                client.query(
                        uri,
                        new String[] {Calendars._ID, Calendars._SYNC_ID},
                        Calendars.ACCOUNT_NAME + "=? AND " + Calendars.ACCOUNT_TYPE + "=?",
                        new String[] {account.name, account.type},
                        null)) {
            while (c != null && c.moveToNext()) {
                if (!ids.contains(c.getString(1))) {
                    client.delete(
                            RowStore.asSyncAdapter(
                                    Uri.withAppendedPath(Calendars.CONTENT_URI, c.getString(0)),
                                    account),
                            null,
                            null);
                }
            }
        }
    }

    @Override
    public long container(Account account, JSONObject c) throws Exception {
        Uri uri = RowStore.asSyncAdapter(Calendars.CONTENT_URI, account);
        ContentValues v = new ContentValues();
        v.put(Calendars.NAME, c.optString("name"));
        v.put(Calendars.CALENDAR_DISPLAY_NAME, c.optString("name"));
        v.put(Calendars.CALENDAR_COLOR, RowStore.color(c.optString("color"), DEFAULT_COLOR));
        v.put(
                Calendars.CALENDAR_ACCESS_LEVEL,
                c.optBoolean("writable") ? Calendars.CAL_ACCESS_OWNER : Calendars.CAL_ACCESS_READ);
        v.put(Calendars.OWNER_ACCOUNT, account.name);
        v.put(Calendars.VISIBLE, 1);
        v.put(Calendars.SYNC_EVENTS, 1);
        try (Cursor found =
                client.query(
                        uri,
                        new String[] {Calendars._ID},
                        Calendars._SYNC_ID + "=?",
                        new String[] {c.getString("id")},
                        null)) {
            if (found != null && found.moveToFirst()) {
                long id = found.getLong(0);
                client.update(
                        RowStore.asSyncAdapter(
                                Uri.withAppendedPath(Calendars.CONTENT_URI, String.valueOf(id)),
                                account),
                        v,
                        null,
                        null);
                return id;
            }
        }
        v.put(Calendars.ACCOUNT_NAME, account.name);
        v.put(Calendars.ACCOUNT_TYPE, account.type);
        v.put(Calendars._SYNC_ID, c.getString("id"));
        v.put(Calendars.CALENDAR_TIME_ZONE, TimeZone.getDefault().getID());
        return Long.parseLong(client.insert(uri, v).getLastPathSegment());
    }

    private Uri events(Account account) {
        return RowStore.asSyncAdapter(Events.CONTENT_URI, account);
    }

    private Uri event(Account account, long id) {
        return RowStore.asSyncAdapter(
                Uri.withAppendedPath(Events.CONTENT_URI, String.valueOf(id)), account);
    }

    @Override
    public List<Row> rows(Place place) throws Exception {
        List<Row> out = new ArrayList<>();
        // A changed or cancelled occurrence changed on the phone: its event
        // is handed back whole.
        Set<Long> touched = new HashSet<>();
        try (Cursor c =
                client.query(
                        events(place.account),
                        new String[] {Events.ORIGINAL_ID},
                        Events.CALENDAR_ID
                                + "=? AND "
                                + Events.ORIGINAL_ID
                                + " IS NOT NULL AND ("
                                + Events.DIRTY
                                + "=1 OR "
                                + Events.DELETED
                                + "=1)",
                        new String[] {String.valueOf(place.container)},
                        null)) {
            while (c != null && c.moveToNext()) {
                touched.add(c.getLong(0));
            }
        }
        try (Cursor c =
                client.query(
                        events(place.account),
                        new String[] {
                            Events._ID, Events._SYNC_ID, Events.SYNC_DATA1, Events.DIRTY, Events.DELETED
                        },
                        Events.CALENDAR_ID + "=? AND " + Events.ORIGINAL_ID + " IS NULL",
                        new String[] {String.valueOf(place.container)},
                        null)) {
            while (c != null && c.moveToNext()) {
                Row r = new Row();
                r.id = c.getLong(0);
                r.name = c.getString(1);
                r.etag = c.getString(2);
                r.dirty = c.getInt(3) != 0 || touched.contains(r.id);
                r.deleted = c.getInt(4) != 0;
                out.add(r);
            }
        }
        return out;
    }

    private static final String[] COLUMNS = {
        Events._ID,
        Events.TITLE,
        Events.DESCRIPTION,
        Events.EVENT_LOCATION,
        Events.DTSTART,
        Events.DTEND,
        Events.DURATION,
        Events.ALL_DAY,
        Events.EVENT_TIMEZONE,
        Events.RRULE,
        Events.RDATE,
        Events.EXDATE,
        Events.STATUS,
        Events.ORIGINAL_INSTANCE_TIME,
        Events.DELETED,
    };

    /** A row's times and words. */
    private static JSONObject times(Cursor c) throws JSONException {
        JSONObject f = new JSONObject();
        f.put("title", c.isNull(1) ? "" : c.getString(1));
        f.put("description", c.isNull(2) ? "" : c.getString(2));
        f.put("location", c.isNull(3) ? "" : c.getString(3));
        long start = c.getLong(4);
        f.put("dtstart", start);
        boolean allDay = c.getInt(7) != 0;
        long end = c.isNull(5) ? start + duration(c.getString(6), allDay) : c.getLong(5);
        f.put("dtend", end);
        f.put("allDay", allDay);
        f.put("tz", c.isNull(8) ? "" : c.getString(8));
        int status = c.isNull(12) ? -1 : c.getInt(12);
        f.put(
                "status",
                status == Events.STATUS_CANCELED
                        ? "CANCELLED"
                        : status == Events.STATUS_TENTATIVE
                                ? "TENTATIVE"
                                : status == Events.STATUS_CONFIRMED ? "CONFIRMED" : "");
        return f;
    }

    @Override
    public JSONObject fields(Place place, long id) throws Exception {
        JSONObject f;
        try (Cursor c = client.query(event(place.account, id), COLUMNS, null, null, null)) {
            if (c == null || !c.moveToFirst()) {
                throw new IllegalStateException("event " + id + " is gone");
            }
            f = times(c);
            f.put("rrule", c.isNull(9) ? "" : c.getString(9));
            f.put("rdate", dates(c.getString(10)));
            f.put("exdate", dates(c.getString(11)));
        }
        JSONArray reminders = new JSONArray();
        try (Cursor c =
                client.query(
                        RowStore.asSyncAdapter(Reminders.CONTENT_URI, place.account),
                        new String[] {Reminders.MINUTES},
                        Reminders.EVENT_ID + "=?",
                        new String[] {String.valueOf(id)},
                        null)) {
            while (c != null && c.moveToNext()) {
                int minutes = c.getInt(0);
                reminders.put(minutes < 0 ? 15 : minutes);
            }
        }
        f.put("reminders", reminders);
        JSONArray exceptions = new JSONArray();
        try (Cursor c =
                client.query(
                        events(place.account),
                        COLUMNS,
                        Events.ORIGINAL_ID + "=?",
                        new String[] {String.valueOf(id)},
                        null)) {
            while (c != null && c.moveToNext()) {
                JSONObject x = times(c);
                x.put("recurrenceId", c.getLong(13));
                // Removed on the phone, or cancelled there: cancelled.
                x.put(
                        "cancelled",
                        c.getInt(14) != 0 || "CANCELLED".equals(x.optString("status")));
                exceptions.put(x);
            }
        }
        f.put("exceptions", exceptions);
        return f;
    }

    /** An event's columns from fields: its times (and its calendar's). */
    private static ContentValues values(Place place, JSONObject f, boolean repeats)
            throws JSONException {
        ContentValues v = new ContentValues();
        v.put(Events.CALENDAR_ID, place.container);
        v.put(Events.TITLE, f.optString("title"));
        v.put(Events.DESCRIPTION, f.optString("description"));
        v.put(Events.EVENT_LOCATION, f.optString("location"));
        boolean allDay = f.optBoolean("allDay");
        long start = f.optLong("dtstart");
        long end = Math.max(f.optLong("dtend", start), start);
        v.put(Events.DTSTART, start);
        v.put(Events.ALL_DAY, allDay ? 1 : 0);
        String tz = f.optString("tz");
        v.put(
                Events.EVENT_TIMEZONE,
                allDay ? "UTC" : tz.isEmpty() ? TimeZone.getDefault().getID() : tz);
        if (repeats) {
            long seconds = Math.max((end - start) / 1000, 0);
            v.put(Events.DURATION, allDay ? "P" + Math.max(seconds / 86400, 1) + "D" : "P" + seconds + "S");
            v.putNull(Events.DTEND);
        } else {
            v.put(Events.DTEND, end);
            v.putNull(Events.DURATION);
        }
        switch (f.optString("status")) {
            case "CANCELLED":
                v.put(Events.STATUS, Events.STATUS_CANCELED);
                break;
            case "TENTATIVE":
                v.put(Events.STATUS, Events.STATUS_TENTATIVE);
                break;
            case "CONFIRMED":
                v.put(Events.STATUS, Events.STATUS_CONFIRMED);
                break;
            default:
                break;
        }
        v.put(Events.DIRTY, 0);
        return v;
    }

    private void write(Place place, long id, String name, String etag, JSONObject f)
            throws Exception {
        String rrule = f.optString("rrule");
        boolean repeats = !rrule.isEmpty() || f.optJSONArray("rdate") != null && f.optJSONArray("rdate").length() > 0;
        ContentValues v = values(place, f, repeats);
        v.put(Events._SYNC_ID, name);
        v.put(Events.SYNC_DATA1, etag);
        v.put(Events.RRULE, rrule.isEmpty() ? null : rrule);
        v.put(Events.RDATE, join(f.optJSONArray("rdate"), f.optBoolean("allDay")));
        v.put(Events.EXDATE, join(f.optJSONArray("exdate"), f.optBoolean("allDay")));
        // EXRULEs, one a line as the provider's RecurrenceSet reads them.
        String exrule = f.optString("exrule");
        v.put(Events.EXRULE, exrule.isEmpty() || !repeats ? null : exrule);
        v.put(Events.ORGANIZER, f.optString("organizer"));
        JSONArray reminders = f.optJSONArray("reminders");
        v.put(Events.HAS_ALARM, reminders != null && reminders.length() > 0 ? 1 : 0);
        if (id < 0) {
            id = Long.parseLong(client.insert(events(place.account), v).getLastPathSegment());
        } else {
            client.update(event(place.account, id), v, null, null);
        }
        String[] eventId = {String.valueOf(id)};
        Uri reminderUri = RowStore.asSyncAdapter(Reminders.CONTENT_URI, place.account);
        client.delete(reminderUri, Reminders.EVENT_ID + "=?", eventId);
        for (int i = 0; reminders != null && i < reminders.length(); i++) {
            ContentValues r = new ContentValues();
            r.put(Reminders.EVENT_ID, id);
            r.put(Reminders.MINUTES, reminders.getInt(i));
            r.put(Reminders.METHOD, Reminders.METHOD_ALERT);
            client.insert(reminderUri, r);
        }
        Uri attendeeUri = RowStore.asSyncAdapter(Attendees.CONTENT_URI, place.account);
        client.delete(attendeeUri, Attendees.EVENT_ID + "=?", eventId);
        JSONArray attendees = f.optJSONArray("attendees");
        for (int i = 0; attendees != null && i < attendees.length(); i++) {
            JSONObject a = attendees.getJSONObject(i);
            ContentValues r = new ContentValues();
            r.put(Attendees.EVENT_ID, id);
            r.put(Attendees.ATTENDEE_EMAIL, a.optString("email"));
            r.put(Attendees.ATTENDEE_NAME, a.optString("name"));
            r.put(Attendees.ATTENDEE_RELATIONSHIP, Attendees.RELATIONSHIP_ATTENDEE);
            r.put(Attendees.ATTENDEE_TYPE, Attendees.TYPE_REQUIRED);
            r.put(Attendees.ATTENDEE_STATUS, attendeeStatus(a.optString("status")));
            client.insert(attendeeUri, r);
        }
        // Its changed and cancelled occurrences, as Picacho has them.
        client.delete(events(place.account), Events.ORIGINAL_ID + "=?", eventId);
        JSONArray exceptions = f.optJSONArray("exceptions");
        for (int i = 0; exceptions != null && i < exceptions.length(); i++) {
            JSONObject x = exceptions.getJSONObject(i);
            ContentValues e = values(place, x, false);
            e.put(Events.ORIGINAL_SYNC_ID, name);
            e.put(Events.ORIGINAL_ID, id);
            e.put(Events.ORIGINAL_INSTANCE_TIME, x.optLong("recurrenceId"));
            e.put(Events.ORIGINAL_ALL_DAY, f.optBoolean("allDay") ? 1 : 0);
            if (x.optBoolean("cancelled")) {
                e.put(Events.STATUS, Events.STATUS_CANCELED);
            }
            client.insert(events(place.account), e);
        }
    }

    private static int attendeeStatus(String status) {
        switch (status) {
            case "Accepted":
                return Attendees.ATTENDEE_STATUS_ACCEPTED;
            case "Declined":
                return Attendees.ATTENDEE_STATUS_DECLINED;
            case "Tentative":
                return Attendees.ATTENDEE_STATUS_TENTATIVE;
            case "NeedsAction":
                return Attendees.ATTENDEE_STATUS_INVITED;
            default:
                return Attendees.ATTENDEE_STATUS_NONE;
        }
    }

    @Override
    public void insert(Place place, String name, String etag, JSONObject fields) throws Exception {
        write(place, -1, name, etag, fields);
    }

    @Override
    public void update(Place place, long id, String name, String etag, JSONObject fields)
            throws Exception {
        write(place, id, name, etag, fields);
    }

    @Override
    public void delete(Place place, long id) throws Exception {
        client.delete(
                events(place.account), Events.ORIGINAL_ID + "=?", new String[] {String.valueOf(id)});
        client.delete(event(place.account, id), null, null);
    }

    @Override
    public void clean(Place place, long id, String name, String etag) throws Exception {
        ContentValues v = new ContentValues();
        v.put(Events._SYNC_ID, name);
        v.put(Events.SYNC_DATA1, etag);
        v.put(Events.DIRTY, 0);
        client.update(event(place.account, id), v, null, null);
        String[] original = {String.valueOf(id)};
        client.delete(
                events(place.account),
                Events.ORIGINAL_ID + "=? AND " + Events.DELETED + "=1",
                original);
        ContentValues clean = new ContentValues();
        clean.put(Events.DIRTY, 0);
        client.update(events(place.account), clean, Events.ORIGINAL_ID + "=?", original);
    }

    /** A DURATION (RFC 5545 §3.3.6, as the provider writes it) in ms. */
    static long duration(String text, boolean allDay) {
        if (text == null || text.isEmpty()) {
            return allDay ? 86_400_000L : 0;
        }
        long total = 0;
        long number = 0;
        boolean negative = text.startsWith("-");
        for (char ch : text.toCharArray()) {
            if (Character.isDigit(ch)) {
                number = number * 10 + (ch - '0');
                continue;
            }
            switch (ch) {
                case 'W':
                    total += number * 7 * 86_400;
                    break;
                case 'D':
                    total += number * 86_400;
                    break;
                case 'H':
                    total += number * 3_600;
                    break;
                case 'M':
                    total += number * 60;
                    break;
                case 'S':
                    total += number;
                    break;
                default:
                    break;
            }
            number = 0;
        }
        return (negative ? -total : total) * 1000;
    }

    /** RDATE/EXDATE as the provider keeps them: times, comma-separated. */
    static JSONArray dates(String text) {
        JSONArray out = new JSONArray();
        if (text == null || text.isEmpty()) {
            return out;
        }
        // "Europe/Berlin;20270118T090000,…": a zone before the times.
        TimeZone zone = TimeZone.getTimeZone("UTC");
        int semicolon = text.indexOf(';');
        if (semicolon > 0) {
            zone = TimeZone.getTimeZone(text.substring(0, semicolon));
            text = text.substring(semicolon + 1);
        }
        for (String part : text.split("[,\n]")) {
            String t = part.trim();
            if (t.isEmpty()) {
                continue;
            }
            try {
                SimpleDateFormat format;
                if (t.endsWith("Z")) {
                    format = new SimpleDateFormat("yyyyMMdd'T'HHmmss'Z'", Locale.ROOT);
                    format.setTimeZone(TimeZone.getTimeZone("UTC"));
                } else if (t.length() == 8) {
                    format = new SimpleDateFormat("yyyyMMdd", Locale.ROOT);
                    format.setTimeZone(TimeZone.getTimeZone("UTC"));
                } else {
                    format = new SimpleDateFormat("yyyyMMdd'T'HHmmss", Locale.ROOT);
                    format.setTimeZone(zone);
                }
                out.put(format.parse(t).getTime());
            } catch (ParseException e) {
                // Not a time: left out.
            }
        }
        return out;
    }

    /** Times as the provider keeps RDATE and EXDATE: UTC, or dates. */
    static String join(JSONArray times, boolean allDay) throws JSONException {
        if (times == null || times.length() == 0) {
            return null;
        }
        SimpleDateFormat format =
                new SimpleDateFormat(allDay ? "yyyyMMdd" : "yyyyMMdd'T'HHmmss'Z'", Locale.ROOT);
        format.setTimeZone(TimeZone.getTimeZone("UTC"));
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < times.length(); i++) {
            if (i > 0) {
                out.append(',');
            }
            out.append(format.format(new java.util.Date(times.getLong(i))));
        }
        return out.toString();
    }
}

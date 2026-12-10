package tech.pinal.picacho;

import android.accounts.Account;
import android.net.Uri;
import java.util.List;
import java.util.Set;
import org.json.JSONObject;

/**
 * A provider's rows of Picacho's items, for {@link Bridge}: each row knows
 * its item's name and the ETag it was written at, and whether a phone's app
 * changed (dirty) or removed (deleted) it since.
 */
interface RowStore {
    /** Where a collection's rows are. */
    final class Place {
        Account account;
        /** The collection's id (Rust's {@code Offered::id}). */
        String collection;
        /** Its container's row (a calendar, a task list, a jtx collection). */
        long container;
        /** The account's first collection of this provider: where rows a
         * phone's app made without one go (contacts). */
        boolean first;
    }

    final class Row {
        long id;
        String name;
        String etag;
        boolean dirty;
        boolean deleted;
    }

    /** Removes {@code account}'s containers (and rows) other than {@code ids}'. */
    void prune(Account account, Set<String> ids) throws Exception;

    /** The container of collection {@code c}, made or brought up to date. */
    long container(Account account, JSONObject c) throws Exception;

    List<Row> rows(Place place) throws Exception;

    /** A row's fields, as Rust's {@code android_rows} reads them. */
    JSONObject fields(Place place, long id) throws Exception;

    void insert(Place place, String name, String etag, JSONObject fields) throws Exception;

    void update(Place place, long id, String name, String etag, JSONObject fields)
            throws Exception;

    void delete(Place place, long id) throws Exception;

    /** Marks a row as written at {@code etag}, under {@code name}. */
    void clean(Place place, long id, String name, String etag) throws Exception;

    /** {@code uri} as a sync adapter for {@code account} writes it. */
    static Uri asSyncAdapter(Uri uri, Account account) {
        return uri.buildUpon()
                .appendQueryParameter("caller_is_syncadapter", "true")
                .appendQueryParameter("account_name", account.name)
                .appendQueryParameter("account_type", account.type)
                .build();
    }

    /** A {@code #RRGGBB} color, or {@code fallback}. */
    static int color(String text, int fallback) {
        try {
            if (text != null && text.length() == 7 && text.charAt(0) == '#') {
                return 0xff000000 | Integer.parseInt(text.substring(1), 16);
            }
        } catch (NumberFormatException e) {
            // As if it had none.
        }
        return fallback;
    }

    /** A JSON value, or null for JSON's null and what's missing. */
    static Long millis(JSONObject f, String key) {
        if (f.isNull(key)) {
            return null;
        }
        long v = f.optLong(key, 0);
        return v == 0 ? null : v;
    }
}

package tech.pinal.picacho;

import android.accounts.Account;
import android.content.ContentProviderClient;
import android.content.ContentProviderOperation;
import android.content.ContentValues;
import android.database.Cursor;
import android.net.Uri;
import android.provider.ContactsContract.CommonDataKinds.Email;
import android.provider.ContactsContract.CommonDataKinds.Event;
import android.provider.ContactsContract.CommonDataKinds.Nickname;
import android.provider.ContactsContract.CommonDataKinds.Note;
import android.provider.ContactsContract.CommonDataKinds.Organization;
import android.provider.ContactsContract.CommonDataKinds.Phone;
import android.provider.ContactsContract.CommonDataKinds.Photo;
import android.provider.ContactsContract.CommonDataKinds.StructuredName;
import android.provider.ContactsContract.CommonDataKinds.StructuredPostal;
import android.provider.ContactsContract.Data;
import android.provider.ContactsContract.RawContacts;
import android.util.Base64;
import java.util.ArrayList;
import java.util.List;
import java.util.Set;
import org.json.JSONArray;
import org.json.JSONObject;

/**
 * Picacho's address books in the system's contacts (ContactsContract): a
 * raw contact per card of the account ({@code SYNC1} its address book's id,
 * {@code SOURCE_ID} its name, {@code SYNC2} its ETag), its name, addresses,
 * numbers, organization, note, birthday, nicknames and photo as data rows.
 * A contact made on the phone in the account goes to its first address book.
 */
final class BridgeContacts implements RowStore {
    private final ContentProviderClient client;

    BridgeContacts(ContentProviderClient client) {
        this.client = client;
    }

    private static Uri raw(Account account) {
        return RowStore.asSyncAdapter(RawContacts.CONTENT_URI, account);
    }

    private static Uri raw(Account account, long id) {
        return RowStore.asSyncAdapter(
                Uri.withAppendedPath(RawContacts.CONTENT_URI, String.valueOf(id)), account);
    }

    private static Uri data(Account account) {
        return RowStore.asSyncAdapter(Data.CONTENT_URI, account);
    }

    @Override
    public void prune(Account account, Set<String> ids) throws Exception {
        try (Cursor c =
                client.query(
                        raw(account),
                        new String[] {RawContacts._ID, RawContacts.SYNC1},
                        RawContacts.ACCOUNT_NAME
                                + "=? AND "
                                + RawContacts.ACCOUNT_TYPE
                                + "=? AND "
                                + RawContacts.SYNC1
                                + " IS NOT NULL",
                        new String[] {account.name, account.type},
                        null)) {
            while (c != null && c.moveToNext()) {
                if (!ids.contains(c.getString(1))) {
                    client.delete(raw(account, c.getLong(0)), null, null);
                }
            }
        }
    }

    @Override
    public long container(Account account, JSONObject c) {
        return 0;
    }

    @Override
    public List<Row> rows(Place place) throws Exception {
        List<Row> out = new ArrayList<>();
        String where =
                RawContacts.ACCOUNT_NAME
                        + "=? AND "
                        + RawContacts.ACCOUNT_TYPE
                        + "=? AND ("
                        + RawContacts.SYNC1
                        + "=?"
                        + (place.first ? " OR " + RawContacts.SYNC1 + " IS NULL)" : ")");
        try (Cursor c =
                client.query(
                        raw(place.account),
                        new String[] {
                            RawContacts._ID,
                            RawContacts.SOURCE_ID,
                            RawContacts.SYNC2,
                            RawContacts.DIRTY,
                            RawContacts.DELETED
                        },
                        where,
                        new String[] {place.account.name, place.account.type, place.collection},
                        null)) {
            while (c != null && c.moveToNext()) {
                Row r = new Row();
                r.id = c.getLong(0);
                r.name = c.getString(1);
                r.etag = c.getString(2);
                r.dirty = c.getInt(3) != 0 || r.name == null;
                r.deleted = c.getInt(4) != 0;
                out.add(r);
            }
        }
        return out;
    }

    @Override
    public JSONObject fields(Place place, long id) throws Exception {
        JSONObject f = new JSONObject();
        JSONArray emails = new JSONArray();
        JSONArray phones = new JSONArray();
        JSONArray addresses = new JSONArray();
        JSONArray nicknames = new JSONArray();
        f.put("name", "");
        try (Cursor c =
                client.query(
                        data(place.account),
                        new String[] {
                            Data.MIMETYPE, Data.DATA1, Data.DATA2, Data.DATA4, Data.DATA15
                        },
                        Data.RAW_CONTACT_ID + "=?",
                        new String[] {String.valueOf(id)},
                        null)) {
            while (c != null && c.moveToNext()) {
                String mime = c.getString(0);
                String value = c.getString(1);
                switch (mime) {
                    case StructuredName.CONTENT_ITEM_TYPE:
                        f.put("name", value == null ? "" : value);
                        break;
                    case Email.CONTENT_ITEM_TYPE:
                        if (value != null) emails.put(value);
                        break;
                    case Phone.CONTENT_ITEM_TYPE:
                        if (value != null) phones.put(value);
                        break;
                    case StructuredPostal.CONTENT_ITEM_TYPE:
                        if (value != null) addresses.put(value.replace('\n', ','));
                        break;
                    case Nickname.CONTENT_ITEM_TYPE:
                        if (value != null) nicknames.put(value);
                        break;
                    case Organization.CONTENT_ITEM_TYPE:
                        f.put("org", value == null ? "" : value);
                        f.put("title", c.isNull(3) ? "" : c.getString(3));
                        break;
                    case Note.CONTENT_ITEM_TYPE:
                        f.put("note", value == null ? "" : value);
                        break;
                    case Event.CONTENT_ITEM_TYPE:
                        if (!c.isNull(2) && c.getInt(2) == Event.TYPE_BIRTHDAY && value != null) {
                            f.put("birthday", value);
                        }
                        break;
                    case Photo.CONTENT_ITEM_TYPE:
                        byte[] photo = c.getBlob(4);
                        if (photo != null) {
                            f.put("photo", Base64.encodeToString(photo, Base64.NO_WRAP));
                        }
                        break;
                    default:
                        break;
                }
            }
        }
        f.put("emails", emails);
        f.put("phones", phones);
        f.put("addresses", addresses);
        f.put("nicknames", nicknames);
        return f;
    }

    /** The data rows of fields {@code f}, for raw contact {@code back} (or its insert). */
    private static void dataRows(
            ArrayList<ContentProviderOperation> ops, Account account, long id, int back, JSONObject f)
            throws Exception {
        java.util.function.Function<String, ContentProviderOperation.Builder> row =
                mime -> {
                    ContentProviderOperation.Builder b =
                            ContentProviderOperation.newInsert(data(account))
                                    .withValue(Data.MIMETYPE, mime);
                    return back >= 0
                            ? b.withValueBackReference(Data.RAW_CONTACT_ID, back)
                            : b.withValue(Data.RAW_CONTACT_ID, id);
                };
        ops.add(
                row.apply(StructuredName.CONTENT_ITEM_TYPE)
                        .withValue(StructuredName.DISPLAY_NAME, f.optString("name"))
                        .build());
        JSONArray emails = f.optJSONArray("emails");
        for (int i = 0; emails != null && i < emails.length(); i++) {
            ops.add(
                    row.apply(Email.CONTENT_ITEM_TYPE)
                            .withValue(Email.ADDRESS, emails.getString(i))
                            .withValue(Email.TYPE, Email.TYPE_OTHER)
                            .build());
        }
        JSONArray phones = f.optJSONArray("phones");
        for (int i = 0; phones != null && i < phones.length(); i++) {
            ops.add(
                    row.apply(Phone.CONTENT_ITEM_TYPE)
                            .withValue(Phone.NUMBER, phones.getString(i))
                            .withValue(Phone.TYPE, Phone.TYPE_OTHER)
                            .build());
        }
        JSONArray addresses = f.optJSONArray("addresses");
        for (int i = 0; addresses != null && i < addresses.length(); i++) {
            ops.add(
                    row.apply(StructuredPostal.CONTENT_ITEM_TYPE)
                            .withValue(StructuredPostal.FORMATTED_ADDRESS, addresses.getString(i))
                            .withValue(StructuredPostal.TYPE, StructuredPostal.TYPE_OTHER)
                            .build());
        }
        JSONArray nicknames = f.optJSONArray("nicknames");
        for (int i = 0; nicknames != null && i < nicknames.length(); i++) {
            ops.add(
                    row.apply(Nickname.CONTENT_ITEM_TYPE)
                            .withValue(Nickname.NAME, nicknames.getString(i))
                            .build());
        }
        if (!f.optString("org").isEmpty() || !f.optString("title").isEmpty()) {
            ops.add(
                    row.apply(Organization.CONTENT_ITEM_TYPE)
                            .withValue(Organization.COMPANY, f.optString("org"))
                            .withValue(Organization.TITLE, f.optString("title"))
                            .build());
        }
        if (!f.optString("note").isEmpty()) {
            ops.add(
                    row.apply(Note.CONTENT_ITEM_TYPE)
                            .withValue(Note.NOTE, f.optString("note"))
                            .build());
        }
        if (!f.optString("birthday").isEmpty()) {
            ops.add(
                    row.apply(Event.CONTENT_ITEM_TYPE)
                            .withValue(Event.START_DATE, f.optString("birthday"))
                            .withValue(Event.TYPE, Event.TYPE_BIRTHDAY)
                            .build());
        }
        if (!f.optString("photo").isEmpty()) {
            try {
                byte[] photo = Base64.decode(f.optString("photo"), Base64.DEFAULT);
                ops.add(row.apply(Photo.CONTENT_ITEM_TYPE).withValue(Photo.PHOTO, photo).build());
            } catch (IllegalArgumentException e) {
                // Not base64: no photo.
            }
        }
    }

    @Override
    public void insert(Place place, String name, String etag, JSONObject fields) throws Exception {
        ArrayList<ContentProviderOperation> ops = new ArrayList<>();
        ops.add(
                ContentProviderOperation.newInsert(raw(place.account))
                        .withValue(RawContacts.ACCOUNT_NAME, place.account.name)
                        .withValue(RawContacts.ACCOUNT_TYPE, place.account.type)
                        .withValue(RawContacts.SOURCE_ID, name)
                        .withValue(RawContacts.SYNC1, place.collection)
                        .withValue(RawContacts.SYNC2, etag)
                        .build());
        dataRows(ops, place.account, 0, 0, fields);
        client.applyBatch(ops);
    }

    @Override
    public void update(Place place, long id, String name, String etag, JSONObject fields)
            throws Exception {
        ArrayList<ContentProviderOperation> ops = new ArrayList<>();
        ops.add(
                ContentProviderOperation.newDelete(data(place.account))
                        .withSelection(Data.RAW_CONTACT_ID + "=?", new String[] {String.valueOf(id)})
                        .build());
        dataRows(ops, place.account, id, -1, fields);
        ops.add(
                ContentProviderOperation.newUpdate(raw(place.account, id))
                        .withValue(RawContacts.SOURCE_ID, name)
                        .withValue(RawContacts.SYNC1, place.collection)
                        .withValue(RawContacts.SYNC2, etag)
                        .withValue(RawContacts.DIRTY, 0)
                        .build());
        client.applyBatch(ops);
    }

    @Override
    public void delete(Place place, long id) throws Exception {
        client.delete(raw(place.account, id), null, null);
    }

    @Override
    public void clean(Place place, long id, String name, String etag) throws Exception {
        ContentValues v = new ContentValues();
        v.put(RawContacts.SOURCE_ID, name);
        v.put(RawContacts.SYNC1, place.collection);
        v.put(RawContacts.SYNC2, etag);
        v.put(RawContacts.DIRTY, 0);
        client.update(raw(place.account, id), v, null, null);
    }
}

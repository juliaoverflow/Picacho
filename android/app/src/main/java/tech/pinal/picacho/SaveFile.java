package tech.pinal.picacho;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.os.Bundle;
import android.provider.DocumentsContract;
import android.provider.OpenableColumns;
import android.util.Log;
import android.webkit.MimeTypeMap;
import java.io.FileInputStream;
import java.io.FileNotFoundException;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.io.SyncFailedException;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.Locale;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;

/**
 * "Save as" for Rust (src/android.rs, SaveDocument and SaveFolder): GPUI's
 * Android platform has no save dialog, so the system's document picker
 * (Storage Access Framework) asks where first, as a desktop's save dialog
 * does: a new document ({@link #pick}) or a folder ({@link #pickFolder}).
 * Rust then writes the file (or files) to the app's own cache and hands
 * each here to be copied where it was asked ({@link #copy}, into a folder
 * with {@link #create} and {@link #find}); a document made for a save that
 * failed is removed again ({@link #delete}). A translucent activity of its
 * own receives the picker's result.
 *
 * Everything static here is called from Rust's worker threads, never on
 * the UI thread: the pickers wait for the person, the copies for the disk
 * (or a cloud provider's network).
 */
public final class SaveFile extends Activity {
    private static final String TAG = "picacho";
    private static final String EXTRA_NAME = "name";
    private static final String EXTRA_FOLDER = "folder";
    private static final String EXTRA_LASTING = "lasting";
    private static final int PICK = 1;
    private static final String FALLBACK_MIME = "application/octet-stream";

    /** {@link #pick}'s answer when the person cancelled (null: it failed). */
    static final String CANCELLED = "";

    /** One prompt at a time. */
    private static final Object prompts = new Object();
    private static volatile CountDownLatch done;
    private static volatile String result;
    /** Set once the activity starts: until then, the prompt may never begin. */
    private static volatile boolean started;

    private boolean delivered;
    /** The prompt this activity answers. */
    private CountDownLatch mine;

    /**
     * Asks where to save a new document named {@code name}: its URI (the
     * picker has made it, empty), {@link #CANCELLED}, or null if the picker
     * couldn't be shown.
     */
    public static String pick(Context context, String name) throws InterruptedException {
        return prompt(context, name, false);
    }

    /**
     * Asks for a folder to save into: its document URI (under the tree the
     * person granted), {@link #CANCELLED}, or null if the picker couldn't
     * be shown.
     */
    public static String pickFolder(Context context) throws InterruptedException {
        return prompt(context, null, true, false);
    }

    /**
     * Asks for a folder scheduled backups go in from now on, keeping
     * access to it past restarts (a persistable grant): its document URI,
     * {@link #CANCELLED}, or null if the picker couldn't be shown.
     */
    public static String pickLastingFolder(Context context) throws InterruptedException {
        return prompt(context, null, true, true);
    }

    private static String prompt(Context context, String name, boolean folder)
            throws InterruptedException {
        return prompt(context, name, folder, false);
    }

    private static String prompt(Context context, String name, boolean folder, boolean lasting)
            throws InterruptedException {
        synchronized (prompts) {
            CountDownLatch latch = new CountDownLatch(1);
            done = latch;
            result = null;
            started = false;
            Activity activity = PicachoActivity.current();
            Context from = activity != null ? activity : context;
            Intent intent = new Intent(from, SaveFile.class)
                    .putExtra(EXTRA_NAME, name)
                    .putExtra(EXTRA_FOLDER, folder)
                    .putExtra(EXTRA_LASTING, lasting);
            if (activity == null) {
                intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            }
            from.startActivity(intent);
            // Android may not start an activity from the background: then
            // nothing would ever answer, and every later save would wait
            // behind this one. Once it has started, the person may take as
            // long as they like choosing where.
            if (!latch.await(10, TimeUnit.SECONDS) && !started) {
                // Should it start after all, it answers no one.
                done = null;
                return null;
            }
            latch.await();
            return result;
        }
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        started = true;
        // Recreated (the screen turned) while its picker was open: the same
        // prompt, still waiting, which nothing has answered yet.
        mine = done;
        if (savedInstanceState != null) {
            // Recreated while the picker is open: its result still comes here.
            return;
        }
        Intent ask;
        if (getIntent().getBooleanExtra(EXTRA_FOLDER, false)) {
            ask = new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE)
                    .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION
                            | Intent.FLAG_GRANT_WRITE_URI_PERMISSION
                            | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
        } else {
            String name = getIntent().getStringExtra(EXTRA_NAME);
            ask = new Intent(Intent.ACTION_CREATE_DOCUMENT)
                    .addCategory(Intent.CATEGORY_OPENABLE)
                    .setType(mimeFor(name))
                    .putExtra(Intent.EXTRA_TITLE, name);
        }
        try {
            startActivityForResult(ask, PICK);
        } catch (ActivityNotFoundException e) {
            deliver(null);
        }
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        if (requestCode != PICK) {
            return;
        }
        Uri uri = data == null ? null : data.getData();
        if (resultCode != RESULT_OK || uri == null) {
            deliver(CANCELLED);
            return;
        }
        if (!getIntent().getBooleanExtra(EXTRA_FOLDER, false)) {
            deliver(uri.toString());
            return;
        }
        // A tree: the document at its top, which children are made under.
        try {
            if (getIntent().getBooleanExtra(EXTRA_LASTING, false)) {
                // Scheduled backups write here later, after restarts.
                getContentResolver().takePersistableUriPermission(uri,
                        Intent.FLAG_GRANT_READ_URI_PERMISSION
                                | Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
            }
            Uri top = DocumentsContract.buildDocumentUriUsingTree(
                    uri, DocumentsContract.getTreeDocumentId(uri));
            deliver(top.toString());
        } catch (RuntimeException e) {
            Log.w(TAG, "the folder picked can't be saved into", e);
            deliver(null);
        }
    }

    private void deliver(String outcome) {
        if (delivered) {
            return;
        }
        delivered = true;
        CountDownLatch latch = done;
        if (latch != null && latch == mine) {
            result = outcome;
            latch.countDown();
        }
        if (!isFinishing()) {
            finish();
            overridePendingTransition(0, 0);
        }
    }

    @Override
    protected void onDestroy() {
        // Finished without a result: nothing was chosen.
        if (isFinishing()) {
            deliver(CANCELLED);
        }
        super.onDestroy();
    }

    /**
     * The type Android itself gives {@code name}'s extension, so the
     * provider keeps the name as it is (some add the extension of a type
     * that doesn't match it); anything else is octet-stream, which never
     * renames.
     */
    static String mimeFor(String name) {
        if (name == null) {
            return FALLBACK_MIME;
        }
        int dot = name.lastIndexOf('.');
        if (dot < 0 || dot == name.length() - 1) {
            return FALLBACK_MIME;
        }
        String mime = MimeTypeMap.getSingleton()
                .getMimeTypeFromExtension(name.substring(dot + 1).toLowerCase(Locale.ROOT));
        return mime == null ? FALLBACK_MIME : mime;
    }

    /**
     * Copies the file at {@code source} (in the app's cache) into the
     * document {@code uri}, replacing what it held: the bytes written, or
     * -1 if it couldn't be (the caller compares the count with the file's
     * size, as a provider may stop short).
     */
    public static long copy(Context context, String source, String uri) {
        ContentResolver resolver = context.getContentResolver();
        Uri target = Uri.parse(uri);
        try (InputStream in = new FileInputStream(source);
                OutputStream out = open(resolver, target)) {
            if (out == null) {
                return -1;
            }
            byte[] buffer = new byte[256 * 1024];
            long total = 0;
            int n;
            while ((n = in.read(buffer)) > 0) {
                out.write(buffer, 0, n);
                total += n;
            }
            out.flush();
            if (out instanceof FileOutputStream) {
                try {
                    ((FileOutputStream) out).getFD().sync();
                } catch (SyncFailedException e) {
                    // A provider's pipe, which nothing can be synced through.
                }
            }
            return total;
        } catch (IOException | RuntimeException e) {
            // Closing (where a cloud provider uploads) fails here too.
            Log.w(TAG, "could not save a file", e);
            return -1;
        }
    }

    /**
     * The SHA-256 of what the document {@code uri} holds now, in hex, or
     * null where it can't be read back.
     */
    public static String digest(Context context, String uri) {
        try (InputStream in = context.getContentResolver().openInputStream(Uri.parse(uri))) {
            if (in == null) {
                return null;
            }
            MessageDigest sum = MessageDigest.getInstance("SHA-256");
            byte[] buffer = new byte[256 * 1024];
            int n;
            while ((n = in.read(buffer)) > 0) {
                sum.update(buffer, 0, n);
            }
            StringBuilder out = new StringBuilder(64);
            for (byte b : sum.digest()) {
                out.append(String.format(Locale.ROOT, "%02x", b));
            }
            return out.toString();
        } catch (IOException | NoSuchAlgorithmException | RuntimeException e) {
            Log.w(TAG, "could not read a saved file back", e);
            return null;
        }
    }

    /**
     * The document for writing from its start: "wt" truncates what it
     * held; providers that refuse that mode (some cloud ones) take "w",
     * which on a document the picker just made is the same.
     */
    private static OutputStream open(ContentResolver resolver, Uri uri)
            throws FileNotFoundException {
        try {
            return resolver.openOutputStream(uri, "wt");
        } catch (IllegalArgumentException | UnsupportedOperationException
                | FileNotFoundException e) {
            return resolver.openOutputStream(uri, "w");
        }
    }

    /**
     * Makes a document named {@code name} in the folder document
     * {@code parent}, a folder itself if {@code directory}: its URI (the
     * provider may name it apart from one already there), or null.
     */
    public static String create(Context context, String parent, String name,
            boolean directory) {
        try {
            Uri made = DocumentsContract.createDocument(context.getContentResolver(),
                    Uri.parse(parent),
                    directory ? DocumentsContract.Document.MIME_TYPE_DIR : mimeFor(name),
                    name);
            return made == null ? null : made.toString();
        } catch (FileNotFoundException | RuntimeException e) {
            Log.w(TAG, "could not make a document to save into", e);
            return null;
        }
    }

    /**
     * The document named {@code name} in the folder document
     * {@code parent}, a folder if {@code directory} and otherwise a file:
     * its URI, or null if there's none.
     */
    public static String find(Context context, String parent, String name,
            boolean directory) {
        try {
            Uri folder = Uri.parse(parent);
            Uri children = DocumentsContract.buildChildDocumentsUriUsingTree(
                    folder, DocumentsContract.getDocumentId(folder));
            String[] columns = {
                DocumentsContract.Document.COLUMN_DOCUMENT_ID,
                DocumentsContract.Document.COLUMN_DISPLAY_NAME,
                DocumentsContract.Document.COLUMN_MIME_TYPE,
            };
            try (Cursor cursor = context.getContentResolver()
                    .query(children, columns, null, null, null)) {
                while (cursor != null && cursor.moveToNext()) {
                    if (cursor.isNull(0) || cursor.isNull(1)) {
                        continue;
                    }
                    boolean isDirectory = DocumentsContract.Document.MIME_TYPE_DIR
                            .equals(cursor.getString(2));
                    if (isDirectory == directory && name.equals(cursor.getString(1))) {
                        return DocumentsContract.buildDocumentUriUsingTree(
                                folder, cursor.getString(0)).toString();
                    }
                }
            }
        } catch (RuntimeException e) {
            Log.w(TAG, "could not list a folder saved into", e);
        }
        return null;
    }

    /**
     * The names of the files (not folders) in the folder document
     * {@code parent}, one per line, or null if it can't be listed.
     */
    public static String list(Context context, String parent) {
        try {
            Uri folder = Uri.parse(parent);
            Uri children = DocumentsContract.buildChildDocumentsUriUsingTree(
                    folder, DocumentsContract.getDocumentId(folder));
            String[] columns = {
                DocumentsContract.Document.COLUMN_DISPLAY_NAME,
                DocumentsContract.Document.COLUMN_MIME_TYPE,
            };
            StringBuilder names = new StringBuilder();
            try (Cursor cursor = context.getContentResolver()
                    .query(children, columns, null, null, null)) {
                while (cursor != null && cursor.moveToNext()) {
                    if (cursor.isNull(0) || DocumentsContract.Document.MIME_TYPE_DIR
                            .equals(cursor.getString(1))) {
                        continue;
                    }
                    String name = cursor.getString(0);
                    if (name.indexOf('\n') < 0) {
                        names.append(name).append('\n');
                    }
                }
            }
            return names.toString();
        } catch (RuntimeException e) {
            Log.w(TAG, "could not list a folder saved into", e);
            return null;
        }
    }

    /** The name the document {@code uri} is shown by, or null. */
    public static String displayName(Context context, String uri) {
        try (Cursor cursor = context.getContentResolver().query(Uri.parse(uri),
                new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (cursor != null && cursor.moveToFirst() && !cursor.isNull(0)) {
                return cursor.getString(0);
            }
        } catch (RuntimeException e) {
            Log.w(TAG, "could not read a saved document's name", e);
        }
        return null;
    }

    /** Removes the document {@code uri} (a save that failed): whether it went. */
    public static boolean delete(Context context, String uri) {
        try {
            return DocumentsContract.deleteDocument(context.getContentResolver(), Uri.parse(uri));
        } catch (FileNotFoundException | RuntimeException e) {
            Log.w(TAG, "could not remove a document left by a failed save", e);
            return false;
        }
    }
}

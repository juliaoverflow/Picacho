package tech.pinal.picacho;

import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.database.Cursor;
import android.content.res.AssetFileDescriptor;
import android.net.Uri;
import android.os.CancellationSignal;
import android.os.ParcelFileDescriptor;
import android.os.Process;
import android.provider.OpenableColumns;
import android.system.ErrnoException;
import android.system.Os;
import android.system.OsConstants;
import android.system.StructStat;
import java.io.Closeable;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.ArrayBlockingQueue;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.Future;
import java.util.concurrent.RejectedExecutionException;
import java.util.concurrent.SynchronousQueue;
import java.util.concurrent.ThreadFactory;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;

/**
 * What other apps hand Picacho: a {@code mailto:} link (Picacho as the
 * email app), an email file to read, or text, links and files shared from
 * the Share sheet (ACTION_SEND, ACTION_SEND_MULTIPLE), which start a new
 * message. Each becomes a request for Rust (src/display/launch.rs):
 * {@code mailto:…}, an email file's path, or {@code attach:} and a path.
 * Shared files are copied into the app's cache, as the apps sharing them
 * grant their content only for a while.
 */
final class Shared {
    private Shared() {}

    /** The longest shared text kept, as Rust keeps requests. */
    private static final int MAX_TEXT = 6000;
    /**
     * The most one share copies, per file and in all (as much as a message
     * may attach, as GpuiPathPicker's picks), and the most files: a share of
     * an endless stream ({@code /dev/zero}, a pipe that never closes) or of
     * thousands of files can't fill the device or run for ever.
     */
    private static final long MAX_FILE = 100L * 1024 * 1024;
    private static final long MAX_TOTAL = 100L * 1024 * 1024;
    private static final int MAX_FILES = 64;
    /** Space left free on the device after copying. */
    private static final long KEEP_FREE = 200L * 1024 * 1024;
    /** Copies older than this are deleted when something is shared again. */
    private static final long KEEP_MS = 7L * 24 * 60 * 60 * 1000;
    /**
     * How long one share's copying may take, all its files together. Past
     * it, the provider's calls are cancelled and the stream being read is
     * closed, which also ends a read blocked on a pipe that never delivers.
     */
    private static final long DEADLINE_MS = 2L * 60 * 1000;
    /** Shares waiting behind the one being copied; more are dropped. */
    private static final int MAX_WAITING = 8;
    /**
     * Copying threads at most: one at work, the others still stuck in a
     * provider that ignored cancelling (a binder call never answered). With
     * all of them stuck, further shares are dropped rather than queued.
     */
    private static final int MAX_COPIERS = 4;

    /** Takes shares in turn, each copied on a copier under the deadline. */
    private static final ThreadPoolExecutor IMPORTS = new ThreadPoolExecutor(
            1, 1, 0, TimeUnit.MILLISECONDS,
            new ArrayBlockingQueue<>(MAX_WAITING),
            daemon("picacho-shared"),
            new ThreadPoolExecutor.DiscardPolicy());
    /** Where shared files are read; one past its deadline is left behind. */
    private static final ThreadPoolExecutor COPIERS = new ThreadPoolExecutor(
            0, MAX_COPIERS, 30, TimeUnit.SECONDS,
            new SynchronousQueue<>(),
            daemon("picacho-shared-copy"));

    private static ThreadFactory daemon(String name) {
        return runnable -> {
            Thread thread = new Thread(runnable, name);
            thread.setDaemon(true);
            return thread;
        };
    }

    /**
     * Hands what {@code intent} asks for to Rust. A link or shared text
     * needs no file read and goes at once, whatever another share is doing;
     * shared files are copied off the UI thread, one share at a time, each
     * within {@link #DEADLINE_MS}, with at most {@link #MAX_WAITING} waiting.
     */
    static void dispatch(Context context, Intent intent) {
        List<String> now = immediate(intent);
        if (now != null) {
            for (String request : now) {
                Native.launch(request);
            }
            return;
        }
        Context app = context.getApplicationContext();
        Intent shared = new Intent(intent);
        IMPORTS.execute(() -> importShare(app, shared));
    }

    private static void importShare(Context app, Intent intent) {
        Cancel cancel = new Cancel();
        Future<List<String>> copying;
        try {
            copying = COPIERS.submit(() -> requests(app, intent, cancel));
        } catch (RejectedExecutionException e) {
            // Every copier is stuck in a provider: this share is dropped.
            return;
        }
        try {
            for (String request : copying.get(DEADLINE_MS, TimeUnit.MILLISECONDS)) {
                Native.launch(request);
            }
        } catch (TimeoutException | InterruptedException e) {
            cancel.cancel();
            copying.cancel(true);
            if (e instanceof InterruptedException) {
                Thread.currentThread().interrupt();
            }
        } catch (ExecutionException | RuntimeException e) {
            // Nothing to hand on.
        }
    }

    /**
     * Ends one share's copying from another thread: cancels the provider
     * call under way and closes the stream being read (Android's close
     * wakes a thread blocked reading that descriptor).
     */
    static final class Cancel {
        final CancellationSignal signal = new CancellationSignal();
        private Closeable open;
        private boolean cancelled;

        /** Notes {@code c} as being read; false, and closes it, once cancelled. */
        boolean track(Closeable c) {
            synchronized (this) {
                if (!cancelled) {
                    open = c;
                    return true;
                }
            }
            closeQuietly(c);
            return false;
        }

        synchronized void untrack() {
            open = null;
        }

        synchronized boolean cancelled() {
            return cancelled;
        }

        void cancel() {
            Closeable c;
            synchronized (this) {
                if (cancelled) {
                    return;
                }
                cancelled = true;
                c = open;
                open = null;
            }
            signal.cancel();
            closeQuietly(c);
        }

        private static void closeQuietly(Closeable c) {
            if (c != null) {
                try {
                    c.close();
                } catch (IOException | RuntimeException e) {
                    // Closed already.
                }
            }
        }
    }

    /**
     * The requests {@code intent} makes when they need no file read (a
     * {@code mailto:} link, text shared without files), or null when it
     * shares files or opens an email file.
     */
    static List<String> immediate(Intent intent) {
        List<String> out = new ArrayList<>();
        try {
            if (intent == null || intent.getAction() == null) {
                return out;
            }
            String action = intent.getAction();
            Uri data = intent.getData();
            if ((Intent.ACTION_VIEW.equals(action) || Intent.ACTION_SENDTO.equals(action))
                    && data != null && "mailto".equalsIgnoreCase(data.getScheme())) {
                out.add(data.toString());
                return out;
            }
            if (Intent.ACTION_VIEW.equals(action) && data != null) {
                return null;
            }
            if (Intent.ACTION_SEND.equals(action) || Intent.ACTION_SEND_MULTIPLE.equals(action)) {
                if (!streamsOf(intent).isEmpty()) {
                    return null;
                }
                out.add(mailtoOf(intent));
            }
            return out;
        } catch (RuntimeException e) {
            // A malformed intent from another app (a parcelable that isn't a
            // Uri, a bad parcel): nothing.
            return new ArrayList<>();
        }
    }

    /**
     * The requests {@code intent} makes. Copies shared files, which may be
     * large or slow (another app's provider): never call it on the UI
     * thread (see {@link #dispatch}). Once {@code cancel} is cancelled it
     * stops, and deletes the copies it made.
     */
    static List<String> requests(Context context, Intent intent, Cancel cancel) {
        List<String> out = new ArrayList<>();
        try {
            if (intent != null && intent.getAction() != null) {
                requestsOf(context, intent, out, cancel);
            }
        } catch (RuntimeException e) {
            // A malformed intent from another app (a parcelable that isn't a
            // Uri, a bad parcel): what was read so far, nothing more.
        }
        if (cancel.cancelled()) {
            for (String request : out) {
                String path = request.startsWith("attach:") ? request.substring(7) : request;
                File file = new File(path);
                if (file.isAbsolute() && file.delete()) {
                    File dir = file.getParentFile();
                    if (dir != null) {
                        dir.delete();
                    }
                }
            }
            out.clear();
        }
        return out;
    }

    private static void requestsOf(Context context, Intent intent, List<String> out, Cancel cancel) {
        String action = intent.getAction();
        Uri data = intent.getData();
        if ((Intent.ACTION_VIEW.equals(action) || Intent.ACTION_SENDTO.equals(action))
                && data != null && "mailto".equalsIgnoreCase(data.getScheme())) {
            out.add(data.toString());
            return;
        }
        if (Intent.ACTION_VIEW.equals(action) && data != null) {
            String mime = intent.getType();
            String fallback = "application/vnd.ms-outlook".equalsIgnoreCase(mime)
                    ? "message.msg"
                    : "message.eml";
            File file = copy(context, data, fallback, new long[] {MAX_TOTAL}, cancel);
            if (file != null) {
                out.add(file.getAbsolutePath());
            }
            return;
        }
        if (Intent.ACTION_SEND.equals(action) || Intent.ACTION_SEND_MULTIPLE.equals(action)) {
            out.add(mailtoOf(intent));
            // One budget for the whole share, debited as bytes are written,
            // failed copies included: a refused file's bytes were written.
            long[] budget = {MAX_TOTAL};
            for (Uri uri : streamsOf(intent)) {
                if (budget[0] <= 0 || cancel.cancelled()) {
                    break;
                }
                File file = copy(context, uri, "attachment", budget, cancel);
                if (file != null) {
                    out.add("attach:" + file.getAbsolutePath());
                }
            }
        }
    }

    /** The {@code mailto:} a share starts its message with. */
    private static String mailtoOf(Intent intent) {
        StringBuilder mailto = new StringBuilder("mailto:");
        String[] to = intent.getStringArrayExtra(Intent.EXTRA_EMAIL);
        if (to != null) {
            mailto.append(Uri.encode(String.join(",", to), "@,"));
        }
        String sep = "?";
        String subject = intent.getStringExtra(Intent.EXTRA_SUBJECT);
        if (subject != null && !subject.isEmpty()) {
            mailto.append(sep).append("subject=").append(Uri.encode(subject));
            sep = "&";
        }
        CharSequence text = intent.getCharSequenceExtra(Intent.EXTRA_TEXT);
        if (text != null && text.length() > 0) {
            String body = text.toString();
            if (body.length() > MAX_TEXT) {
                body = body.substring(0, MAX_TEXT);
            }
            mailto.append(sep).append("body=").append(Uri.encode(body));
        }
        return mailto.toString();
    }

    /** The files a share hands over, at most {@link #MAX_FILES}. */
    private static List<Uri> streamsOf(Intent intent) {
        List<Uri> streams = new ArrayList<>();
        if (Intent.ACTION_SEND.equals(intent.getAction())) {
            Object stream = intent.getParcelableExtra(Intent.EXTRA_STREAM);
            if (stream instanceof Uri) {
                streams.add((Uri) stream);
            }
        } else if (Intent.ACTION_SEND_MULTIPLE.equals(intent.getAction())) {
            ArrayList<?> many = intent.getParcelableArrayListExtra(Intent.EXTRA_STREAM);
            if (many != null) {
                for (Object item : many) {
                    if (item instanceof Uri && streams.size() < MAX_FILES) {
                        streams.add((Uri) item);
                    }
                }
            }
        }
        return streams;
    }

    /**
     * Whether {@code uri} may be read on another app's behalf: only content
     * and file URIs, and none of Picacho's own. Reading is done with
     * Picacho's permissions, so an app that can't read Picacho's private
     * files could otherwise name one (its database, its copies of opened
     * attachments) and have it attached to a message it addressed.
     */
    private static boolean readable(Context context, Uri uri) {
        String scheme = uri.getScheme();
        if ("content".equalsIgnoreCase(scheme)) {
            String authority = uri.getAuthority();
            String own = context.getPackageName();
            return authority != null
                    && !authority.equals(own)
                    && !authority.startsWith(own + ".");
        }
        return "file".equalsIgnoreCase(scheme);
    }

    /**
     * Opens {@code uri} for reading, refusing a file owned by Picacho itself
     * (its user id): whatever path or provider leads to it, a file in its
     * private storage is Picacho's own. A file URI must be such a file; a
     * provider that only streams (a pipe) is another app's data. A file URI
     * must name a regular file: not a device ({@code /dev/zero}, owned by
     * root, reads without end), a pipe or a socket.
     */
    private static InputStream open(ContentResolver resolver, Uri uri, CancellationSignal signal)
            throws IOException {
        ParcelFileDescriptor pfd;
        boolean file = "file".equalsIgnoreCase(uri.getScheme());
        try {
            pfd = resolver.openFileDescriptor(uri, "r", signal);
        } catch (IOException | RuntimeException e) {
            if (file || signal.isCanceled()) {
                throw new IOException(e);
            }
            // What openInputStream does for a provider, cancellably.
            AssetFileDescriptor afd = resolver.openAssetFileDescriptor(uri, "r", signal);
            return afd == null ? null : afd.createInputStream();
        }
        if (pfd == null) {
            return null;
        }
        try {
            StructStat stat = Os.fstat(pfd.getFileDescriptor());
            if (stat.st_uid == Process.myUid()) {
                throw new IOException("Picacho's own file");
            }
            if (file && !OsConstants.S_ISREG(stat.st_mode)) {
                throw new IOException("not a regular file");
            }
        } catch (ErrnoException | IOException e) {
            pfd.close();
            throw e instanceof IOException ? (IOException) e : new IOException(e);
        }
        return new ParcelFileDescriptor.AutoCloseInputStream(pfd);
    }

    /**
     * The content at {@code uri}, copied into the cache under its own name,
     * taking its size from {@code budget[0]} (none past it, nor past
     * {@code MAX_FILE} or {@code KEEP_FREE}): debited as it is written, and
     * not given back when the copy fails.
     */
    private static File copy(Context context, Uri uri, String fallback, long[] budget, Cancel cancel) {
        if (uri == null || !readable(context, uri) || cancel.cancelled()) {
            return null;
        }
        prune(new File(context.getCacheDir(), "shared"));
        ContentResolver resolver = context.getContentResolver();
        String name = fallback;
        try (Cursor c = resolver.query(
                uri, new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null, cancel.signal)) {
            if (c != null && c.moveToFirst() && !c.isNull(0)) {
                name = c.getString(0);
            }
        } catch (RuntimeException e) {
            // Not every provider answers; the fallback name does.
        }
        name = name.replace('/', '_').replace('\\', '_').replace("\0", "_");
        if (name.isEmpty() || name.equals(".") || name.equals("..")) {
            name = fallback;
        }
        // An email file keeps its extension (.eml or .msg), which Rust goes by.
        String lower = name.toLowerCase(java.util.Locale.ROOT);
        if ((fallback.endsWith(".eml") || fallback.endsWith(".msg"))
                && !lower.endsWith(".eml") && !lower.endsWith(".msg")) {
            name = name + (fallback.endsWith(".msg") ? ".msg" : ".eml");
        }
        File dir = new File(context.getCacheDir(), "shared/" + System.nanoTime());
        if (!dir.mkdirs()) {
            return null;
        }
        File file = new File(dir, name);
        try (InputStream in = open(resolver, uri, cancel.signal)) {
            if (in == null) {
                dir.delete();
                return null;
            }
            if (!cancel.track(in)) {
                throw new IOException("cancelled");
            }
            try {
                copyTo(in, file, budget);
            } finally {
                cancel.untrack();
            }
            if (cancel.cancelled()) {
                throw new IOException("cancelled");
            }
            return file;
        } catch (Exception e) {
            file.delete();
            dir.delete();
            return null;
        }
    }

    /**
     * Copies {@code in} to {@code file}, all of it or none: at most
     * {@code MAX_FILE} bytes, each chunk debited from {@code budget[0]}
     * before it is written, and not refunded if the copy then fails.
     */
    private static void copyTo(InputStream in, File file, long[] budget) throws IOException {
        long size = 0;
        try (OutputStream os = new FileOutputStream(file)) {
            byte[] buffer = new byte[64 * 1024];
            int n;
            while ((n = in.read(buffer)) > 0) {
                if (n > budget[0] || size + n > MAX_FILE
                        || file.getUsableSpace() < KEEP_FREE + n) {
                    throw new IOException("the shared file is too large");
                }
                budget[0] -= n;
                size += n;
                os.write(buffer, 0, n);
            }
        }
    }

    /** Deletes earlier shares' copies older than {@code KEEP_MS}. */
    private static void prune(File shared) {
        File[] dirs = shared.listFiles();
        if (dirs == null) {
            return;
        }
        long cutoff = System.currentTimeMillis() - KEEP_MS;
        for (File dir : dirs) {
            if (dir.lastModified() < cutoff) {
                File[] files = dir.listFiles();
                if (files != null) {
                    for (File f : files) {
                        f.delete();
                    }
                }
                dir.delete();
            }
        }
    }
}

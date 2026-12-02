package tech.pinal.picacho;

import android.content.Context;
import android.content.pm.PackageManager;
import android.os.Bundle;
import android.os.CancellationSignal;
import android.os.ParcelFileDescriptor;
import android.print.PageRange;
import android.print.PrintAttributes;
import android.print.PrintDocumentAdapter;
import android.print.PrintDocumentInfo;
import android.print.PrintManager;
import android.system.ErrnoException;
import android.system.Os;
import android.util.Log;
import java.io.File;
import java.io.FileDescriptor;
import java.io.IOException;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.concurrent.RejectedExecutionException;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;

/**
 * Printing for Rust (src/android.rs, {@code print_pdf}): the message, laid
 * out and written as a PDF by Rust (src/display/html/print.rs), handed to
 * Android's print framework ({@link PrintManager}), which shows the
 * system's print dialog with its preview, printers and Save as PDF.
 *
 * <p>Rust writes the PDF to the app's own cache and calls {@link #print}
 * from one of its worker threads. The file is opened here before
 * {@link #print} returns, and Rust then removes its name: the open
 * descriptor keeps the bytes for as long as the print dialog may ask for
 * them (until {@link PrintDocumentAdapter#onFinish}), and nothing of the
 * message stays on disk after, even should the app be stopped meanwhile.
 */
public final class PrintFile {
    private static final String TAG = "picacho";

    /** {@link #print}'s answers; src/android.rs reads the same numbers. */
    static final int SHOWN = 0;
    static final int NO_ACTIVITY = 1;
    static final int UNAVAILABLE = 2;
    static final int FAILED = 3;

    /**
     * How long the UI thread may take to get to showing the dialog: it is
     * only busy for a frame or two, unless the app is stopping.
     */
    private static final long START_WAIT_SECONDS = 10;
    /** The PDF is copied to the print framework this much at a time. */
    private static final int CHUNK = 256 * 1024;
    /** The longest job name passed on (the dialog shows it in one line). */
    private static final int LONGEST_NAME = 200;

    private PrintFile() {}

    /**
     * Whether this device prints at all: Android's print framework is
     * optional (left out of some watches, TVs and cars).
     */
    public static boolean available(Context context) {
        try {
            return context.getPackageManager().hasSystemFeature(PackageManager.FEATURE_PRINTING);
        } catch (RuntimeException e) {
            Log.w(TAG, "could not ask whether this device prints", e);
            return false;
        }
    }

    /**
     * Shows the system's print dialog for the PDF at {@code path} (in the
     * app's cache), as print job {@code title}, its Save as PDF file named
     * {@code name}, starting on paper of {@code widthMils} by
     * {@code heightMils} (thousandths of an inch; the PDF's pages) where a
     * printer has it. Returns once the dialog is on its way (or couldn't
     * be): {@link #SHOWN}, {@link #NO_ACTIVITY} (Picacho isn't on screen
     * to show it over), {@link #UNAVAILABLE} or {@link #FAILED}. Called
     * from Rust's worker threads, never on the UI thread.
     */
    public static int print(Context context, String path, String name, String title,
            int widthMils, int heightMils) {
        if (path == null || !available(context)) {
            return path == null ? FAILED : UNAVAILABLE;
        }
        // PrintManager only prints from an activity: its dialog is shown
        // over the activity, and ends with it.
        PicachoActivity activity = PicachoActivity.current();
        if (activity == null || activity.isFinishing() || activity.isDestroyed()) {
            return NO_ACTIVITY;
        }
        ParcelFileDescriptor pdf;
        try {
            pdf = ParcelFileDescriptor.open(new File(path), ParcelFileDescriptor.MODE_READ_ONLY);
        } catch (IOException | RuntimeException e) {
            Log.w(TAG, "could not open the PDF to print", e);
            return FAILED;
        }
        if (pdf.getStatSize() <= 0) {
            closeQuietly(pdf);
            return FAILED;
        }
        Attempt attempt = new Attempt(activity, pdf, clean(name, "message.pdf"),
                clean(title, "Picacho"), attributes(widthMils, heightMils));
        try {
            activity.runOnUiThread(attempt);
        } catch (RuntimeException e) {
            attempt.abandon();
            Log.w(TAG, "could not reach the UI thread to print", e);
            return FAILED;
        }
        return attempt.await();
    }

    /**
     * {@code text} on one line (no control characters), no longer than the
     * dialog shows; {@code fallback} for nothing.
     */
    private static String clean(String text, String fallback) {
        if (text == null) {
            return fallback;
        }
        StringBuilder out = new StringBuilder(Math.min(text.length(), LONGEST_NAME));
        for (int i = 0; i < text.length() && out.length() < LONGEST_NAME; ) {
            int c = text.codePointAt(i);
            i += Character.charCount(c);
            if (Character.isISOControl(c) || Character.getType(c) == Character.FORMAT) {
                out.append(' ');
            } else if (out.length() + Character.charCount(c) <= LONGEST_NAME) {
                out.appendCodePoint(c);
            } else {
                break;
            }
        }
        String cleaned = out.toString().trim();
        return cleaned.isEmpty() ? fallback : cleaned;
    }

    /**
     * The print dialog's first choices: the PDF's paper, turned as its
     * pages are, when it is a standard size printers name (others leave
     * the printer's own). The print framework scales pages to the paper
     * chosen either way.
     */
    static PrintAttributes attributes(int widthMils, int heightMils) {
        PrintAttributes.Builder builder = new PrintAttributes.Builder();
        PrintAttributes.MediaSize size = standard(widthMils, heightMils);
        if (size != null) {
            builder.setMediaSize(widthMils > heightMils ? size.asLandscape() : size.asPortrait());
        }
        return builder.build();
    }

    private static final PrintAttributes.MediaSize[] STANDARD = {
        PrintAttributes.MediaSize.ISO_A4,
        PrintAttributes.MediaSize.NA_LETTER,
        PrintAttributes.MediaSize.ISO_A5,
        PrintAttributes.MediaSize.NA_LEGAL,
        PrintAttributes.MediaSize.ISO_A3,
        PrintAttributes.MediaSize.NA_TABLOID,
    };

    /** The standard paper within 1% of this size (either way up), or null. */
    static PrintAttributes.MediaSize standard(int widthMils, int heightMils) {
        if (widthMils <= 0 || heightMils <= 0) {
            return null;
        }
        int shorter = Math.min(widthMils, heightMils);
        int longer = Math.max(widthMils, heightMils);
        for (PrintAttributes.MediaSize size : STANDARD) {
            if (close(size.getWidthMils(), shorter) && close(size.getHeightMils(), longer)) {
                return size;
            }
        }
        return null;
    }

    private static boolean close(int expected, int actual) {
        return Math.abs(expected - actual) * 100L <= expected;
    }

    private static void closeQuietly(ParcelFileDescriptor pdf) {
        try {
            pdf.close();
        } catch (IOException | RuntimeException e) {
            // Nothing was written through it.
        }
    }

    /**
     * Showing the dialog, on the UI thread, for a worker thread that waits
     * for it to begin. If the UI thread doesn't get to it in time the
     * worker gives up, and it then doesn't show at all (the person would
     * have been told it failed).
     */
    private static final class Attempt implements Runnable {
        private static final int WAITING = 0;
        private static final int RUNNING = 1;
        private static final int ABANDONED = 2;

        private final PicachoActivity activity;
        private final ParcelFileDescriptor pdf;
        private final String name;
        private final String title;
        private final PrintAttributes attributes;
        private final AtomicInteger state = new AtomicInteger(WAITING);
        private final CountDownLatch done = new CountDownLatch(1);
        private volatile int outcome = FAILED;

        Attempt(PicachoActivity activity, ParcelFileDescriptor pdf, String name, String title,
                PrintAttributes attributes) {
            this.activity = activity;
            this.pdf = pdf;
            this.name = name;
            this.title = title;
            this.attributes = attributes;
        }

        @Override
        public void run() {
            if (!state.compareAndSet(WAITING, RUNNING)) {
                return;
            }
            try {
                outcome = show();
            } finally {
                done.countDown();
            }
        }

        private int show() {
            // Android doesn't start the dialog's activity over an app that
            // went to the background meanwhile: it would never show.
            if (activity.isFinishing() || activity.isDestroyed() || !activity.onScreen()) {
                closeQuietly(pdf);
                return NO_ACTIVITY;
            }
            PrintManager manager;
            try {
                manager = (PrintManager) activity.getSystemService(Context.PRINT_SERVICE);
            } catch (RuntimeException e) {
                manager = null;
            }
            if (manager == null) {
                closeQuietly(pdf);
                return UNAVAILABLE;
            }
            Adapter adapter = new Adapter(pdf, name);
            try {
                manager.print(title, adapter, attributes);
                return SHOWN;
            } catch (RuntimeException e) {
                // Printing turned off by a device policy, or the activity
                // went: the adapter was never handed over.
                Log.w(TAG, "the print dialog couldn't be shown", e);
                adapter.release();
                return FAILED;
            }
        }

        /** Gives up before the UI thread began: the PDF is let go here. */
        void abandon() {
            if (state.compareAndSet(WAITING, ABANDONED)) {
                closeQuietly(pdf);
            }
        }

        int await() {
            boolean interrupted = false;
            boolean ran;
            try {
                ran = done.await(START_WAIT_SECONDS, TimeUnit.SECONDS);
            } catch (InterruptedException e) {
                interrupted = true;
                ran = false;
            }
            if (!ran && state.compareAndSet(WAITING, ABANDONED)) {
                closeQuietly(pdf);
                if (interrupted) {
                    Thread.currentThread().interrupt();
                }
                return FAILED;
            }
            // Begun on the UI thread: it ends in a moment.
            while (true) {
                try {
                    done.await();
                    break;
                } catch (InterruptedException e) {
                    interrupted = true;
                }
            }
            if (interrupted) {
                Thread.currentThread().interrupt();
            }
            return outcome;
        }
    }

    /**
     * Hands the finished PDF to the print framework: it is laid out once
     * (the pages are the PDF's, whatever paper is chosen; the framework
     * fits them to it), and copied whole each time the dialog asks for it,
     * on a thread of its own so the UI thread never waits for the disk.
     */
    private static final class Adapter extends PrintDocumentAdapter {
        private final ParcelFileDescriptor pdf;
        private final String name;
        /**
         * One thread, in order, made when the dialog asks for the PDF and
         * let go when idle a while: a dialog left open holds none.
         */
        private final ThreadPoolExecutor copier = new ThreadPoolExecutor(0, 1, 30,
                TimeUnit.SECONDS, new LinkedBlockingQueue<>(),
                work -> new Thread(work, "picacho-print"));
        private final AtomicBoolean released = new AtomicBoolean();
        /** UI thread only. */
        private boolean laidOut;

        Adapter(ParcelFileDescriptor pdf, String name) {
            this.pdf = pdf;
            this.name = name;
        }

        @Override
        public void onLayout(PrintAttributes oldAttributes, PrintAttributes newAttributes,
                CancellationSignal cancel, LayoutResultCallback callback, Bundle extras) {
            if (cancel.isCanceled()) {
                callback.onLayoutCancelled();
                return;
            }
            PrintDocumentInfo info = new PrintDocumentInfo.Builder(name)
                    .setContentType(PrintDocumentInfo.CONTENT_TYPE_DOCUMENT)
                    .setPageCount(PrintDocumentInfo.PAGE_COUNT_UNKNOWN)
                    .build();
            // The content only changes the first time: other paper or
            // margins don't change the PDF.
            boolean changed = !laidOut;
            laidOut = true;
            callback.onLayoutFinished(info, changed);
        }

        @Override
        public void onWrite(PageRange[] pages, ParcelFileDescriptor destination,
                CancellationSignal cancel, WriteResultCallback callback) {
            try {
                copier.execute(() -> write(destination, cancel, callback));
            } catch (RejectedExecutionException e) {
                callback.onWriteFailed(null);
            }
        }

        /**
         * Copies the whole PDF into {@code destination}: the framework
         * picks the pages asked for from it. Reads by position, so no copy
         * depends on where the last one stopped.
         */
        private void write(ParcelFileDescriptor destination, CancellationSignal cancel,
                WriteResultCallback callback) {
            if (released.get()) {
                callback.onWriteFailed(null);
                return;
            }
            byte[] buffer = new byte[CHUNK];
            long offset = 0;
            try {
                FileDescriptor from = pdf.getFileDescriptor();
                FileDescriptor to = destination.getFileDescriptor();
                while (true) {
                    if (cancel.isCanceled()) {
                        callback.onWriteCancelled();
                        return;
                    }
                    int read = Os.pread(from, buffer, 0, buffer.length, offset);
                    if (read <= 0) {
                        break;
                    }
                    int written = 0;
                    while (written < read) {
                        int n = Os.write(to, buffer, written, read - written);
                        if (n <= 0) {
                            throw new IOException("the print framework took nothing");
                        }
                        written += n;
                    }
                    offset += read;
                }
                callback.onWriteFinished(new PageRange[] {PageRange.ALL_PAGES});
            } catch (ErrnoException | IOException | RuntimeException e) {
                if (cancel.isCanceled()) {
                    callback.onWriteCancelled();
                } else {
                    Log.w(TAG, "could not hand the PDF to the print framework", e);
                    callback.onWriteFailed(null);
                }
            }
        }

        @Override
        public void onFinish() {
            // After any copy still running: they run in order.
            try {
                copier.execute(this::release);
            } catch (RejectedExecutionException e) {
                release();
            }
            copier.shutdown();
        }

        /** Lets go of the PDF (once): its bytes go with the last descriptor. */
        void release() {
            if (released.compareAndSet(false, true)) {
                closeQuietly(pdf);
            }
            copier.shutdown();
        }
    }
}

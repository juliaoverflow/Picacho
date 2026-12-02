package tech.pinal.picacho;

import android.content.Context;
import android.content.pm.PackageManager;

import com.google.android.gms.common.ConnectionResult;
import com.google.android.gms.common.GoogleApiAvailability;
import com.google.mlkit.genai.common.DownloadCallback;
import com.google.mlkit.genai.common.FeatureStatus;
import com.google.mlkit.genai.common.GenAiException;
import com.google.mlkit.genai.summarization.Summarization;
import com.google.mlkit.genai.summarization.SummarizationRequest;
import com.google.mlkit.genai.summarization.SummarizationResult;
import com.google.mlkit.genai.summarization.Summarizer;
import com.google.mlkit.genai.summarization.SummarizerOptions;

import org.json.JSONObject;

import java.util.concurrent.ExecutionException;
import java.util.concurrent.Future;
import java.util.concurrent.Semaphore;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;

/**
 * Summarizing mail on the device with Gemini Nano, through ML Kit's GenAI
 * summarization, for Rust (src/android.rs, src/manage/summarize/system.rs).
 * The Play build only: the F-Droid build's Summarize (src/fdroid) has none,
 * so nothing of Google's is in it. Used only where Google Play services and
 * AICore (the system's Gemini Nano) are installed; ML Kit says per language
 * whether the phone's model writes it.
 *
 * ML Kit's summarizer has instructions of its own and takes none: it writes
 * one to three bullets in its own style, about text in the language it
 * writes (English, Japanese or Korean). Rust asks it only for what it can
 * do (`Service::handles`), and anything else goes to Picacho's own model.
 *
 * Called from Rust's background threads, never the main thread: each call
 * blocks until ML Kit answers, and every wait is bounded.
 */
final class Summarize {
    private Summarize() {}

    /** The system app that runs Gemini Nano. */
    private static final String AICORE = "com.google.android.aicore";

    /** How long ML Kit may take to say what it has. */
    private static final long STATUS_SECONDS = 10;
    /** How long fetching the summarization feature may take. */
    private static final long DOWNLOAD_MINUTES = 10;
    /** How long one summary may take. */
    private static final long SUMMARY_SECONDS = 150;
    /** The longest text summarized, in characters (Rust sends far less). */
    private static final int LONGEST_TEXT = 64 * 1024;
    /** The longest summary passed back, in characters (Rust cuts it shorter). */
    private static final int LONGEST_SUMMARY = 8 * 1024;

    /**
     * One summary at a time: Gemini Nano runs one inference at a time, and a
     * summary Rust stopped waiting for still runs to its end here.
     */
    private static final Semaphore RUNNING = new Semaphore(1);

    /** Whether Gemini Nano can be asked: Google Play services and AICore are installed. */
    public static boolean available(Context context) {
        try {
            if (GoogleApiAvailability.getInstance().isGooglePlayServicesAvailable(context)
                    != ConnectionResult.SUCCESS) {
                return false;
            }
            context.getPackageManager().getPackageInfo(AICORE, 0);
            return true;
        } catch (PackageManager.NameNotFoundException | RuntimeException e) {
            return false;
        }
    }

    /**
     * Answers a request (JSON): {"op": "status", "language"} with "ready"
     * (Gemini Nano summarizes in it now), "downloadable" (the system fetches
     * the summarization feature first) or "unsupported"; {"op": "version"}
     * with Gemini Nano's base model's name (summaries are kept per model);
     * {"op": "summarize", "language", "text", "input", "bullets"} with
     * {"summary": ...} or {"error": ...} (the summarization feature fetched
     * first where it isn't yet). Picacho's "instructions" aren't used here:
     * the text is the mail, read as an article or a conversation. Null where
     * it failed.
     */
    public static String request(Context context, String json) {
        try {
            JSONObject request = new JSONObject(json);
            Context app = context.getApplicationContext();
            switch (request.getString("op")) {
                case "status":
                    return status(app, request.getString("language"));
                case "version":
                    return version(app);
                case "summarize":
                    return summarize(app, request);
                default:
                    return null;
            }
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            return null;
        } catch (Exception e) {
            return null;
        }
    }

    /** ML Kit's language for a base language, or -1 where it has none. */
    private static int language(String tag) {
        switch (tag) {
            case "en":
                return SummarizerOptions.Language.ENGLISH;
            case "ja":
                return SummarizerOptions.Language.JAPANESE;
            case "ko":
                return SummarizerOptions.Language.KOREAN;
            default:
                return -1;
        }
    }

    /** The options for summaries in a base language, or null where ML Kit writes none. */
    private static SummarizerOptions options(Context context, String tag, int input, int bullets) {
        int language = language(tag);
        if (language < 0) {
            return null;
        }
        return SummarizerOptions.builder(context)
                .setInputType(input)
                .setOutputType(bullets)
                .setLanguage(language)
                .setLongInputAutoTruncationEnabled(true)
                .build();
    }

    /** What `future` gives within `time`; cancelled where it takes longer. */
    private static <T> T await(Future<T> future, long time, TimeUnit unit)
            throws ExecutionException, InterruptedException, TimeoutException {
        try {
            return future.get(time, unit);
        } catch (TimeoutException | InterruptedException e) {
            future.cancel(true);
            throw e;
        }
    }

    private static String status(Context context, String tag) throws Exception {
        SummarizerOptions options = options(context, tag,
                SummarizerOptions.InputType.ARTICLE, SummarizerOptions.OutputType.THREE_BULLETS);
        if (options == null) {
            return "unsupported";
        }
        Summarizer summarizer = Summarization.getClient(options);
        try {
            int status = await(summarizer.checkFeatureStatus(), STATUS_SECONDS, TimeUnit.SECONDS);
            switch (status) {
                case FeatureStatus.AVAILABLE:
                    return "ready";
                case FeatureStatus.DOWNLOADABLE:
                case FeatureStatus.DOWNLOADING:
                    return "downloadable";
                default:
                    return "unsupported";
            }
        } finally {
            summarizer.close();
        }
    }

    private static String version(Context context) throws Exception {
        SummarizerOptions options = options(context, "en",
                SummarizerOptions.InputType.ARTICLE, SummarizerOptions.OutputType.ONE_BULLET);
        Summarizer summarizer = Summarization.getClient(options);
        try {
            return await(summarizer.getBaseModelName(), STATUS_SECONDS, TimeUnit.SECONDS);
        } finally {
            summarizer.close();
        }
    }

    /** {"error": why}. */
    private static String error(String why) throws Exception {
        return new JSONObject().put("error", why).toString();
    }

    private static String summarize(Context context, JSONObject request) throws Exception {
        String text = request.getString("text");
        if (text.trim().isEmpty() || text.length() > LONGEST_TEXT) {
            return error("too-long");
        }
        int input = "conversation".equals(request.optString("input"))
                ? SummarizerOptions.InputType.CONVERSATION
                : SummarizerOptions.InputType.ARTICLE;
        int bullets;
        switch (request.optInt("bullets", 3)) {
            case 1:
                bullets = SummarizerOptions.OutputType.ONE_BULLET;
                break;
            case 2:
                bullets = SummarizerOptions.OutputType.TWO_BULLETS;
                break;
            default:
                bullets = SummarizerOptions.OutputType.THREE_BULLETS;
        }
        SummarizerOptions options = options(context, request.getString("language"), input, bullets);
        if (options == null) {
            return error("language");
        }
        if (!RUNNING.tryAcquire(SUMMARY_SECONDS, TimeUnit.SECONDS)) {
            return error("busy");
        }
        Summarizer summarizer = null;
        try {
            summarizer = Summarization.getClient(options);
            int status = await(summarizer.checkFeatureStatus(), STATUS_SECONDS, TimeUnit.SECONDS);
            if (status == FeatureStatus.UNAVAILABLE) {
                return error("unavailable");
            }
            if (status != FeatureStatus.AVAILABLE) {
                await(summarizer.downloadFeature(new DownloadCallback() {
                    @Override public void onDownloadStarted(long bytes) {}
                    @Override public void onDownloadProgress(long bytes) {}
                    @Override public void onDownloadCompleted() {}
                    @Override public void onDownloadFailed(GenAiException e) {}
                }), DOWNLOAD_MINUTES, TimeUnit.MINUTES);
            }
            SummarizationRequest summary = SummarizationRequest.builder(text).build();
            SummarizationResult result =
                    await(summarizer.runInference(summary), SUMMARY_SECONDS, TimeUnit.SECONDS);
            String written = result.getSummary();
            if (written == null || written.trim().isEmpty()) {
                return error("failed");
            }
            if (written.length() > LONGEST_SUMMARY) {
                written = written.substring(0, LONGEST_SUMMARY);
            }
            return new JSONObject().put("summary", written).toString();
        } catch (ExecutionException e) {
            return error(why(e.getCause()));
        } catch (TimeoutException e) {
            return error("failed");
        } finally {
            if (summarizer != null) {
                summarizer.close();
            }
            RUNNING.release();
        }
    }

    /** What an ML Kit failure means for Rust. */
    private static String why(Throwable cause) {
        if (!(cause instanceof GenAiException)) {
            return "failed";
        }
        switch (((GenAiException) cause).getErrorCode()) {
            case GenAiException.ErrorCode.REQUEST_TOO_LARGE:
                return "too-long";
            case GenAiException.ErrorCode.BUSY:
                return "busy";
            case GenAiException.ErrorCode.NOT_AVAILABLE:
            case GenAiException.ErrorCode.NOT_ENOUGH_DISK_SPACE:
            case GenAiException.ErrorCode.NEEDS_SYSTEM_UPDATE:
            case GenAiException.ErrorCode.AICORE_INCOMPATIBLE:
                return "unavailable";
            default:
                return "failed";
        }
    }
}

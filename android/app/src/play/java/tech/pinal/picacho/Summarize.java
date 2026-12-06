package tech.pinal.picacho;

import android.content.Context;
import android.content.pm.PackageManager;

import com.google.android.gms.common.ConnectionResult;
import com.google.android.gms.common.GoogleApiAvailability;
import com.google.mlkit.genai.common.DownloadCallback;
import com.google.mlkit.genai.common.FeatureStatus;
import com.google.mlkit.genai.common.GenAiException;
import com.google.mlkit.genai.prompt.Candidate;
import com.google.mlkit.genai.prompt.GenerateContentRequest;
import com.google.mlkit.genai.prompt.GenerateContentResponse;
import com.google.mlkit.genai.prompt.Generation;
import com.google.mlkit.genai.prompt.SystemInstruction;
import com.google.mlkit.genai.prompt.TextPart;
import com.google.mlkit.genai.prompt.java.GenerativeModelFutures;
import com.google.mlkit.genai.proofreading.Proofreader;
import com.google.mlkit.genai.proofreading.ProofreaderOptions;
import com.google.mlkit.genai.proofreading.Proofreading;
import com.google.mlkit.genai.proofreading.ProofreadingRequest;
import com.google.mlkit.genai.proofreading.ProofreadingResult;
import com.google.mlkit.genai.proofreading.ProofreadingSuggestion;
import com.google.mlkit.genai.rewriting.Rewriter;
import com.google.mlkit.genai.rewriting.RewriterOptions;
import com.google.mlkit.genai.rewriting.Rewriting;
import com.google.mlkit.genai.rewriting.RewritingRequest;
import com.google.mlkit.genai.rewriting.RewritingResult;
import com.google.mlkit.genai.rewriting.RewritingSuggestion;
import com.google.mlkit.genai.summarization.Summarization;
import com.google.mlkit.genai.summarization.SummarizationRequest;
import com.google.mlkit.genai.summarization.SummarizationResult;
import com.google.mlkit.genai.summarization.Summarizer;
import com.google.mlkit.genai.summarization.SummarizerOptions;

import org.json.JSONObject;

import java.util.List;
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
 * Writing help (src/manage/compose_assist) uses ML Kit's GenAI rewriting
 * (draft expansion as ELABORATE, tones as PROFESSIONAL, FRIENDLY and
 * SHORTEN) and proofreading, which take no instructions either and read
 * text of at most 256 tokens in English, Japanese, Korean, German, French,
 * Italian or Spanish; Rust sends only that, and the rest goes to Qwen3.
 * Suggested replies take Picacho's instructions, so they go through ML
 * Kit's GenAI Prompt API (Gemini Nano itself, with a system instruction
 * where the phone's model takes one), whose answer Rust checks is in the
 * message's language.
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
     * The longest text rewritten or proofread, in characters: ML Kit reads at
     * most 256 tokens, and Rust sends no more.
     */
    private static final int LONGEST_WRITING = 4 * 1024;
    /** The longest rewritten or proofread text passed back, in characters. */
    private static final int LONGEST_WRITTEN = 16 * 1024;
    /** The longest prompt text (the fenced message), in characters; Rust sends less. */
    private static final int LONGEST_PROMPT = 32 * 1024;
    /** The longest instructions, in characters; Picacho's are about 2 Ki. */
    private static final int LONGEST_INSTRUCTIONS = 8 * 1024;
    /** The most tokens a prompt's answer is asked for, whatever Rust says. */
    private static final int LONGEST_ANSWER = 512;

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
     * the text is the mail, read as an article or a conversation. With a
     * "feature" ("rewrite" or "proofread"), "status" is about that feature;
     * {"op": "rewrite", "language", "text", "style"} and {"op": "proofread",
     * "language", "text"} answer {"text": ...} or {"error": ...}; so does
     * {"op": "prompt", "instructions", "text", "max_tokens", "temperature",
     * "seed"} (feature "prompt": Gemini Nano through the Prompt API). Null
     * where it failed.
     */
    public static String request(Context context, String json) {
        try {
            JSONObject request = new JSONObject(json);
            Context app = context.getApplicationContext();
            switch (request.getString("op")) {
                case "status":
                    switch (request.optString("feature")) {
                        case "rewrite":
                            return writingStatus(app, request.getString("language"), false);
                        case "proofread":
                            return writingStatus(app, request.getString("language"), true);
                        case "prompt":
                            return promptStatus(app);
                        default:
                            return status(app, request.getString("language"));
                    }
                case "version":
                    return version(app);
                case "summarize":
                    return summarize(app, request);
                case "rewrite":
                    return rewrite(app, request);
                case "proofread":
                    return proofread(app, request);
                case "prompt":
                    return prompt(request);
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

    /**
     * ML Kit's rewriting and proofreading language for a base language, or -1
     * where it has none. Both features number their languages alike.
     */
    private static int writingLanguage(String tag) {
        switch (tag) {
            case "en":
                return RewriterOptions.Language.ENGLISH;
            case "ja":
                return RewriterOptions.Language.JAPANESE;
            case "ko":
                return RewriterOptions.Language.KOREAN;
            case "de":
                return RewriterOptions.Language.GERMAN;
            case "fr":
                return RewriterOptions.Language.FRENCH;
            case "it":
                return RewriterOptions.Language.ITALIAN;
            case "es":
                return RewriterOptions.Language.SPANISH;
            default:
                return -1;
        }
    }

    /** ML Kit's rewriting style for Rust's name of it, or -1 for one it hasn't. */
    private static int style(String name) {
        switch (name) {
            case "elaborate":
                return RewriterOptions.OutputType.ELABORATE;
            case "professional":
                return RewriterOptions.OutputType.PROFESSIONAL;
            case "friendly":
                return RewriterOptions.OutputType.FRIENDLY;
            case "shorten":
                return RewriterOptions.OutputType.SHORTEN;
            default:
                return -1;
        }
    }

    private static Rewriter rewriter(Context context, int language, int style) {
        return Rewriting.getClient(RewriterOptions.builder(context)
                .setLanguage(language)
                .setOutputType(style)
                .build());
    }

    private static Proofreader proofreader(Context context, int language) {
        return Proofreading.getClient(ProofreaderOptions.builder(context)
                .setInputType(ProofreaderOptions.InputType.KEYBOARD)
                .setLanguage(language)
                .build());
    }

    /** What a feature's status means for Rust. */
    private static String statusName(int status) {
        switch (status) {
            case FeatureStatus.AVAILABLE:
                return "ready";
            case FeatureStatus.DOWNLOADABLE:
            case FeatureStatus.DOWNLOADING:
                return "downloadable";
            default:
                return "unsupported";
        }
    }

    /** Whether Gemini Nano rewrites (or proofreads) text in a base language. */
    private static String writingStatus(Context context, String tag, boolean proofreading)
            throws Exception {
        int language = writingLanguage(tag);
        if (language < 0) {
            return "unsupported";
        }
        if (proofreading) {
            Proofreader proofreader = proofreader(context, language);
            try {
                return statusName(await(proofreader.checkFeatureStatus(),
                        STATUS_SECONDS, TimeUnit.SECONDS));
            } finally {
                proofreader.close();
            }
        }
        Rewriter rewriter = rewriter(context, language, RewriterOptions.OutputType.REPHRASE);
        try {
            return statusName(await(rewriter.checkFeatureStatus(),
                    STATUS_SECONDS, TimeUnit.SECONDS));
        } finally {
            rewriter.close();
        }
    }

    /** The text to rewrite or proofread, or null where it is empty or too long. */
    private static String writingText(JSONObject request) throws Exception {
        String text = request.getString("text");
        if (text.trim().isEmpty() || text.length() > LONGEST_WRITING) {
            return null;
        }
        return text;
    }

    /** {"text": written}, cut to `LONGEST_WRITTEN`, or an error where it's empty. */
    private static String written(String text) throws Exception {
        if (text == null || text.trim().isEmpty()) {
            return error("failed");
        }
        if (text.length() > LONGEST_WRITTEN) {
            text = text.substring(0, LONGEST_WRITTEN);
        }
        return new JSONObject().put("text", text).toString();
    }

    /** A download callback that only waits: progress is the future's. */
    private static DownloadCallback quietly() {
        return new DownloadCallback() {
            @Override public void onDownloadStarted(long bytes) {}
            @Override public void onDownloadProgress(long bytes) {}
            @Override public void onDownloadCompleted() {}
            @Override public void onDownloadFailed(GenAiException e) {}
        };
    }

    private static String rewrite(Context context, JSONObject request) throws Exception {
        String text = writingText(request);
        if (text == null) {
            return error("too-long");
        }
        int language = writingLanguage(request.getString("language"));
        if (language < 0) {
            return error("language");
        }
        int style = style(request.optString("style"));
        if (style < 0) {
            return error("failed");
        }
        if (!RUNNING.tryAcquire(SUMMARY_SECONDS, TimeUnit.SECONDS)) {
            return error("busy");
        }
        Rewriter rewriter = null;
        try {
            rewriter = rewriter(context, language, style);
            int status = await(rewriter.checkFeatureStatus(), STATUS_SECONDS, TimeUnit.SECONDS);
            if (status == FeatureStatus.UNAVAILABLE) {
                return error("unavailable");
            }
            if (status != FeatureStatus.AVAILABLE) {
                await(rewriter.downloadFeature(quietly()), DOWNLOAD_MINUTES, TimeUnit.MINUTES);
            }
            RewritingResult result = await(
                    rewriter.runInference(RewritingRequest.builder(text).build()),
                    SUMMARY_SECONDS, TimeUnit.SECONDS);
            List<RewritingSuggestion> suggestions = result.getResults();
            if (suggestions == null || suggestions.isEmpty()) {
                return error("failed");
            }
            return written(suggestions.get(0).getText());
        } catch (ExecutionException e) {
            return error(why(e.getCause()));
        } catch (TimeoutException e) {
            return error("failed");
        } finally {
            if (rewriter != null) {
                rewriter.close();
            }
            RUNNING.release();
        }
    }

    private static String proofread(Context context, JSONObject request) throws Exception {
        String text = writingText(request);
        if (text == null) {
            return error("too-long");
        }
        int language = writingLanguage(request.getString("language"));
        if (language < 0) {
            return error("language");
        }
        if (!RUNNING.tryAcquire(SUMMARY_SECONDS, TimeUnit.SECONDS)) {
            return error("busy");
        }
        Proofreader proofreader = null;
        try {
            proofreader = proofreader(context, language);
            int status =
                    await(proofreader.checkFeatureStatus(), STATUS_SECONDS, TimeUnit.SECONDS);
            if (status == FeatureStatus.UNAVAILABLE) {
                return error("unavailable");
            }
            if (status != FeatureStatus.AVAILABLE) {
                await(proofreader.downloadFeature(quietly()), DOWNLOAD_MINUTES,
                        TimeUnit.MINUTES);
            }
            ProofreadingResult result = await(
                    proofreader.runInference(ProofreadingRequest.builder(text).build()),
                    SUMMARY_SECONDS, TimeUnit.SECONDS);
            List<ProofreadingSuggestion> suggestions = result.getResults();
            // No suggestion: nothing to correct.
            if (suggestions == null || suggestions.isEmpty()) {
                return written(text);
            }
            return written(suggestions.get(0).getText());
        } catch (ExecutionException e) {
            return error(why(e.getCause()));
        } catch (TimeoutException e) {
            return error("failed");
        } finally {
            if (proofreader != null) {
                proofreader.close();
            }
            RUNNING.release();
        }
    }

    /** Gemini Nano through the Prompt API. */
    private static GenerativeModelFutures promptModel() {
        return GenerativeModelFutures.from(Generation.INSTANCE.getClient());
    }

    /** Whether Gemini Nano takes prompts: "ready", "downloadable" or "unsupported". */
    private static String promptStatus(Context context) throws Exception {
        GenerativeModelFutures model = promptModel();
        try {
            return statusName(await(model.checkStatus(), STATUS_SECONDS, TimeUnit.SECONDS));
        } finally {
            model.getGenerativeModel().close();
        }
    }

    /**
     * Gemini Nano's answer to Picacho's instructions about the text (the
     * fenced message): a system instruction where the phone's model takes
     * one, else the instructions written before the text. No tools, one
     * candidate, and only the text is passed back.
     */
    private static String prompt(JSONObject request) throws Exception {
        String instructions = request.getString("instructions");
        String text = request.getString("text");
        if (text.trim().isEmpty() || text.length() > LONGEST_PROMPT
                || instructions.length() > LONGEST_INSTRUCTIONS) {
            return error("too-long");
        }
        int maxTokens = Math.max(16, Math.min(request.optInt("max_tokens", 256), LONGEST_ANSWER));
        float temperature =
                (float) Math.max(0.0, Math.min(request.optDouble("temperature", 0.7), 1.5));
        int seed = request.optInt("seed", 0);
        if (!RUNNING.tryAcquire(SUMMARY_SECONDS, TimeUnit.SECONDS)) {
            return error("busy");
        }
        GenerativeModelFutures model = null;
        try {
            model = promptModel();
            int status = await(model.checkStatus(), STATUS_SECONDS, TimeUnit.SECONDS);
            if (status == FeatureStatus.UNAVAILABLE) {
                return error("unavailable");
            }
            if (status != FeatureStatus.AVAILABLE) {
                await(model.download(quietly()), DOWNLOAD_MINUTES, TimeUnit.MINUTES);
            }
            boolean system = Boolean.TRUE.equals(
                    await(model.isSystemPromptAvailable(), STATUS_SECONDS, TimeUnit.SECONDS));
            GenerateContentRequest.Builder builder = system
                    ? new GenerateContentRequest.Builder(
                            new SystemInstruction(instructions), new TextPart(text))
                    : new GenerateContentRequest.Builder(
                            new TextPart(instructions + "\n\n" + text));
            builder.setTemperature(temperature);
            builder.setMaxOutputTokens(maxTokens);
            builder.setCandidateCount(1);
            builder.setSeed(seed);
            GenerateContentResponse response =
                    await(model.generateContent(builder.build()), SUMMARY_SECONDS, TimeUnit.SECONDS);
            List<Candidate> candidates = response.getCandidates();
            if (candidates == null || candidates.isEmpty()) {
                return error("failed");
            }
            Candidate candidate = candidates.get(0);
            // Cut short at the token limit: half a rewritten draft would
            // replace a whole one, so Rust tries the next model instead.
            Integer finish = candidate.getFinishReason();
            if (finish != null && finish == Candidate.FinishReason.MAX_TOKENS) {
                return error("too-long");
            }
            return written(candidate.getText());
        } catch (ExecutionException e) {
            return error(why(e.getCause()));
        } catch (TimeoutException e) {
            return error("failed");
        } finally {
            if (model != null) {
                model.getGenerativeModel().close();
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

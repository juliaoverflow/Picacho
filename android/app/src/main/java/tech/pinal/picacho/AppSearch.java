package tech.pinal.picacho;

import android.annotation.SuppressLint;
import android.annotation.TargetApi;
import android.app.appsearch.AppSearchBatchResult;
import android.app.appsearch.AppSearchManager;
import android.app.appsearch.AppSearchResult;
import android.app.appsearch.AppSearchSchema;
import android.app.appsearch.AppSearchSession;
import android.app.appsearch.BatchResultCallback;
import android.app.appsearch.GenericDocument;
import android.app.appsearch.GetSchemaResponse;
import android.app.appsearch.PutDocumentsRequest;
import android.app.appsearch.RemoveByDocumentIdRequest;
import android.app.appsearch.SearchResult;
import android.app.appsearch.SearchResults;
import android.app.appsearch.SearchSpec;
import android.app.appsearch.SetSchemaRequest;
import android.app.appsearch.SetSchemaResponse;
import android.app.appsearch.StorageInfo;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.os.Build;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.SecureRandom;
import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.function.Consumer;

/**
 * Mail in the phone's search: AppSearch (Android 12 and later), for Rust
 * (src/android.rs, src/manage/system_search/app_search.rs).
 *
 * Each message is a document in Picacho's own AppSearch database, of a
 * schema type the system's search surfaces may show ({@code
 * setSchemaTypeDisplayedBySystem}): its subject, people and text, and the
 * way to open it, as schema.org's Thing has it (Jetpack's built-in types):
 * {@code url} and a {@code potentialActions} entry whose {@code uri} is an
 * {@code intent:} URI. That intent starts Picacho's launcher entry with
 * {@link #ACTION_OPEN}, the message's {@code picacho://widget/message} link
 * and this install's search key ({@link #resultOf}), so other apps can't
 * have Picacho open things through it. Turning it off (or clearing it)
 * removes every document and makes a new key.
 *
 * Called from Rust's background thread, never the main thread: each call
 * blocks until AppSearch answers (at most a minute per step). Answers are
 * JSON; a failure is {"error": "..."}.
 */
final class AppSearch {
    /** The action of a search result's intent (see the launcher entry's filter). */
    static final String ACTION_OPEN = "tech.pinal.picacho.action.OPEN_SEARCH_RESULT";
    /** The message's {@code picacho://widget/message} link. */
    static final String EXTRA_LINK = "tech.pinal.picacho.SEARCH_LINK";
    /** This install's search key: only results Picacho made carry it. */
    static final String EXTRA_KEY = "tech.pinal.picacho.SEARCH_KEY";
    /** Only a message's view is opened from a search result. */
    private static final String LINK_PREFIX = "picacho://widget/message?";
    private static final int MAX_LINK = 4096;
    /** The launcher entry (the manifest's exported activity-alias). */
    private static final String LAUNCHER = "android.app.NativeActivity";
    private static final String PREFERENCES = "app_search";
    private static final String KEY = "search_key";

    private AppSearch() {}

    /** Whether this phone has AppSearch: Android 12 or later, with the service. */
    public static boolean available(Context context) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) {
            return false;
        }
        try {
            return Index.available(context);
        } catch (RuntimeException | LinkageError e) {
            return false;
        }
    }

    /**
     * Answers a request (JSON, see app_search.rs): "prepare", "apply",
     * "clear" or "count". Never throws.
     */
    public static String request(Context context, String json) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) {
            return error("AppSearch needs Android 12 or later");
        }
        try {
            return Index.request(context.getApplicationContext(), new JSONObject(json)).toString();
        } catch (Exception | LinkageError e) {
            return error(describe(e));
        }
    }

    /**
     * The message link a search result's {@code intent} opens, when it is
     * one Picacho made (its action, a message link, this install's key);
     * otherwise null.
     */
    static String resultOf(Context context, Intent intent) {
        if (intent == null
                || (intent.getFlags() & Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) != 0) {
            return null;
        }
        String link;
        String given;
        try {
            if (!ACTION_OPEN.equals(intent.getAction())) {
                return null;
            }
            link = intent.getStringExtra(EXTRA_LINK);
            given = intent.getStringExtra(EXTRA_KEY);
        } catch (RuntimeException e) {
            // A malformed extra from elsewhere.
            return null;
        }
        if (link == null || link.length() > MAX_LINK || !link.startsWith(LINK_PREFIX)
                || link.indexOf('\n') >= 0 || link.indexOf('\r') >= 0) {
            return null;
        }
        String key = existingKey(context);
        if (given == null || key == null
                || !MessageDigest.isEqual(
                        given.getBytes(StandardCharsets.UTF_8),
                        key.getBytes(StandardCharsets.UTF_8))) {
            return null;
        }
        return link;
    }

    private static SharedPreferences prefs(Context context) {
        return context.getApplicationContext().getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE);
    }

    /** The search key, or null where none was made (nothing was indexed). */
    private static synchronized String existingKey(Context context) {
        String key = prefs(context).getString(KEY, null);
        return key == null || key.isEmpty() ? null : key;
    }

    /**
     * The search key, made on first use (the first message indexed).
     * Written at once: a result may be chosen as soon as it's indexed.
     */
    @SuppressLint("ApplySharedPref")
    static synchronized String key(Context context) {
        String key = existingKey(context);
        if (key == null) {
            byte[] random = new byte[32];
            new SecureRandom().nextBytes(random);
            StringBuilder hex = new StringBuilder(64);
            for (byte b : random) {
                hex.append(String.format("%02x", b));
            }
            key = hex.toString();
            prefs(context).edit().putString(KEY, key).commit();
        }
        return key;
    }

    /** Forgets the search key: results indexed with it no longer open anything. */
    @SuppressLint("ApplySharedPref")
    private static synchronized void forgetKey(Context context) {
        prefs(context).edit().remove(KEY).commit();
    }

    /** The {@code intent:} URI a search result opens {@code link} with. */
    static String openUri(Context context, String link) {
        Intent open = new Intent(ACTION_OPEN)
                .setComponent(new ComponentName(context.getPackageName(), LAUNCHER))
                .putExtra(EXTRA_LINK, link)
                .putExtra(EXTRA_KEY, key(context));
        return open.toUri(Intent.URI_INTENT_SCHEME);
    }

    private static String error(String message) {
        try {
            return new JSONObject().put("error", message == null ? "" : message).toString();
        } catch (JSONException e) {
            return "{\"error\":\"\"}";
        }
    }

    private static String describe(Throwable e) {
        if (e instanceof ExecutionException && e.getCause() != null) {
            e = e.getCause();
        }
        String message = e.getMessage();
        return message == null || message.isEmpty() ? e.getClass().getSimpleName() : message;
    }

    /** An AppSearch call that answered with a failure. */
    private static final class Failure extends Exception {
        final int code;

        Failure(int code, String message) {
            super(message == null || message.isEmpty() ? "AppSearch error " + code : message);
            this.code = code;
        }
    }

    /** The AppSearch calls themselves: loaded only on Android 12 and later. */
    @TargetApi(Build.VERSION_CODES.S)
    private static final class Index {
        private static final String DATABASE = "picacho-mail";
        /** Messages. */
        private static final String EMAIL = "Email";
        /** Jetpack's built-in type for a way to open a document. */
        private static final String ACTION = "builtin:PotentialAction";
        /** Raised whenever the types change: everything is given again. */
        private static final int VERSION = 1;
        private static final long WAIT_SECONDS = 60;
        /**
         * The most text one put call carries, in characters, well under
         * Binder's transaction limit (1 MB, shared by the process).
         */
        private static final int MAX_PUT_CHARS = 96 * 1024;
        private static final int MAX_TITLE = 1000;
        private static final int MAX_DESCRIPTION = 1000;
        private static final int MAX_TEXT = 64 * 1024;
        private static final int MAX_PEOPLE = 100;
        private static final int MAX_PERSON = 320;
        private static final int MAX_NAME = 512;
        private static final int MAX_DOCUMENTS = 1000;

        /** Where AppSearch's answers arrive. */
        private static final ExecutorService EXECUTOR = Executors.newSingleThreadExecutor(r -> {
            Thread thread = new Thread(r, "picacho-appsearch");
            thread.setDaemon(true);
            return thread;
        });

        private static AppSearchSession session;
        /** The session's database has Picacho's types (checked once per session). */
        private static boolean ready;

        private Index() {}

        static boolean available(Context context) {
            return context.getSystemService(AppSearchManager.class) != null;
        }

        static synchronized JSONObject request(Context context, JSONObject request) throws Exception {
            try {
                switch (request.getString("op")) {
                    case "prepare":
                        return new JSONObject().put("lost", prepare(context));
                    case "apply":
                        return apply(context, request);
                    case "clear":
                        clear(context);
                        return new JSONObject();
                    case "count":
                        return new JSONObject().put("count", count(context));
                    default:
                        throw new IllegalArgumentException("unknown request");
                }
            } catch (Exception e) {
                if (!(e instanceof JSONException) && !(e instanceof IllegalArgumentException)) {
                    // Timed out, failed or the service went away: a new
                    // session (and a fresh look at the types) next time.
                    close();
                }
                throw e;
            }
        }

        private static void close() {
            if (session != null) {
                try {
                    session.close();
                } catch (RuntimeException e) {
                    // Closing a session whose service is gone.
                }
            }
            session = null;
            ready = false;
        }

        private static <T> T await(Consumer<Consumer<AppSearchResult<T>>> call) throws Exception {
            CompletableFuture<AppSearchResult<T>> answer = new CompletableFuture<>();
            call.accept(answer::complete);
            AppSearchResult<T> result = answer.get(WAIT_SECONDS, TimeUnit.SECONDS);
            if (!result.isSuccess()) {
                throw new Failure(result.getResultCode(), result.getErrorMessage());
            }
            return result.getResultValue();
        }

        private static <V> AppSearchBatchResult<String, V> awaitBatch(
                Consumer<BatchResultCallback<String, V>> call) throws Exception {
            CompletableFuture<AppSearchBatchResult<String, V>> answer = new CompletableFuture<>();
            call.accept(new BatchResultCallback<String, V>() {
                @Override
                public void onResult(AppSearchBatchResult<String, V> result) {
                    answer.complete(result);
                }

                @Override
                public void onSystemError(Throwable error) {
                    answer.completeExceptionally(error);
                }
            });
            return answer.get(WAIT_SECONDS, TimeUnit.SECONDS);
        }

        private static AppSearchSession session(Context context) throws Exception {
            if (session == null) {
                AppSearchManager manager = context.getSystemService(AppSearchManager.class);
                if (manager == null) {
                    throw new IllegalStateException("AppSearch isn't available");
                }
                AppSearchManager.SearchContext database =
                        new AppSearchManager.SearchContext.Builder(DATABASE).build();
                session = await(done -> manager.createSearchSession(database, EXECUTOR, done));
                ready = false;
            }
            return session;
        }

        /**
         * Makes sure the database has Picacho's types. Returns whether they
         * had to be set (a first use, a new version, or the database was
         * emptied by the system), in which case nothing Picacho gave before
         * is there.
         */
        private static boolean prepare(Context context) throws Exception {
            AppSearchSession s = session(context);
            if (ready) {
                return false;
            }
            GetSchemaResponse current = await(done -> s.getSchema(EXECUTOR, done));
            boolean ours = false;
            if (current.getVersion() == VERSION) {
                for (AppSearchSchema schema : current.getSchemas()) {
                    if (EMAIL.equals(schema.getSchemaType())) {
                        ours = true;
                    }
                }
            }
            if (!ours) {
                SetSchemaRequest types = new SetSchemaRequest.Builder()
                        .addSchemas(actionSchema(), emailSchema())
                        .setSchemaTypeDisplayedBySystem(EMAIL, true)
                        .setForceOverride(true)
                        .setVersion(VERSION)
                        .build();
                Index.<SetSchemaResponse>await(
                        done -> s.setSchema(types, EXECUTOR, EXECUTOR, done));
            }
            ready = true;
            return !ours;
        }

        private static AppSearchSchema.StringPropertyConfig text(
                String name, boolean indexed, int cardinality) {
            return new AppSearchSchema.StringPropertyConfig.Builder(name)
                    .setCardinality(cardinality)
                    .setIndexingType(indexed
                            ? AppSearchSchema.StringPropertyConfig.INDEXING_TYPE_PREFIXES
                            : AppSearchSchema.StringPropertyConfig.INDEXING_TYPE_NONE)
                    .setTokenizerType(indexed
                            ? AppSearchSchema.StringPropertyConfig.TOKENIZER_TYPE_PLAIN
                            : AppSearchSchema.StringPropertyConfig.TOKENIZER_TYPE_NONE)
                    .build();
        }

        private static AppSearchSchema actionSchema() {
            int optional = AppSearchSchema.PropertyConfig.CARDINALITY_OPTIONAL;
            return new AppSearchSchema.Builder(ACTION)
                    .addProperty(text("name", false, optional))
                    .addProperty(text("description", false, optional))
                    .addProperty(text("uri", false, optional))
                    .build();
        }

        private static AppSearchSchema emailSchema() {
            int optional = AppSearchSchema.PropertyConfig.CARDINALITY_OPTIONAL;
            int repeated = AppSearchSchema.PropertyConfig.CARDINALITY_REPEATED;
            return new AppSearchSchema.Builder(EMAIL)
                    // Thing's: the subject, a preview, the way to open it.
                    .addProperty(text("name", true, optional))
                    .addProperty(text("description", false, optional))
                    .addProperty(text("url", false, optional))
                    .addProperty(new AppSearchSchema.DocumentPropertyConfig.Builder(
                                    "potentialActions", ACTION)
                            .setCardinality(repeated)
                            .setShouldIndexNestedProperties(false)
                            .build())
                    // The message's: its people and text, and when it was sent.
                    .addProperty(text("from", true, repeated))
                    .addProperty(text("to", true, repeated))
                    .addProperty(text("text", true, optional))
                    .addProperty(new AppSearchSchema.LongPropertyConfig.Builder("dateSent")
                            .setCardinality(optional)
                            .build())
                    .build();
        }

        private static String clip(String value, int max) {
            if (value == null) {
                return "";
            }
            if (value.length() <= max) {
                return value;
            }
            int end = max;
            // Not between the halves of a surrogate pair.
            if (Character.isHighSurrogate(value.charAt(end - 1))) {
                end--;
            }
            return value.substring(0, end);
        }

        private static String[] strings(JSONArray values, int count, int max) {
            if (values == null) {
                return new String[0];
            }
            List<String> out = new ArrayList<>();
            for (int i = 0; i < values.length() && out.size() < count; i++) {
                String value = clip(values.optString(i, ""), max).trim();
                if (!value.isEmpty()) {
                    out.add(value);
                }
            }
            return out.toArray(new String[0]);
        }

        /** A message to put, and what it costs to send. */
        private static final class Put {
            final String namespace;
            final String id;
            final GenericDocument document;
            final long created;
            final int size;

            Put(String namespace, String id, GenericDocument document, long created, int size) {
                this.namespace = namespace;
                this.id = id;
                this.document = document;
                this.created = created;
                this.size = size;
            }
        }

        /** One message as a document; null where it can't be one. */
        private static Put document(Context context, JSONObject m) {
            String namespace = clip(m.optString("namespace", ""), MAX_NAME);
            String id = clip(m.optString("id", ""), MAX_NAME);
            String link = m.optString("link", "");
            if (namespace.isEmpty() || id.isEmpty() || link.length() > MAX_LINK
                    || !link.startsWith(LINK_PREFIX)) {
                return null;
            }
            String title = clip(m.optString("name", ""), MAX_TITLE);
            String description = clip(m.optString("description", ""), MAX_DESCRIPTION);
            String body = clip(m.optString("text", ""), MAX_TEXT);
            String[] from = strings(m.optJSONArray("from"), MAX_PEOPLE, MAX_PERSON);
            String[] to = strings(m.optJSONArray("to"), MAX_PEOPLE, MAX_PERSON);
            long date = Math.max(0, m.optLong("date", 0));
            String uri = openUri(context, link);
            GenericDocument open = new GenericDocument.Builder<>(namespace, "open", ACTION)
                    .setPropertyString("name", "open")
                    .setPropertyString("uri", uri)
                    .build();
            GenericDocument.Builder<?> b = new GenericDocument.Builder<>(namespace, id, EMAIL);
            // Never expires: mail stays as long as it's here.
            b.setTtlMillis(0);
            if (date > 0) {
                b.setCreationTimestampMillis(date);
                b.setPropertyLong("dateSent", date);
            }
            if (!title.isEmpty()) {
                b.setPropertyString("name", title);
            }
            if (!description.isEmpty()) {
                b.setPropertyString("description", description);
            }
            if (!body.isEmpty()) {
                b.setPropertyString("text", body);
            }
            if (from.length > 0) {
                b.setPropertyString("from", from);
            }
            if (to.length > 0) {
                b.setPropertyString("to", to);
            }
            b.setPropertyString("url", uri);
            b.setPropertyDocument("potentialActions", open);
            int size = title.length() + description.length() + body.length() + 2 * uri.length() + 256;
            for (String p : from) {
                size += p.length();
            }
            for (String p : to) {
                size += p.length();
            }
            return new Put(namespace, id, b.build(), date, size);
        }

        private static JSONObject ref(String namespace, String id) throws JSONException {
            return new JSONObject().put("namespace", namespace).put("id", id);
        }

        /**
         * Removes, then puts, the documents {@code request} lists. Answers
         * {"refused": [...], "evicted": [...], "lost": bool}: the messages
         * that couldn't be put (AppSearch full, or not a document), and
         * older ones taken out to make room for newer.
         */
        private static JSONObject apply(Context context, JSONObject request) throws Exception {
            boolean lost = prepare(context);
            AppSearchSession s = session(context);
            JSONArray remove = request.optJSONArray("remove");
            Map<String, List<String>> gone = new LinkedHashMap<>();
            if (remove != null) {
                if (remove.length() > MAX_DOCUMENTS) {
                    throw new IllegalArgumentException("too many documents");
                }
                for (int i = 0; i < remove.length(); i++) {
                    JSONObject r = remove.getJSONObject(i);
                    String namespace = r.optString("namespace", "");
                    String id = r.optString("id", "");
                    if (!namespace.isEmpty() && !id.isEmpty()) {
                        gone.computeIfAbsent(namespace, k -> new ArrayList<>()).add(id);
                    }
                }
            }
            remove(s, gone);

            JSONArray refused = new JSONArray();
            JSONArray evicted = new JSONArray();
            JSONArray put = request.optJSONArray("put");
            List<Put> puts = new ArrayList<>();
            if (put != null) {
                if (put.length() > MAX_DOCUMENTS) {
                    throw new IllegalArgumentException("too many documents");
                }
                for (int i = 0; i < put.length(); i++) {
                    JSONObject m = put.getJSONObject(i);
                    Put p = document(context, m);
                    if (p == null) {
                        refused.put(ref(m.optString("namespace", ""), m.optString("id", "")));
                    } else {
                        puts.add(p);
                    }
                }
            }
            List<Put> full = new ArrayList<>();
            put(s, puts, full, refused);
            if (!full.isEmpty()) {
                List<Put> retry = evict(s, full, evicted);
                List<Put> stillFull = new ArrayList<>();
                put(s, retry, stillFull, refused);
                for (Put p : full) {
                    if (!retry.contains(p)) {
                        stillFull.add(p);
                    }
                }
                for (Put p : stillFull) {
                    refused.put(ref(p.namespace, p.id));
                }
            }
            return new JSONObject()
                    .put("refused", refused)
                    .put("evicted", evicted)
                    .put("lost", lost);
        }

        private static void remove(AppSearchSession s, Map<String, List<String>> gone) throws Exception {
            for (Map.Entry<String, List<String>> e : gone.entrySet()) {
                RemoveByDocumentIdRequest ids = new RemoveByDocumentIdRequest.Builder(e.getKey())
                        .addIds(e.getValue())
                        .build();
                AppSearchBatchResult<String, Void> result =
                        awaitBatch(done -> s.remove(ids, EXECUTOR, done));
                for (AppSearchResult<Void> failure : result.getFailures().values()) {
                    // Already gone is as good as removed.
                    if (failure.getResultCode() != AppSearchResult.RESULT_NOT_FOUND) {
                        throw new Failure(failure.getResultCode(), failure.getErrorMessage());
                    }
                }
            }
        }

        /**
         * Puts {@code puts}, a Binder-sized part at a time. Those AppSearch
         * has no room for go to {@code full}; those it won't take as they
         * are, to {@code refused}. Any other failure (I/O, the service) is
         * thrown, and the batch is tried again later.
         */
        private static void put(AppSearchSession s, List<Put> puts, List<Put> full, JSONArray refused)
                throws Exception {
            int start = 0;
            while (start < puts.size()) {
                int end = start;
                int size = 0;
                while (end < puts.size() && (end == start || size + puts.get(end).size <= MAX_PUT_CHARS)) {
                    size += puts.get(end).size;
                    end++;
                }
                List<Put> part = puts.subList(start, end);
                PutDocumentsRequest.Builder request = new PutDocumentsRequest.Builder();
                for (Put p : part) {
                    request.addGenericDocuments(p.document);
                }
                PutDocumentsRequest documents = request.build();
                AppSearchBatchResult<String, Void> result =
                        awaitBatch(done -> s.put(documents, EXECUTOR, done));
                Map<String, AppSearchResult<Void>> failures = result.getFailures();
                if (!failures.isEmpty()) {
                    for (Put p : part) {
                        AppSearchResult<Void> failure = failures.get(p.id);
                        if (failure == null) {
                            continue;
                        }
                        switch (failure.getResultCode()) {
                            case AppSearchResult.RESULT_OUT_OF_SPACE:
                                full.add(p);
                                break;
                            case AppSearchResult.RESULT_INVALID_ARGUMENT:
                                refused.put(ref(p.namespace, p.id));
                                break;
                            default:
                                throw new Failure(failure.getResultCode(), failure.getErrorMessage());
                        }
                    }
                }
                start = end;
            }
        }

        /**
         * Makes room for the newest of {@code full} by taking out the
         * oldest messages AppSearch has, where they are older. Returns the
         * messages to put again; those taken out go to {@code evicted}.
         */
        private static List<Put> evict(AppSearchSession s, List<Put> full, JSONArray evicted)
                throws Exception {
            List<Put> newest = new ArrayList<>(full);
            newest.sort((a, b) -> Long.compare(b.created, a.created));
            SearchSpec spec = new SearchSpec.Builder()
                    .addFilterSchemas(EMAIL)
                    .setRankingStrategy(SearchSpec.RANKING_STRATEGY_CREATION_TIMESTAMP)
                    .setOrder(SearchSpec.ORDER_ASCENDING)
                    .setResultCountPerPage(newest.size())
                    // Only their names: none of their text comes back.
                    .addProjection(EMAIL, Collections.emptyList())
                    .build();
            List<SearchResult> oldest;
            SearchResults results = s.search("", spec);
            try {
                oldest = await(done -> results.getNextPage(EXECUTOR, done));
            } finally {
                results.close();
            }
            List<Put> retry = new ArrayList<>();
            Map<String, List<String>> gone = new LinkedHashMap<>();
            for (int i = 0; i < Math.min(oldest.size(), newest.size()); i++) {
                GenericDocument old = oldest.get(i).getGenericDocument();
                Put p = newest.get(i);
                if (old.getCreationTimestampMillis() >= p.created) {
                    // The rest are newer than what wants room.
                    break;
                }
                gone.computeIfAbsent(old.getNamespace(), k -> new ArrayList<>()).add(old.getId());
                evicted.put(ref(old.getNamespace(), old.getId()));
                retry.add(p);
            }
            remove(s, gone);
            return retry;
        }

        /** Takes every message out: no types, no documents; and a new key. */
        private static void clear(Context context) throws Exception {
            AppSearchSession s = session(context);
            SetSchemaRequest none = new SetSchemaRequest.Builder().setForceOverride(true).build();
            Index.<SetSchemaResponse>await(done -> s.setSchema(none, EXECUTOR, EXECUTOR, done));
            ready = false;
            forgetKey(context);
        }

        private static long count(Context context) throws Exception {
            // No key: nothing was indexed since it was last emptied, and
            // AppSearch needn't be woken to say so.
            if (existingKey(context) == null) {
                return 0;
            }
            AppSearchSession s = session(context);
            StorageInfo info = await(done -> s.getStorageInfo(EXECUTOR, done));
            return info.getAliveDocumentsCount();
        }
    }
}

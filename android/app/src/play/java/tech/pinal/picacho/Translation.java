package tech.pinal.picacho;

import android.content.Context;

import com.google.android.gms.common.ConnectionResult;
import com.google.android.gms.common.GoogleApiAvailability;
import com.google.android.gms.tasks.Tasks;
import com.google.mlkit.common.model.DownloadConditions;
import com.google.mlkit.common.model.RemoteModelManager;
import com.google.mlkit.nl.translate.TranslateLanguage;
import com.google.mlkit.nl.translate.TranslateRemoteModel;
import com.google.mlkit.nl.translate.Translator;
import com.google.mlkit.nl.translate.TranslatorOptions;

import org.json.JSONArray;
import org.json.JSONObject;

import java.util.Set;
import java.util.concurrent.TimeUnit;

/**
 * Translating mail on the device with Google's ML Kit, for Rust
 * (src/android.rs, src/manage/translate/system.rs). The Play build only:
 * the F-Droid build's Translation (src/fdroid) has none, so nothing of
 * Google's is in it. Used only where Google Play services are installed.
 *
 * Called from Rust's background threads, never the main thread: each call
 * blocks until ML Kit answers.
 */
final class Translation {
    private Translation() {}

    /** Whether ML Kit can be used: Google Play services are installed and current. */
    public static boolean available(Context context) {
        try {
            return GoogleApiAvailability.getInstance().isGooglePlayServicesAvailable(context)
                    == ConnectionResult.SUCCESS;
        } catch (RuntimeException e) {
            return false;
        }
    }

    /**
     * Answers a request (JSON): {"op": "status", "from", "to"} with
     * "installed", "supported" or "unsupported"; {"op": "translate", "from",
     * "to", "texts": [...]} with the translations as a JSON array (the
     * language's model, about 30 MB, downloaded first where it isn't yet).
     * Null where it failed.
     */
    public static String request(Context context, String json) {
        try {
            JSONObject request = new JSONObject(json);
            String from = TranslateLanguage.fromLanguageTag(request.getString("from"));
            String to = TranslateLanguage.fromLanguageTag(request.getString("to"));
            switch (request.getString("op")) {
                case "status":
                    if (from == null || to == null || from.equals(to)) {
                        return "unsupported";
                    }
                    Set<TranslateRemoteModel> here = Tasks.await(
                            RemoteModelManager.getInstance().getDownloadedModels(TranslateRemoteModel.class),
                            30, TimeUnit.SECONDS);
                    return downloaded(here, from) && downloaded(here, to) ? "installed" : "supported";
                case "translate":
                    if (from == null || to == null) {
                        return null;
                    }
                    return translate(from, to, request.getJSONArray("texts"));
                default:
                    return null;
            }
        } catch (Exception e) {
            return null;
        }
    }

    private static boolean downloaded(Set<TranslateRemoteModel> here, String language) {
        for (TranslateRemoteModel model : here) {
            if (language.equals(model.getLanguage())) {
                return true;
            }
        }
        return false;
    }

    private static String translate(String from, String to, JSONArray texts) throws Exception {
        TranslatorOptions options = new TranslatorOptions.Builder()
                .setSourceLanguage(from)
                .setTargetLanguage(to)
                .build();
        Translator translator = com.google.mlkit.nl.translate.Translation.getClient(options);
        try {
            Tasks.await(translator.downloadModelIfNeeded(new DownloadConditions.Builder().build()),
                    10, TimeUnit.MINUTES);
            JSONArray out = new JSONArray();
            for (int i = 0; i < texts.length(); i++) {
                out.put(Tasks.await(translator.translate(texts.getString(i)), 2, TimeUnit.MINUTES));
            }
            return out.toString();
        } finally {
            translator.close();
        }
    }
}

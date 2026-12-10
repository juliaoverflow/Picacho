package tech.pinal.picacho;

import android.accounts.Account;
import android.app.Service;
import android.content.AbstractThreadedSyncAdapter;
import android.content.ContentProviderClient;
import android.content.Context;
import android.content.Intent;
import android.content.SyncResult;
import android.os.Bundle;
import android.os.IBinder;

/**
 * Syncs one provider's rows of Picacho's accounts ({@link Bridge#sync}).
 * Each provider has a service of its own (the nested classes), as Android
 * binds a sync adapter per authority.
 */
final class BridgeSyncAdapter extends AbstractThreadedSyncAdapter {
    BridgeSyncAdapter(Context context) {
        super(context, true, false);
    }

    @Override
    public void onPerformSync(
            Account account,
            Bundle extras,
            String authority,
            ContentProviderClient provider,
            SyncResult syncResult) {
        Context context = getContext().getApplicationContext();
        Native.attach(context);
        Bridge.sync(context, account, authority, provider, syncResult);
    }

    /** A provider's sync service. */
    abstract static class Base extends Service {
        private BridgeSyncAdapter adapter;

        @Override
        public void onCreate() {
            super.onCreate();
            adapter = new BridgeSyncAdapter(getApplicationContext());
        }

        @Override
        public IBinder onBind(Intent intent) {
            return adapter.getSyncAdapterBinder();
        }
    }

    /** The system's calendars. */
    public static final class Calendar extends Base {}

    /** The system's contacts. */
    public static final class Contacts extends Base {}

    /** OpenTasks. */
    public static final class OpenTasks extends Base {}

    /** Tasks.org. */
    public static final class TasksOrg extends Base {}

    /** jtx Board. */
    public static final class Jtx extends Base {}
}

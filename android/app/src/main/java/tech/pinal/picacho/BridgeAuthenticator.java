package tech.pinal.picacho;

import android.accounts.AbstractAccountAuthenticator;
import android.accounts.Account;
import android.accounts.AccountAuthenticatorResponse;
import android.accounts.NetworkErrorException;
import android.content.Context;
import android.content.Intent;
import android.os.Bundle;
import android.os.IBinder;

/**
 * The accounts Picacho's sources show as in the system's apps ({@link
 * Bridge}). They hold no password: Picacho makes and removes them as
 * Settings → Connected Apps says, and none can be added from the system's
 * settings.
 */
final class BridgeAuthenticator extends AbstractAccountAuthenticator {
    BridgeAuthenticator(Context context) {
        super(context);
    }

    @Override
    public Bundle editProperties(AccountAuthenticatorResponse response, String accountType) {
        return null;
    }

    @Override
    public Bundle addAccount(
            AccountAuthenticatorResponse response,
            String accountType,
            String authTokenType,
            String[] requiredFeatures,
            Bundle options) {
        Bundle out = new Bundle();
        out.putInt(android.accounts.AccountManager.KEY_ERROR_CODE, 6);
        out.putString(
                android.accounts.AccountManager.KEY_ERROR_MESSAGE,
                "Accounts are added in Picacho: Settings, Connected Apps.");
        return out;
    }

    @Override
    public Bundle confirmCredentials(
            AccountAuthenticatorResponse response, Account account, Bundle options) {
        return null;
    }

    @Override
    public Bundle getAuthToken(
            AccountAuthenticatorResponse response,
            Account account,
            String authTokenType,
            Bundle options)
            throws NetworkErrorException {
        return null;
    }

    @Override
    public String getAuthTokenLabel(String authTokenType) {
        return null;
    }

    @Override
    public Bundle updateCredentials(
            AccountAuthenticatorResponse response,
            Account account,
            String authTokenType,
            Bundle options) {
        return null;
    }

    @Override
    public Bundle hasFeatures(
            AccountAuthenticatorResponse response, Account account, String[] features) {
        Bundle out = new Bundle();
        out.putBoolean(android.accounts.AccountManager.KEY_BOOLEAN_RESULT, false);
        return out;
    }

    /** Binds the authenticator for the system's account manager. */
    public static final class Service extends android.app.Service {
        private BridgeAuthenticator authenticator;

        @Override
        public void onCreate() {
            super.onCreate();
            authenticator = new BridgeAuthenticator(this);
        }

        @Override
        public IBinder onBind(Intent intent) {
            return authenticator.getIBinder();
        }
    }
}

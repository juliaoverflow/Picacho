package tech.pinal.picacho;

import android.app.Activity;
import android.app.PendingIntent;
import android.content.Context;
import android.content.Intent;
import android.hardware.usb.UsbConstants;
import android.hardware.usb.UsbDevice;
import android.hardware.usb.UsbDeviceConnection;
import android.hardware.usb.UsbEndpoint;
import android.hardware.usb.UsbInterface;
import android.hardware.usb.UsbManager;
import android.nfc.NfcAdapter;
import android.nfc.Tag;
import android.nfc.tech.IsoDep;
import android.util.Log;
import java.io.IOException;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Map;
import java.util.Set;

/**
 * OpenPGP cards and PIV keys for Rust (src/android/cards.rs), which speaks
 * to them in APDUs: one held to the phone (NFC reader mode, while Picacho is
 * in front and Rust is waiting for one), and those plugged in (USB smart
 * card readers, CCID, with the person's permission; Rust frames CCID).
 */
final class SmartCards {
    private static final String TAG = "picacho";
    private static final String ACTION_PERMISSION = "tech.pinal.picacho.CARD_PERMISSION";
    /** What poll answers, as Rust's NfcState. */
    private static final int LOOKING = 0, CONNECTED = 1, ENDED = 3;
    /** The longest USB transfer read at once. */
    private static final int MOST = 16384;

    private static final Object lock = new Object();
    private static Context context;
    private static boolean searching;
    private static IsoDep nfc;
    /** Readers opened, by device name. */
    private static final Map<String, Open> opened = new HashMap<>();
    /** Devices already asked about, so the person is asked once each. */
    private static final Set<String> asked = new HashSet<>();

    private static final class Open {
        UsbDeviceConnection connection;
        UsbInterface iface;
        UsbEndpoint in, out;
    }

    private SmartCards() {}

    /** Called from Rust: 0 the phone has no NFC, 1 it's off, 2 it's on. */
    public static int nfc(Context appContext) {
        synchronized (lock) {
            context = appContext;
        }
        NfcAdapter adapter = NfcAdapter.getDefaultAdapter(appContext);
        if (adapter == null) {
            return 0;
        }
        return adapter.isEnabled() ? 2 : 1;
    }

    /** Called from Rust: starts looking for a key held to the phone. */
    public static boolean begin() {
        synchronized (lock) {
            closeTag();
            searching = true;
        }
        PicachoActivity activity = PicachoActivity.current();
        if (activity == null) {
            return false;
        }
        activity.runOnUiThread(() -> resumed(activity));
        return true;
    }

    /** Called from Rust: whether the key is there (see the constants). */
    public static int poll() {
        synchronized (lock) {
            if (!searching) {
                return ENDED;
            }
            if (nfc == null) {
                return LOOKING;
            }
            return nfc.isConnected() ? CONNECTED : ENDED;
        }
    }

    /** Called from Rust: whether the key held to the phone takes long APDUs. */
    public static boolean nfcExtended() {
        synchronized (lock) {
            return nfc != null && nfc.isExtendedLengthApduSupported();
        }
    }

    /** Called from Rust: an APDU to the key held to the phone; null if it's gone. */
    public static byte[] nfcTransceive(byte[] apdu) {
        IsoDep dep;
        synchronized (lock) {
            dep = nfc;
        }
        if (dep == null) {
            return null;
        }
        try {
            return dep.transceive(apdu);
        } catch (IOException | RuntimeException e) {
            return null;
        }
    }

    /** Called from Rust: stops looking, and lets go of the key held to the phone. */
    public static void end() {
        synchronized (lock) {
            searching = false;
            closeTag();
        }
        PicachoActivity activity = PicachoActivity.current();
        if (activity != null) {
            activity.runOnUiThread(() -> {
                NfcAdapter adapter = NfcAdapter.getDefaultAdapter(activity);
                if (adapter != null && !activity.isDestroyed()) {
                    try {
                        adapter.disableReaderMode(activity);
                    } catch (RuntimeException ignored) {
                    }
                }
            });
        }
    }

    /** PicachoActivity resumed (UI thread): reader mode, while looking. */
    static void resumed(Activity activity) {
        synchronized (lock) {
            if (!searching) {
                return;
            }
        }
        NfcAdapter adapter = NfcAdapter.getDefaultAdapter(activity);
        if (adapter == null || !adapter.isEnabled() || activity.isDestroyed()) {
            return;
        }
        int flags = NfcAdapter.FLAG_READER_NFC_A
                | NfcAdapter.FLAG_READER_NFC_B
                | NfcAdapter.FLAG_READER_SKIP_NDEF_CHECK;
        try {
            adapter.enableReaderMode(activity, SmartCards::tagFound, flags, null);
        } catch (RuntimeException e) {
            Log.w(TAG, "NFC reader mode", e);
        }
    }

    private static void tagFound(Tag tag) {
        IsoDep dep = IsoDep.get(tag);
        if (dep == null) {
            return;
        }
        try {
            dep.connect();
            // Signing with RSA 4096 takes a key a few seconds.
            dep.setTimeout(15_000);
        } catch (IOException e) {
            return;
        }
        synchronized (lock) {
            if (!searching || nfc != null) {
                closeQuietly(dep);
                return;
            }
            nfc = dep;
        }
    }

    private static void closeTag() {
        if (nfc != null) {
            closeQuietly(nfc);
            nfc = null;
        }
    }

    private static void closeQuietly(IsoDep dep) {
        try {
            dep.close();
        } catch (IOException ignored) {
        }
    }

    /**
     * Called from Rust: the plugged-in smart card readers Picacho may use,
     * by device name. Permission is asked for the others, once each.
     */
    public static String[] usbReaders(Context appContext) {
        UsbManager manager = appContext.getSystemService(UsbManager.class);
        ArrayList<String> out = new ArrayList<>();
        if (manager == null) {
            return new String[0];
        }
        synchronized (lock) {
            context = appContext;
            for (UsbDevice device : manager.getDeviceList().values()) {
                if (readerInterface(device) == null) {
                    continue;
                }
                if (manager.hasPermission(device)) {
                    out.add(device.getDeviceName());
                } else if (asked.add(device.getDeviceName())) {
                    Intent intent = new Intent(ACTION_PERMISSION).setPackage(appContext.getPackageName());
                    PendingIntent permission = PendingIntent.getBroadcast(
                            appContext, 0, intent, PendingIntent.FLAG_IMMUTABLE);
                    manager.requestPermission(device, permission);
                }
            }
        }
        return out.toArray(new String[0]);
    }

    /**
     * Called from Rust: opens a reader. Answers its interface's number, then
     * the device's raw descriptors (Rust reads the CCID descriptor there), or
     * null.
     */
    public static byte[] usbOpen(String name) {
        synchronized (lock) {
            close(name);
            UsbManager manager = context == null ? null : context.getSystemService(UsbManager.class);
            UsbDevice device = manager == null ? null : manager.getDeviceList().get(name);
            if (device == null || !manager.hasPermission(device)) {
                return null;
            }
            UsbInterface iface = readerInterface(device);
            UsbDeviceConnection connection = iface == null ? null : manager.openDevice(device);
            if (connection == null) {
                return null;
            }
            if (!connection.claimInterface(iface, true)) {
                connection.close();
                return null;
            }
            Open open = new Open();
            open.connection = connection;
            open.iface = iface;
            for (int e = 0; e < iface.getEndpointCount(); e++) {
                UsbEndpoint endpoint = iface.getEndpoint(e);
                if (endpoint.getType() != UsbConstants.USB_ENDPOINT_XFER_BULK) {
                    continue;
                }
                if (endpoint.getDirection() == UsbConstants.USB_DIR_IN) {
                    open.in = endpoint;
                } else {
                    open.out = endpoint;
                }
            }
            opened.put(name, open);
            byte[] raw = connection.getRawDescriptors();
            if (raw == null) {
                raw = new byte[0];
            }
            byte[] answer = new byte[raw.length + 1];
            answer[0] = (byte) iface.getId();
            System.arraycopy(raw, 0, answer, 1, raw.length);
            return answer;
        }
    }

    /** Called from Rust: one CCID message to a reader. */
    public static boolean usbWrite(String name, byte[] data) {
        Open open;
        synchronized (lock) {
            open = opened.get(name);
        }
        return open != null
                && open.connection.bulkTransfer(open.out, data, data.length, 5000) == data.length;
    }

    /**
     * Called from Rust: what the reader sends next; null if nothing came
     * within {@code timeoutMs}, an empty array if the reader is gone.
     */
    public static byte[] usbRead(String name, int timeoutMs) {
        Open open;
        synchronized (lock) {
            open = opened.get(name);
        }
        if (open == null) {
            return new byte[0];
        }
        byte[] buffer = new byte[MOST];
        int read = open.connection.bulkTransfer(open.in, buffer, buffer.length, timeoutMs);
        if (read < 0) {
            return stillPlugged(name) ? null : new byte[0];
        }
        byte[] out = new byte[read];
        System.arraycopy(buffer, 0, out, 0, read);
        return out;
    }

    /** Called from Rust: lets go of a reader. */
    public static void usbClose(String name) {
        synchronized (lock) {
            close(name);
        }
    }

    private static void close(String name) {
        Open open = opened.remove(name);
        if (open != null) {
            open.connection.releaseInterface(open.iface);
            open.connection.close();
        }
    }

    private static boolean stillPlugged(String name) {
        UsbManager manager;
        synchronized (lock) {
            manager = context == null ? null : context.getSystemService(UsbManager.class);
        }
        return manager != null && manager.getDeviceList().containsKey(name);
    }

    /** A smart card interface with bulk endpoints both ways, or null. */
    private static UsbInterface readerInterface(UsbDevice device) {
        for (int i = 0; i < device.getInterfaceCount(); i++) {
            UsbInterface candidate = device.getInterface(i);
            if (candidate.getInterfaceClass() != UsbConstants.USB_CLASS_CSCID) {
                continue;
            }
            boolean in = false, out = false;
            for (int e = 0; e < candidate.getEndpointCount(); e++) {
                UsbEndpoint endpoint = candidate.getEndpoint(e);
                if (endpoint.getType() != UsbConstants.USB_ENDPOINT_XFER_BULK) {
                    continue;
                }
                if (endpoint.getDirection() == UsbConstants.USB_DIR_IN) {
                    in = true;
                } else {
                    out = true;
                }
            }
            if (in && out) {
                return candidate;
            }
        }
        return null;
    }
}

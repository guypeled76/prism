package app.prism;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageInstaller;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.SystemClock;
import android.webkit.JavascriptInterface;
import android.webkit.WebView;
import android.widget.Toast;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * Offers the latest release on GitHub when it is newer than this app, then
 * downloads it and hands it to Android to install. Android only accepts it if
 * it is signed with the same key as this one.
 * The page sees this as `PrismUpdates`, to check when asked, see platform.js.
 */
class Updates {
    /** Public, and holds only the builds: see android/release.sh. */
    private static final String REPOSITORY = "guypeled76/prism-releases";
    private static final long BETWEEN_CHECKS = 6 * 60 * 60 * 1000;

    private final Activity activity;
    private final WebView web;
    private volatile long checked;
    /** A check, its question or a download is under way. */
    private volatile boolean busy;

    Updates(Activity activity, WebView web) {
        this.activity = activity;
        this.web = web;
    }

    /** Says nothing unless there is a newer version, so it is quiet offline. */
    void check() {
        check(false);
    }

    /** The user asked, so look now and tell the page what was found. */
    @JavascriptInterface
    public void checkNow() {
        activity.runOnUiThread(() -> check(true));
    }

    private void check(boolean asked) {
        long now = SystemClock.elapsedRealtime();
        if (busy) {
            if (asked) report("busy");
            return;
        }
        if (!asked && checked != 0 && now - checked < BETWEEN_CHECKS) return;
        busy = true;
        new Thread(() -> {
            try {
                JSONObject release = new JSONObject(
                    read("https://api.github.com/repos/" + REPOSITORY + "/releases/latest"));
                String version = release.getString("tag_name").replaceFirst("^v", "");
                String apk = apk(release.getJSONArray("assets"));
                boolean newer = apk != null && code(version) > installed();
                checked = now;
                activity.runOnUiThread(() -> {
                    if (activity.isDestroyed()) return;
                    if (asked) report(newer ? "newer " + version : "current");
                    if (newer) offer(version, apk);
                    else busy = false;
                });
            } catch (IOException | JSONException | NumberFormatException
                    | PackageManager.NameNotFoundException unknown) {
                busy = false;
                if (asked) activity.runOnUiThread(() -> report("unknown"));
            }
        }).start();
    }

    private void report(String found) {
        if (!activity.isDestroyed()) {
            web.evaluateJavascript("window.prismChecked?.(" + JSONObject.quote(found) + ")", null);
        }
    }

    private void offer(String version, String apk) {
        new AlertDialog.Builder(activity)
            .setTitle("Prism " + version + " is available")
            .setMessage("Your tasks and settings are kept.")
            .setPositiveButton("Update", (dialog, button) -> download(apk))
            .setNegativeButton("Later", (dialog, button) -> busy = false)
            .setOnCancelListener(dialog -> busy = false)
            .show();
    }

    private void download(String apk) {
        say(activity, "Downloading the update…");
        new Thread(() -> {
            PackageInstaller installer = activity.getPackageManager().getPackageInstaller();
            int id = -1;
            try {
                id = installer.createSession(new PackageInstaller.SessionParams(
                    PackageInstaller.SessionParams.MODE_FULL_INSTALL));
                try (PackageInstaller.Session session = installer.openSession(id)) {
                    try (InputStream from = open(apk).getInputStream();
                            OutputStream to = session.openWrite("prism.apk", 0, -1)) {
                        copy(from, to);
                        session.fsync(to);
                    }
                    // Android fills in how it went, so it must be able to change the intent.
                    int flags = PendingIntent.FLAG_UPDATE_CURRENT
                        | (Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_MUTABLE : 0);
                    session.commit(PendingIntent.getBroadcast(
                        activity, id, new Intent(activity, Status.class), flags).getIntentSender());
                }
            } catch (IOException | SecurityException failed) {
                if (id != -1) {
                    try {
                        installer.abandonSession(id);
                    } catch (SecurityException gone) {
                        // Already closed
                    }
                }
                activity.runOnUiThread(() -> say(activity, "The update could not be downloaded."));
            }
            busy = false;
        }).start();
    }

    /** Hears from Android how the install goes. */
    public static class Status extends BroadcastReceiver {
        @Override
        public void onReceive(Context context, Intent intent) {
            int status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
            if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {
                // Android asks the user, the first time also to allow installs from Prism.
                Intent confirm = intent.getParcelableExtra(Intent.EXTRA_INTENT);
                if (confirm != null) context.startActivity(confirm.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
            } else if (status != PackageInstaller.STATUS_SUCCESS && status != PackageInstaller.STATUS_FAILURE_ABORTED) {
                say(context, "The update could not be installed.");
            }
        }
    }

    private static void say(Context context, String text) {
        Toast.makeText(context, text, Toast.LENGTH_LONG).show();
    }

    private static String apk(JSONArray assets) throws JSONException {
        for (int i = 0; i < assets.length(); i++) {
            JSONObject asset = assets.getJSONObject(i);
            if (asset.getString("name").endsWith(".apk")) return asset.getString("browser_download_url");
        }
        return null;
    }

    /** As in build.sh: 1.2.3 becomes 10203. */
    private static int code(String version) {
        String[] parts = version.split("\\.");
        if (parts.length != 3) throw new NumberFormatException(version);
        return Integer.parseInt(parts[0]) * 10000 + Integer.parseInt(parts[1]) * 100 + Integer.parseInt(parts[2]);
    }

    private int installed() throws PackageManager.NameNotFoundException {
        return activity.getPackageManager().getPackageInfo(activity.getPackageName(), 0).versionCode;
    }

    private static HttpURLConnection open(String url) throws IOException {
        HttpURLConnection connection = (HttpURLConnection) new URL(url).openConnection();
        connection.setConnectTimeout(15000);
        connection.setReadTimeout(30000);
        connection.setRequestProperty("User-Agent", "Prism");
        return connection;
    }

    private static String read(String url) throws IOException {
        try (InputStream from = open(url).getInputStream()) {
            ByteArrayOutputStream to = new ByteArrayOutputStream();
            copy(from, to);
            return to.toString("UTF-8");
        }
    }

    private static void copy(InputStream from, OutputStream to) throws IOException {
        byte[] buffer = new byte[65536];
        for (int n; (n = from.read(buffer)) != -1;) to.write(buffer, 0, n);
    }
}

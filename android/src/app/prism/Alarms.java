package app.prism;

import android.Manifest;
import android.app.Activity;
import android.content.pm.PackageManager;
import android.os.Build;
import android.webkit.JavascriptInterface;

/** The reminders, as the page sees them: `PrismAlarms`, see platform.js. */
class Alarms {
    static final int REQUEST = 1;

    private final Activity activity;

    Alarms(Activity activity) {
        this.activity = activity;
    }

    /** Replaces the schedule with this one. */
    @JavascriptInterface
    public void set(String schedule) {
        Reminders.replace(activity, schedule);
    }

    /** The next thing pressed on a notification, as JSON, or an empty string. */
    @JavascriptInterface
    public String take() {
        return Reminders.take(activity);
    }

    /** Asks for the permission to notify, which Android 13 and later want. */
    @JavascriptInterface
    public void ask() {
        if (Build.VERSION.SDK_INT < 33) return;
        if (activity.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED) return;
        activity.runOnUiThread(() ->
            activity.requestPermissions(new String[] {Manifest.permission.POST_NOTIFICATIONS}, REQUEST));
    }
}

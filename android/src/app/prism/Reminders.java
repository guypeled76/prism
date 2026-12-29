package app.prism;

import android.app.AlarmManager;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.net.Uri;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * Keeps the schedule that the app wrote and shows each reminder at its time,
 * while nothing of the app runs. What is pressed is queued for the app.
 */
public class Reminders extends BroadcastReceiver {
    private static final String STORE = "reminders";
    private static final String CHANNEL = "reminders";
    static final String SHOW = "app.prism.SHOW";
    /** A snoozed one, told apart so that a new schedule does not cancel it */
    static final String AGAIN = "app.prism.AGAIN";
    static final String SNOOZE = "app.prism.SNOOZE";
    static final String SKIP = "app.prism.SKIP";
    static final String START = "app.prism.START";
    private static final long SNOOZE_MS = 15 * 60 * 1000;

    private static SharedPreferences store(Context context) {
        return context.getSharedPreferences(STORE, Context.MODE_PRIVATE);
    }

    private static JSONObject read(Context context) {
        try {
            return new JSONObject(store(context).getString("schedule", "{}"));
        } catch (JSONException broken) {
            return new JSONObject();
        }
    }

    /** One address for each reminder, so that Android tells their intents apart. */
    private static Intent intent(Context context, Class<?> to, String action, JSONObject nudge) {
        return new Intent(context, to)
            .setAction(action)
            .setData(Uri.parse("prism://nudge/" + Uri.encode(nudge.optString("id"))))
            .putExtra("nudge", nudge.toString());
    }

    private static PendingIntent broadcast(Context context, String action, JSONObject nudge) {
        return PendingIntent.getBroadcast(context, 0, intent(context, Reminders.class, action, nudge),
            PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
    }

    private static void set(Context context, String action, JSONObject nudge, long at) {
        AlarmManager alarms = context.getSystemService(AlarmManager.class);
        PendingIntent show = broadcast(context, action, nudge);
        try {
            alarms.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, show);
        } catch (SecurityException refused) {
            // Without the permission it still comes, a little late.
            alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, show);
        }
    }

    private static void arm(Context context, JSONObject schedule) {
        JSONArray nudges = schedule.optJSONArray("nudges");
        for (int i = 0; nudges != null && i < nudges.length(); i++) {
            JSONObject nudge = nudges.optJSONObject(i);
            long at = nudge.optLong("at");
            if (at > System.currentTimeMillis()) set(context, SHOW, nudge, at);
        }
    }

    static synchronized void replace(Context context, String json) {
        JSONArray old = read(context).optJSONArray("nudges");
        AlarmManager alarms = context.getSystemService(AlarmManager.class);
        for (int i = 0; old != null && i < old.length(); i++) {
            alarms.cancel(broadcast(context, SHOW, old.optJSONObject(i)));
        }
        store(context).edit().putString("schedule", json).apply();
        arm(context, read(context));
    }

    static synchronized void queue(Context context, String kind, String task) {
        try {
            JSONArray queue = new JSONArray(store(context).getString("queue", "[]"));
            queue.put(new JSONObject().put("kind", kind).put("task", task).put("at", System.currentTimeMillis()));
            store(context).edit().putString("queue", queue.toString()).apply();
        } catch (JSONException broken) {
            store(context).edit().remove("queue").apply();
        }
    }

    static synchronized String take(Context context) {
        try {
            JSONArray queue = new JSONArray(store(context).getString("queue", "[]"));
            if (queue.length() == 0) return "";
            String next = queue.getJSONObject(0).toString();
            queue.remove(0);
            store(context).edit().putString("queue", queue.toString()).apply();
            return next;
        } catch (JSONException broken) {
            return "";
        }
    }

    /** Whether the task is still to be done, as far as the app has said. */
    private static boolean open(Context context, String task) {
        JSONArray open = read(context).optJSONArray("open");
        for (int i = 0; open != null && i < open.length(); i++) {
            if (task.equals(open.optString(i))) return true;
        }
        return false;
    }

    private static void show(Context context, JSONObject nudge) {
        if (!open(context, nudge.optString("task"))) return;
        NotificationManager manager = context.getSystemService(NotificationManager.class);
        manager.createNotificationChannel(
            new NotificationChannel(CHANNEL, "Reminders", NotificationManager.IMPORTANCE_DEFAULT));
        // Start opens the app, which only an activity's intent may do.
        PendingIntent start = PendingIntent.getActivity(context, 0,
            intent(context, MainActivity.class, START, nudge),
            PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
        PendingIntent open = PendingIntent.getActivity(context, 0,
            intent(context, MainActivity.class, Intent.ACTION_MAIN, nudge),
            PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
        Notification notification = new Notification.Builder(context, CHANNEL)
            .setSmallIcon(R.drawable.icon)
            .setContentTitle(nudge.optString("title"))
            .setContentText(nudge.optString("body"))
            .setStyle(new Notification.BigTextStyle().bigText(nudge.optString("body")))
            // What is planned is nobody else's to read on a locked phone.
            .setVisibility(Notification.VISIBILITY_PRIVATE)
            .setContentIntent(open)
            .setAutoCancel(true)
            .addAction(new Notification.Action.Builder(null, "Start", start).build())
            .addAction(new Notification.Action.Builder(null, "Snooze 15", broadcast(context, SNOOZE, nudge)).build())
            .addAction(new Notification.Action.Builder(null, "Skip", broadcast(context, SKIP, nudge)).build())
            .build();
        manager.notify(nudge.optString("id").hashCode(), notification);
    }

    /** Takes down the notification of a reminder that was acted on. */
    static void dismiss(Context context, JSONObject nudge) {
        context.getSystemService(NotificationManager.class).cancel(nudge.optString("id").hashCode());
    }

    @Override
    public void onReceive(Context context, Intent intent) {
        String action = intent.getAction();
        if (Intent.ACTION_BOOT_COMPLETED.equals(action) || Intent.ACTION_MY_PACKAGE_REPLACED.equals(action)) {
            arm(context, read(context));
            return;
        }
        JSONObject nudge;
        try {
            nudge = new JSONObject(intent.getStringExtra("nudge"));
        } catch (JSONException | NullPointerException broken) {
            return;
        }
        if (SHOW.equals(action) || AGAIN.equals(action)) {
            show(context, nudge);
            return;
        }
        dismiss(context, nudge);
        if (SNOOZE.equals(action)) {
            set(context, AGAIN, nudge, System.currentTimeMillis() + SNOOZE_MS);
            queue(context, "snooze", nudge.optString("task"));
        } else if (SKIP.equals(action)) {
            queue(context, "skip", nudge.optString("task"));
        }
    }
}

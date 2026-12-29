package app.prism;

import android.content.Intent;
import android.webkit.JavascriptInterface;
import java.util.Queue;
import java.util.concurrent.ConcurrentLinkedQueue;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import org.json.JSONException;
import org.json.JSONObject;

/** Text and links that other apps send here. The page sees this as `PrismShare`. */
class Shares {
    private static final Pattern ADDRESS = Pattern.compile("https?://\\S+");

    private final Queue<String> waiting = new ConcurrentLinkedQueue<>();

    /** Whether there was something to take in */
    boolean receive(Intent intent) {
        if (!Intent.ACTION_SEND.equals(intent.getAction())) return false;
        CharSequence text = intent.getCharSequenceExtra(Intent.EXTRA_TEXT);
        if (text == null) return false;
        Matcher address = ADDRESS.matcher(text);
        String link = address.find() ? address.group() : "";
        String subject = intent.getStringExtra(Intent.EXTRA_SUBJECT);
        String said = text.toString().replace(link, "").trim();
        if (said.isEmpty()) said = subject != null ? subject : link;
        try {
            waiting.add(new JSONObject().put("kind", "page").put("text", said).put("link", link).toString());
        } catch (JSONException impossible) {
            return false;
        }
        return true;
    }

    /** The next thing that arrived, as JSON, or an empty string. */
    @JavascriptInterface
    public String take() {
        String next = waiting.poll();
        return next == null ? "" : next;
    }
}

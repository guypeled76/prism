package app.prism;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.content.pm.ApplicationInfo;
import android.graphics.Insets;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.view.WindowInsets;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import java.io.IOException;
import org.json.JSONException;
import org.json.JSONObject;

/** Shows the web app, which is packed into this one. */
public class MainActivity extends Activity {
    /** Reserved by Google for local content */
    private static final String HOST = "appassets.androidplatform.net";
    private static final String GOOGLE = "www.googleapis.com";
    private static final int FILE = 2;

    private WebView web;
    private Auth auth;
    private Shares shares;
    private Updates updates;
    private ValueCallback<Uri[]> choosing;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        boolean debug = (getApplicationInfo().flags & ApplicationInfo.FLAG_DEBUGGABLE) != 0;
        WebView.setWebContentsDebuggingEnabled(debug);

        web = new WebView(this);
        web.setBackgroundColor(0);
        WebSettings settings = web.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        web.setWebViewClient(new Files());
        web.setWebChromeClient(new Chooser());
        setContentView(web);
        keepClearOfBars();
        auth = new Auth(this, web);
        web.addJavascriptInterface(auth, "PrismAuth");
        web.addJavascriptInterface(new Alarms(this), "PrismAlarms");
        updates = new Updates(this, web);
        web.addJavascriptInterface(updates, "PrismUpdates");
        shares = new Shares();
        web.addJavascriptInterface(shares, "PrismShare");
        // Not again when the app is restored, or opened from the recent apps
        boolean again = (getIntent().getFlags() & Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) != 0;
        if (state == null && !again) receive(getIntent());
        web.loadUrl("https://" + HOST + "/");
    }

    @Override
    protected void onStart() {
        super.onStart();
        updates.check();
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        if (receive(intent)) wake();
    }

    /** Something shared, or Start pressed on a reminder. */
    private boolean receive(Intent intent) {
        if (Reminders.START.equals(intent.getAction())) {
            try {
                JSONObject nudge = new JSONObject(intent.getStringExtra("nudge"));
                Reminders.dismiss(this, nudge);
                Reminders.queue(this, "start", nudge.optString("task"));
                return true;
            } catch (JSONException | NullPointerException broken) {
                return false;
            }
        }
        return shares.receive(intent);
    }

    /** Tells the page that something is waiting to be taken. */
    private void wake() {
        web.evaluateJavascript("dispatchEvent(new Event('prismwake'))", null);
    }

    /** Android 15 and later draw apps behind the system bars. */
    private void keepClearOfBars() {
        if (Build.VERSION.SDK_INT < 35) return;
        android.view.View content = findViewById(android.R.id.content);
        content.setOnApplyWindowInsetsListener((view, insets) -> {
            Insets bars = insets.getInsets(
                WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout() | WindowInsets.Type.ime());
            view.setPadding(bars.left, bars.top, bars.right, bars.bottom);
            return WindowInsets.CONSUMED;
        });
    }

    @Override
    protected void onActivityResult(int code, int result, Intent data) {
        super.onActivityResult(code, result, data);
        if (code == Auth.REQUEST) {
            auth.answered(data);
            return;
        }
        if (code != FILE || choosing == null) return;
        // Without an answer the page could never ask again.
        choosing.onReceiveValue(WebChromeClient.FileChooserParams.parseResult(result, data));
        choosing = null;
    }

    @Override
    protected void onDestroy() {
        web.destroy();
        super.onDestroy();
    }

    /** To pick a backup file */
    private class Chooser extends WebChromeClient {
        @Override
        public boolean onShowFileChooser(WebView view, ValueCallback<Uri[]> answer, FileChooserParams params) {
            if (choosing != null) choosing.onReceiveValue(null);
            choosing = answer;
            Intent pick = new Intent(Intent.ACTION_GET_CONTENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*");
            try {
                startActivityForResult(pick, FILE);
            } catch (ActivityNotFoundException none) {
                choosing = null;
                return false;
            }
            return true;
        }
    }

    /** Answers requests from the packed files. Only Google's API is let through. */
    private class Files extends WebViewClient {
        @Override
        public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest request) {
            String host = request.getUrl().getHost();
            if (GOOGLE.equals(host)) return null;
            if (!HOST.equals(host)) {
                return new WebResourceResponse("text/plain", null, 403, "Forbidden", null, null);
            }
            String path = request.getUrl().getPath();
            String name = path == null || path.equals("/") ? "index.html" : path.substring(1);
            try {
                return new WebResourceResponse(type(name), null, getAssets().open("web/" + name));
            } catch (IOException missing) {
                return new WebResourceResponse("text/plain", null, 404, "Not Found", null, null);
            }
        }

        /** Links to other sites open in the browser. */
        @Override
        public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
            if (HOST.equals(request.getUrl().getHost())) return false;
            String scheme = request.getUrl().getScheme();
            if ("https".equals(scheme) || "http".equals(scheme)) {
                try {
                    startActivity(new Intent(Intent.ACTION_VIEW, request.getUrl()));
                } catch (ActivityNotFoundException none) {
                    // Nothing to show it with
                }
            }
            return true;
        }

        private String type(String name) {
            if (name.endsWith(".html")) return "text/html";
            if (name.endsWith(".js")) return "text/javascript";
            if (name.endsWith(".css")) return "text/css";
            if (name.endsWith(".wasm")) return "application/wasm";
            if (name.endsWith(".png")) return "image/png";
            return "application/octet-stream";
        }
    }
}

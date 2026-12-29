package app.prism;

import android.app.Activity;
import android.app.PendingIntent;
import android.content.Intent;
import android.content.IntentSender;
import android.webkit.JavascriptInterface;
import android.webkit.WebView;
import com.google.android.gms.auth.api.identity.AuthorizationRequest;
import com.google.android.gms.auth.api.identity.AuthorizationResult;
import com.google.android.gms.auth.api.identity.ClearTokenRequest;
import com.google.android.gms.auth.api.identity.Identity;
import com.google.android.gms.common.api.ApiException;
import com.google.android.gms.common.api.Scope;
import java.util.Collections;
import org.json.JSONObject;

/**
 * Signs in with Google for the page, which may not do it itself: Google refuses
 * to inside a web view. The page sees this as `PrismAuth`, see drive.js.
 * Google knows the app by its package and signing key.
 */
class Auth {
    /** Request code for onActivityResult */
    static final int REQUEST = 3;
    /** Only Prism's own hidden folder of the user's Drive */
    private static final String SCOPE = "https://www.googleapis.com/auth/drive.appdata";

    private final Activity activity;
    private final WebView web;

    Auth(Activity activity, WebView web) {
        this.activity = activity;
        this.web = web;
    }

    /**
     * Answers through `window.prismToken`, with no token if the user would have
     * to be asked and `ask` is false.
     */
    @JavascriptInterface
    public void token(boolean ask) {
        AuthorizationRequest request =
            AuthorizationRequest.builder().setRequestedScopes(Collections.singletonList(new Scope(SCOPE))).build();
        Identity.getAuthorizationClient(activity)
            .authorize(request)
            .addOnSuccessListener(activity, result -> {
                if (!result.hasResolution()) {
                    answer(result.getAccessToken(), null);
                } else if (!ask) {
                    answer(null, null);
                } else {
                    consent(result.getPendingIntent());
                }
            })
            .addOnFailureListener(activity, failed -> answer(null, failed.getMessage()));
    }

    /** Drops a token that no longer works, or that the user signed out of. */
    @JavascriptInterface
    public void forget(String token) {
        Identity.getAuthorizationClient(activity)
            .clearToken(ClearTokenRequest.builder().setToken(token).build());
    }

    private void consent(PendingIntent question) {
        try {
            activity.startIntentSenderForResult(question.getIntentSender(), REQUEST, null, 0, 0, 0);
        } catch (IntentSender.SendIntentException failed) {
            answer(null, failed.getMessage());
        }
    }

    /** The user has answered Google's question. */
    void answered(Intent data) {
        try {
            AuthorizationResult result =
                Identity.getAuthorizationClient(activity).getAuthorizationResultFromIntent(data);
            answer(result.getAccessToken(), null);
        } catch (ApiException refused) {
            answer(null, "sign-in was not finished (" + refused.getStatusCode() + ")");
        }
    }

    private void answer(String token, String error) {
        String script = "window.prismToken && window.prismToken("
            + JSONObject.quote(token == null ? "" : token) + ", "
            + JSONObject.quote(error == null ? "" : error) + ")";
        activity.runOnUiThread(() -> web.evaluateJavascript(script, null));
    }
}

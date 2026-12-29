# Setting up Google sign-in

Done once, in the Google Cloud console, in a new project for Prism. Client IDs
are public values. Do not create or commit client secrets.

1. **Drive API:** enable it under APIs & Services > Library.
2. **Consent screen** (Google Auth Platform): app name Prism, your address for
   support and contact, audience External. While in testing, only listed test
   users can sign in, so add yourself. Under Data access declare
   `https://www.googleapis.com/auth/drive.appdata`.
3. **Clients**, three of them:

| Type | Setting | Value |
|---|---|---|
| Web application | Authorised JavaScript origins | `http://localhost:8770`, and the site's origin |
| Chrome extension | Item ID | `nmlkcdgfmjdilapfgmgmnooepkkiadao` |
| Android | Package name | `app.prism` |
| Android | SHA-1 certificate fingerprint | that of the key that signs the APK |

For the debug key, the fingerprint is shown by:

    keytool -list -v -keystore ~/.android/debug.keystore -storepass android -alias androiddebugkey

## Where the IDs go

- **Website:** `PRISM_GOOGLE_CLIENT` when building, such as
  `PRISM_GOOGLE_CLIENT=... trunk serve`.
- **Extension:** `PRISM_EXTENSION_CLIENT` when running `extension/build.sh`.
- **Android:** nothing to add. Google knows the app by its package and signing
  key.

## The recovery code

The first device makes it. The others need it once. It is not stored in Drive:
if every device that has it is lost, the Drive copy cannot be read.

#!/bin/sh
# Builds target/android/prism.apk: the web app with trunk, then the Android app
# around it with Gradle. Needs the Android SDK and Java 17 or later. It is signed
# with this computer's debug key: fine for your own phone, not for a release.
#   sh android/build.sh            build
#   sh android/build.sh install    build, then install on the connected phone
set -eu
cd "$(dirname "$0")/.."
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
out="$PWD/target/android"

rm -rf "$out/assets" "$out/prism.apk"
mkdir -p "$out/assets"
(cd crates/app && trunk build --release --dist "$out/assets/web")

android/gradlew --project-dir android --quiet assembleRelease
cp "$out/gradle/outputs/apk/release/android-release.apk" "$out/prism.apk" 2>/dev/null \
  || cp "$out"/gradle/outputs/apk/release/*-release.apk "$out/prism.apk"
echo "Built $out/prism.apk"

if [ "${1:-}" = install ]; then
  "$ANDROID_HOME/platform-tools/adb" install -r "$out/prism.apk"
fi

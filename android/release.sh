#!/bin/sh
# Builds the app and publishes it where installed apps look for updates. Raise
# the version in Cargo.toml and give it a section in CHANGELOG.md first, and
# build on the computer whose debug key signed the earlier releases, or phones
# will refuse the update.
#   sh android/release.sh
set -eu
cd "$(dirname "$0")/.."
# Also in Updates.java
repository=guypeled76/prism-releases
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)"

notes="$(mktemp)"
trap 'rm -f "$notes"' EXIT
awk -v heading="## $version" \
  '/^## /{on = ($0 == heading || index($0, heading " ") == 1); next} on' CHANGELOG.md > "$notes"
if ! grep -q '^- ' "$notes"; then
  echo "CHANGELOG.md says nothing under \"## $version\"" >&2
  exit 1
fi
# Phones only see a higher number, so one is never published twice.
if gh release view "v$version" --repo "$repository" >/dev/null 2>&1; then
  echo "$version is already released: raise the version in Cargo.toml" >&2
  exit 1
fi

cargo test --quiet
sh android/build.sh
apk="target/android/prism-$version.apk"
cp target/android/prism.apk "$apk"
gh release create "v$version" "$apk" --repo "$repository" --title "Prism $version" --notes-file "$notes"

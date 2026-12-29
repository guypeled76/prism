#!/bin/sh
# Builds the extension into target/extension, ready for "Load unpacked".
# PRISM_EXTENSION_CLIENT, a Google OAuth client ID, turns on sign-in.
set -eu
cd "$(dirname "$0")/.."
out="$PWD/target/extension"
rm -rf "$out"
(cd crates/app && trunk build --release --filehash false --dist "$out")
rm -f "$out/sw.js" "$out/manifest.webmanifest"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)"
python3 -I - "$version" "${PRISM_EXTENSION_CLIENT:-}" "$out/manifest.json" <<'PY'
import json, sys
version, client, out = sys.argv[1:]
manifest = json.load(open("extension/manifest.json"))
manifest["version"] = version
if client:
    manifest["oauth2"] = {"client_id": client, "scopes": ["https://www.googleapis.com/auth/drive.appdata"]}
json.dump(manifest, open(out, "w"), indent=2)
PY
cp extension/*.js extension/index.html "$out/"
echo "Built $out"

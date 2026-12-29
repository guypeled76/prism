#!/bin/sh
# Builds the website and publishes it to the GitHub Pages of a releases
# repository, which has to exist. PRISM_GOOGLE_CLIENT turns on sign-in.
#   sh tools/publish_web.sh
set -eu
cd "$(dirname "$0")/.."
repository="${PRISM_RELEASES:-guypeled76/prism-releases}"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)"
out="$PWD/target/pages"
site="$(mktemp -d)"
trap 'rm -rf "$site"' EXIT

rm -rf "$out"
# Relative addresses, since the site is not at the root of its host
(cd crates/app && trunk build --release --public-url ./ --dist "$out")
cp -R "$out/." "$site/"
touch "$site/.nojekyll"

# The branch holds only the latest site, so it is replaced each time.
git -C "$site" init -q -b gh-pages
git -C "$site" add -A
git -C "$site" commit -q -m "Prism $version"
git -C "$site" push -q --force "https://github.com/$repository.git" gh-pages
echo "Published Prism $version"

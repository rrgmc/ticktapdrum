#!/usr/bin/env bash
# Puts the website together in target/site: the page from site/, plus the screenshots and icons it
# shares with the README and the app, so the repository holds one copy of each.
# .github/workflows/pages.yml publishes the result.
set -euo pipefail
cd "$(dirname "$0")/../.."

out=target/site
rm -rf "$out"
mkdir -p "$out/images"
cp site/* "$out/"
cp docs/images/desktop.png docs/images/android.png "$out/images/"
cp docs/icon/ticktapdrum.svg "$out/images/icon.svg"
cp apps/dm-desktop/assets/icon-256.png "$out/images/"

# A file the page names but nothing copied would only show as a broken image once published.
missing=0
for file in $(grep -oE '(src|href)="[^"#:]+"' site/index.html | cut -d'"' -f2); do
  [ -e "$out/$file" ] || { echo "site/index.html names $file, which is not in $out" >&2; missing=1; }
done
[ "$missing" = 0 ] || exit 1
echo "The website is in $out."

#!/usr/bin/env bash
# Publishes the signed files in dist/ as the release v<version>, which the app's updater finds
# (crates/app/src/update.rs). The Windows and Linux workflows each add their files to the same
# release; whichever comes first makes it. Needs GH_TOKEN, GH_REPO and GITHUB_SHA.
set -euo pipefail

version=$1
tag="v$version"
keep=10

body=$(mktemp)
{
  cat "dist/routgenie-$version-notes.md"
  printf '\n\nThe app downloads its updates from here. To install it, use the table in the README.\n'
  # The updater reads the releases feed when GitHub's API limit is reached, and there it takes a
  # Linux update only when the page names its file.
  for file in dist/routgenie-"$version"-linux-*.tar.gz; do
    if [ -e "$file" ]; then printf '\n- %s\n' "$(basename "$file")"; fi
  done
} > "$body"

if ! gh release view "$tag" > /dev/null 2>&1; then
  # The other workflow may make it at the same moment: then it is there.
  gh release create "$tag" --prerelease --target "$GITHUB_SHA" \
    --title "Routgenie Explorer $version" --notes-file "$body" ||
    gh release view "$tag" > /dev/null
fi
if compgen -G "dist/routgenie-$version-linux-*.tar.gz" > /dev/null; then
  gh release edit "$tag" --notes-file "$body"
fi

# Notes, checksums and signatures first: a program that is there can then be checked.
gh release upload "$tag" --clobber dist/routgenie-"$version"*.sha256 \
  dist/routgenie-"$version"*.minisig "dist/routgenie-$version-notes.md"
for file in dist/routgenie-"$version"*; do
  case "$file" in
    *.sha256 | *.minisig | *-notes.md) ;;
    *) gh release upload "$tag" --clobber "$file" ;;
  esac
done

# Only the newest of these stay; other releases are never touched.
gh release list --limit 200 --json tagName --jq '.[].tagName' |
  { grep -E '^v[0-9]+\.[0-9]+\.[0-9]+-nightly\.[0-9]{8}\.[0-9]+$' || true; } |
  sort -rV | tail -n "+$((keep + 1))" |
  while read -r old; do
    gh release delete "$old" --cleanup-tag --yes || true
  done

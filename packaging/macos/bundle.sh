#!/bin/sh
# Packages a macOS build of Routgenie Explorer as "Routgenie Explorer.app", a .zip of it and a .dmg:
#
#   packaging/macos/bundle.sh <version> <arm64|x86_64> <path to the routgenie program> <out dir>
#
# - Routgenie-Explorer-<version>-macos-<arch>.dmg: a disk image with the app and a link to /Applications.
# - Routgenie-Explorer-<version>-macos-<arch>.zip: the app on its own (what an updater would download).
# - a .sha256 file for each.
#
# Run it on a Mac: it uses sips, iconutil, codesign, hdiutil and ditto.
#
# Signing: with no identity the app gets an ad-hoc signature, which an Apple silicon Mac needs to
# run it at all but which Gatekeeper doesn't trust: a downloaded copy is opened with right
# click > Open, or `xattr -dr com.apple.quarantine "/Applications/Routgenie Explorer.app"`. For a release signed
# with a Developer ID, set ROUTGENIE_CODESIGN_IDENTITY="Developer ID Application: Name (TEAMID)"
# (hardened runtime and a timestamp are then added); notarizing the .dmg is a separate step
# (`xcrun notarytool submit ... --wait`, then `xcrun stapler staple`) that needs the account's
# credentials, so it isn't done here.
set -eu

if [ "$#" -ne 4 ]; then
    echo "usage: $0 <version> <arm64|x86_64> <routgenie program> <out dir>" >&2
    exit 2
fi
version=$1
arch=$2
program=$3
dist=$4
identity=${ROUTGENIE_CODESIGN_IDENTITY:--}

case "$arch" in
    arm64 | x86_64) ;;
    *)
        echo "bundle.sh: unknown architecture $arch (arm64 or x86_64)" >&2
        exit 2
        ;;
esac
[ -f "$program" ] || {
    echo "bundle.sh: no program at $program" >&2
    exit 1
}

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
mkdir -p "$dist"
dist=$(cd "$dist" && pwd)
name="Routgenie-Explorer-$version-macos-$arch"
# CFBundleShortVersionString is numbers and dots: "0.15.0-rc.1" is "0.15.0".
short=${version%%-*}

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT INT TERM
app="$work/Routgenie Explorer.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources/licenses"

install -m 755 "$program" "$app/Contents/MacOS/routgenie"
sed "s/@SHORT_VERSION@/$short/g" "$here/Info.plist.in" >"$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist" >/dev/null

# The icon: one large PNG, scaled to the sizes an .icns holds.
iconset="$work/routgenie.iconset"
mkdir -p "$iconset"
source_png="$here/icon-1024.png"
for spec in 16:16x16 32:16x16@2x 32:32x32 64:32x32@2x 128:128x128 256:128x128@2x \
    256:256x256 512:256x256@2x 512:512x512; do
    px=${spec%%:*}
    label=${spec#*:}
    sips -z "$px" "$px" "$source_png" --out "$iconset/icon_$label.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/routgenie.icns"

for doc in LICENSE THIRD_PARTY_LICENSES.md THIRD_PARTY_NOTICES.md; do
    install -m 644 "$root/$doc" "$app/Contents/Resources/licenses/$doc"
done

if [ "$identity" = "-" ]; then
    codesign --force --deep --sign - "$app"
else
    codesign --force --deep --options runtime --timestamp --sign "$identity" "$app"
fi
codesign --verify --deep --strict "$app"

# The .zip keeps the bundle's links and attributes (ditto), which `zip` would lose.
rm -f "$dist/$name.zip" "$dist/$name.dmg"
ditto -c -k --keepParent "$app" "$dist/$name.zip"

stage="$work/dmg"
mkdir -p "$stage"
ditto "$app" "$stage/Routgenie Explorer.app"
ln -s /Applications "$stage/Applications"
hdiutil create -volname "Routgenie Explorer" -srcfolder "$stage" -fs HFS+ -format UDZO -ov "$dist/$name.dmg" >/dev/null
if [ "$identity" != "-" ]; then
    codesign --force --timestamp --sign "$identity" "$dist/$name.dmg"
fi

for file in "$name.zip" "$name.dmg"; do
    (cd "$dist" && shasum -a 256 "$file" >"$file.sha256")
done
echo "bundle.sh: wrote $dist/$name.dmg and $dist/$name.zip"

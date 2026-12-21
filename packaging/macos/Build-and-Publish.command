#!/bin/bash
# Double-click on a Mac: builds Routgenie Explorer for Apple silicon, makes the .dmg and
# publishes it as the "macos-latest" release on GitHub (the download page).
# Installs what is missing: Xcode command line tools, Rust, and the GitHub CLI (via Homebrew).
set -eu
cd "$(dirname "$0")/../.."
ROOT=$(pwd)

say() { printf '\n\033[1m== %s\033[0m\n' "$*"; }
fail() { printf '\n\033[31mStopped: %s\033[0m\n' "$*"; printf 'Press Return to close. '; read -r _; exit 1; }
trap 'fail "something went wrong (see the lines above)"' ERR

REPO="rwroutegenie/Routgenie-Explorer"
export ROUTGENIE_UNPORTED=1
export CARGO_PROFILE_RELEASE_FAST_DEBUG=line-tables-only

say "Xcode command line tools"
if ! xcode-select -p >/dev/null 2>&1; then
    xcode-select --install || true
    fail "Install the command line tools in the window that opened, then double-click this file again."
fi

say "Metal shader compiler (needs the full Xcode app and its Metal Toolchain)"
metal_ok() { xcrun metal --version >/dev/null 2>&1; }
if ! metal_ok; then
    if [ ! -d /Applications/Xcode.app ]; then
        open "macappstore://apps.apple.com/app/xcode/id497799835" || true
        fail "Install Xcode from the App Store (it opens now), start it once so it finishes setting up, then double-click this file again."
    fi
    sudo xcode-select -s /Applications/Xcode.app/Contents/Developer
    sudo xcodebuild -license accept || true
    xcodebuild -runFirstLaunch || true
    xcodebuild -downloadComponent MetalToolchain || true
    metal_ok || fail "The Metal compiler still doesn't run. In Terminal run: xcodebuild -downloadComponent MetalToolchain   then double-click this file again."
fi

say "Rust"
if ! command -v cargo >/dev/null 2>&1; then
    [ -f "$HOME/.cargo/env" ] || curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
fi
# shellcheck disable=SC1091
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
rustup show active-toolchain >/dev/null 2>&1 || rustup toolchain install
rustup target add aarch64-apple-darwin

say "GitHub command line tool"
if ! command -v gh >/dev/null 2>&1; then
    for b in /opt/homebrew/bin/brew /usr/local/bin/brew; do [ -x "$b" ] && eval "$("$b" shellenv)"; done
    if ! command -v brew >/dev/null 2>&1; then
        NONINTERACTIVE=0 /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
        for b in /opt/homebrew/bin/brew /usr/local/bin/brew; do [ -x "$b" ] && eval "$("$b" shellenv)"; done
    fi
    brew install gh
fi
if ! gh auth status >/dev/null 2>&1; then
    echo "Sign in to GitHub in the browser window that opens (the code is shown below)."
    gh auth login --hostname github.com --git-protocol https --web
fi

say "Newest code"
git pull --ff-only 2>/dev/null || echo "(could not update; building what is here)"
SHA=$(git rev-parse HEAD)
# The commit must be on GitHub for the release to point at it.
git branch -r --contains "$SHA" 2>/dev/null | grep -q . || fail "This commit isn't on GitHub. Use GitHub Desktop to fetch/pull the main branch and try again."

VERSION=$(sed -n '/^\[workspace.package\]/,/^\[/{s/^version = "\(.*\)"/\1/p;}' Cargo.toml | head -1)
NIGHTLY="$VERSION-nightly.$(date -u +%Y%m%d)"

say "Building (the first time takes 15-40 minutes)"
cargo build --profile release-fast -p routgenie-app --bin routgenie --target aarch64-apple-darwin --locked

say "Packaging"
rm -rf dist
sh packaging/macos/bundle.sh "$VERSION" arm64 target/aarch64-apple-darwin/release-fast/routgenie dist
hdiutil verify dist/*.dmg

D="Routgenie-Explorer-$NIGHTLY-macos-arm64"
cp dist/*-macos-arm64.dmg "dist/$D.dmg" 2>/dev/null || cp "$(ls dist/*.dmg | head -1)" "dist/$D.dmg"
cp "$(ls dist/*.zip | head -1)" "dist/$D.zip"
(cd dist && shasum -a 256 "$D.dmg" "$D.zip" > "$D.sha256")

say "Publishing to GitHub"
gh release delete macos-latest --repo "$REPO" --cleanup-tag --yes 2>/dev/null || true
gh release create macos-latest --repo "$REPO" --prerelease --target "$SHA" \
    --title "$VERSION (build ${SHA:0:7})" \
    --notes "The newest macOS build (Apple silicon), built on a Mac from commit ${SHA:0:8} on $(date -u +%Y-%m-%d). Not notarized: right-click the app and choose Open the first time." \
    "dist/$D.dmg" "dist/$D.zip" "dist/$D.sha256"

say "Done"
echo "Published: https://github.com/$REPO/releases/tag/macos-latest"
echo "The file is also in: $ROOT/dist"
open "$ROOT/dist" || true
printf 'Press Return to close. '; read -r _

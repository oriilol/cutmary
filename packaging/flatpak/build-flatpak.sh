#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
BUILD_DIR="$(realpath -m "${FLATPAK_BUILD_DIR:-$REPO_ROOT/packaging/flatpak/build}")"
OUT_DIR="$(realpath -m "${1:-$REPO_ROOT/dist}")"
ROSEMARY_BIN="${ROSEMARY_BIN:?Set ROSEMARY_BIN to the patched Rosemary executable}"
ROSEMARY_LICENSE="${ROSEMARY_LICENSE:-$(dirname "$ROSEMARY_BIN")/../../LICENSE}"
FLATPAK_BUILDER="${FLATPAK_BUILDER:-flatpak-builder}"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$REPO_ROOT/launcher/Cargo.toml" | head -n1)"
ID=org.cutmary.Cutmary

[[ "$(uname -m)" == x86_64 && -x "$ROSEMARY_BIN" && -f "$ROSEMARY_LICENSE" ]] || {
    echo "Build on x86_64 and supply the patched Rosemary binary and its license." >&2
    exit 1
}

mkdir -p "$BUILD_DIR" "$OUT_DIR"
STAGING="$(mktemp -d "$BUILD_DIR/source.XXXXXXXX")"
trap 'rm -rf "$STAGING"' EXIT
mkdir -p "$STAGING/packaging/flatpak" "$BUILD_DIR/tmp"
export TMPDIR="$BUILD_DIR/tmp"
tar -C "$REPO_ROOT" --exclude=launcher/target -cf - launcher LICENSE | tar -xf - -C "$STAGING"
cp -- "$REPO_ROOT/packaging/$ID."{desktop,metainfo.xml} "$STAGING/packaging/"
cp -- "$REPO_ROOT/packaging/flatpak/"{"$ID.yml",cargo-sources.json} "$STAGING/packaging/flatpak/"
install -Dm755 "$ROSEMARY_BIN" "$STAGING/packaging/flatpak/rosemary-bundle/rosemary"
install -Dm644 "$ROSEMARY_LICENSE" "$STAGING/packaging/flatpak/rosemary-bundle/LICENSE"

nice -n 19 ionice -c 3 "$FLATPAK_BUILDER" --user --arch=x86_64 --jobs=2 \
    --disable-rofiles-fuse --force-clean --default-branch=stable --state-dir="$BUILD_DIR/state" \
    --repo="$BUILD_DIR/repo" "$BUILD_DIR/app" "$STAGING/packaging/flatpak/$ID.yml"
OUT="$OUT_DIR/Cutmary-$VERSION-x86_64.flatpak"
flatpak build-bundle --arch=x86_64 --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo \
    "$BUILD_DIR/repo" "$STAGING/$(basename "$OUT")" "$ID" stable
mv -f "$STAGING/$(basename "$OUT")" "$OUT"
echo "==> Flatpak ready: $OUT"

#!/usr/bin/env bash
set -euo pipefail

# Builds Cutmary-<version>-x86_64.AppImage from launcher/.
#
# GTK >= 4.12, libadwaita >= 1.5 and GPU/windowing libraries come from the host.
#   ROSEMARY_BIN=/path/to/rosemary    patched Rosemary build (required)
#   SEVENZZ_BIN=/path/to/7zz         official 7-Zip (default: 7zz on PATH)
#   ROSEMARY_LICENSE / SEVENZZ_LICENSE    license file paths, if not beside their sources
#   APPIMAGETOOL=/path/to/appimagetool     defaults to PATH or an upstream download
#   APPIMAGE_RUNTIME=/path/to/runtime-x86_64  use a pre-downloaded AppImage runtime
#
# Usage: packaging/appimage/build-appimage.sh [out_dir]

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT_DIR="$(realpath -m "${1:-$REPO_ROOT/dist}")"
BUILD_DIR="$(realpath -m "${APPIMAGE_BUILD_DIR:-$REPO_ROOT/packaging/appimage/build}")"
ID="org.cutmary.Cutmary"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$REPO_ROOT/launcher/Cargo.toml" | head -n1)"

[[ "$(uname -m)" = x86_64 ]] || { echo "Build this AppImage on Linux x86_64." >&2; exit 1; }
ROSEMARY_BIN="${ROSEMARY_BIN:?Set ROSEMARY_BIN to the patched Rosemary executable}"
SEVENZZ_BIN="${SEVENZZ_BIN:-$(command -v 7zz || true)}"
[[ -x "$ROSEMARY_BIN" && -f "$ROSEMARY_BIN" ]] || { echo "Invalid ROSEMARY_BIN: $ROSEMARY_BIN" >&2; exit 1; }
[[ -x "$SEVENZZ_BIN" && -f "$SEVENZZ_BIN" ]] || { echo "Set SEVENZZ_BIN to an executable 7zz." >&2; exit 1; }
ROSEMARY_LICENSE="${ROSEMARY_LICENSE:-$(dirname "$ROSEMARY_BIN")/../../LICENSE}"
SEVENZZ_LICENSE="${SEVENZZ_LICENSE:-$(dirname "$SEVENZZ_BIN")/License.txt}"

mkdir -p "$BUILD_DIR" "$OUT_DIR"
STAGING="$(mktemp -d "$BUILD_DIR/appimage.XXXXXXXX")"
trap 'rm -rf "$STAGING"' EXIT
APPDIR="$STAGING/Cutmary.AppDir"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/launcher/target}"
export TMPDIR="$STAGING"

echo "==> Building cutmary $VERSION (release)..."
nice -n 19 ionice -c 3 cargo build -j 2 --release --locked --manifest-path "$REPO_ROOT/launcher/Cargo.toml"

echo "==> Assembling AppDir..."
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/metainfo"
install -m755 "$CARGO_TARGET_DIR/release/cutmary" "$APPDIR/usr/bin/cutmary"
install -m755 "$ROSEMARY_BIN" "$APPDIR/usr/bin/rosemary"
install -m755 "$SEVENZZ_BIN" "$APPDIR/usr/bin/7zz"
install -Dm644 "$REPO_ROOT/LICENSE" "$APPDIR/usr/share/licenses/cutmary/LICENSE"
if [[ -f "$ROSEMARY_LICENSE" ]]; then
    install -Dm644 "$ROSEMARY_LICENSE" "$APPDIR/usr/share/licenses/rosemary/LICENSE"
fi
if [[ -f "$SEVENZZ_LICENSE" ]]; then
    install -Dm644 "$SEVENZZ_LICENSE" "$APPDIR/usr/share/licenses/7zip/License.txt"
fi
install -m644 "$REPO_ROOT/packaging/$ID.desktop" "$APPDIR/usr/share/applications/$ID.desktop"
install -m644 "$REPO_ROOT/packaging/$ID.metainfo.xml" "$APPDIR/usr/share/metainfo/$ID.metainfo.xml"
for size in 16 24 32 48 64 128 256 512; do
    install -Dm644 "$REPO_ROOT/launcher/assets/icons/hicolor/${size}x${size}/apps/$ID.png" \
        "$APPDIR/usr/share/icons/hicolor/${size}x${size}/apps/$ID.png"
done
ln -sf "usr/share/applications/$ID.desktop" "$APPDIR/$ID.desktop"
cp "$REPO_ROOT/launcher/assets/icons/hicolor/256x256/apps/$ID.png" "$APPDIR/$ID.png"
ln -sf "$ID.png" "$APPDIR/.DirIcon"

cat > "$APPDIR/AppRun" <<'APPRUN'
#!/usr/bin/env bash
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/cutmary" "$@"
APPRUN
chmod +x "$APPDIR/AppRun"

APPIMAGETOOL="${APPIMAGETOOL:-$(command -v appimagetool || true)}"
if [[ -z "$APPIMAGETOOL" ]]; then
    APPIMAGETOOL="$BUILD_DIR/appimagetool-x86_64.AppImage"
    if [[ ! -x "$APPIMAGETOOL" ]]; then
        echo "==> Downloading appimagetool..."
        curl -fL --retry 3 -o "$APPIMAGETOOL" \
            https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
        chmod +x "$APPIMAGETOOL"
    fi
fi

OUT="$OUT_DIR/Cutmary-$VERSION-x86_64.AppImage"
TOOL_ARGS=(--no-appstream --mksquashfs-opt -processors --mksquashfs-opt 2)
if [[ -n "${APPIMAGE_RUNTIME:-}" ]]; then
    TOOL_ARGS+=(--runtime-file "$APPIMAGE_RUNTIME")
fi
echo "==> Packing $OUT..."
# Extract-and-run so the build also works without FUSE (containers, CI).
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 nice -n 19 ionice -c 3 \
    "$APPIMAGETOOL" "${TOOL_ARGS[@]}" "$APPDIR" "$STAGING/$(basename "$OUT")"
mv -f "$STAGING/$(basename "$OUT")" "$OUT"
echo "==> AppImage ready: $OUT"

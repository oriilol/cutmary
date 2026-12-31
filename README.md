<p align="center"><img src="assets/cutmary-logo.png" alt="Cutmary logo" width="160"></p>

# Cutmary

Cutmary is a Linux launcher for the macOS version of CapCut. It runs the app’s x86_64 code directly on Linux x86_64 through a patched Rosemary runtime, without Wine or a virtual machine. The GTK4 / Libadwaita launcher installs the official DMG locally, manages the runtime and project settings, and shows session logs.

## Get the launcher

The x86_64 AppImage and Flatpak package Cutmary, patched Rosemary and 7-Zip. Cutmary installs CapCut locally from its official DMG. The Arch package uses a patched Rosemary installed separately. [GitHub Releases](https://github.com/oriilol/cutmary/releases) · [Flatpak manifest](packaging/flatpak/org.cutmary.Cutmary.yml) · [Arch PKGBUILD](packaging/aur/PKGBUILD)

### Try the AppImage

Keep the file at a stable path, make it executable and open it. The host needs GTK 4.12+, Libadwaita 1.5+, `xdg-utils`, SDL3, turbojpeg, WebP, Vulkan with a GPU driver, libcurl, zlib, and `ffmpeg` (for H.264 video export and hardware decoding, with NVENC/NVDEC or VA-API acceleration when supported). Where FUSE is unavailable, start with `APPIMAGE_EXTRACT_AND_RUN=1 ./Cutmary-0.4.0-x86_64.AppImage`.

1. Leave **Runner** set to **Auto-detected** in Settings to use the packaged runtime.
2. From **Home**, choose **Install CapCut** to download the official DMG, or **Use local .dmg…** to select your own. Tested with CapCut 9.8.0.4799 and 9.9.0.4841. The online installer follows the current download.
3. Choose **Launch**. Cutmary clears stale zero-byte draft locks with CapCut closed. Use **Show Logs** to inspect a launch or **Stop** to end the session.
4. In CapCut, choose **Sign in**. Finish in the browser and allow **Open CapCut** when prompted. Cutmary registers `capcut://` on launch and forwards the link to the running session. The browser may ask you to approve opening the external app.

### Try the Flatpak or Arch package

Install the Flatpak bundle with `flatpak install --user ./Cutmary-0.4.0-x86_64.flatpak`. It uses the GNOME 50 runtime. Cutmary starts the included Rosemary on the host, which provides glibc 2.39 or newer and the graphics and media libraries. Browser sign-in uses `xdg-mime` from the host's `xdg-utils` package.

Install the Arch package with `sudo pacman -U ./cutmary-git-*.pkg.tar.zst`. Select the patched Rosemary executable in **Settings → Runtime (Rosemary)** or put it on PATH.

### Build from source

Install Rust 1.92+, the GTK, Libadwaita and GLib build dependencies, and `7zz`. Build Rosemary in the dedicated work directory first.

```sh
git clone https://github.com/oriilol/cutmary.git
cd cutmary
./scripts/build-rosemary.sh
nice -n 19 ionice -c 3 cargo build -j 2 --release --locked --manifest-path launcher/Cargo.toml
./launcher/target/release/cutmary
```

In **Settings → Runtime (Rosemary)**, select **Custom** and choose `work/rosemary-src/target/release/rosemary`. To build the AppImage with that same binary, run:

```sh
ROSEMARY_BIN="$PWD/work/rosemary-src/target/release/rosemary" \
  ./packaging/appimage/build-appimage.sh
```

The build writes `dist/Cutmary-<version>-x86_64.AppImage`. Set `SEVENZZ_BIN` if the official `7zz` executable is outside your PATH. [Launcher settings and packaging instructions](launcher/README.md)

### Test H.264 hardware playback from source

Hardware H.264 decoding (`VTDecompressionSession` via NVDEC → VA-API → automatic software fallback) is enabled by default in 0.3.0 (`ROSEMARY_VT_DECODE=0` or `ROSEMARY_VT_SOFTWARE=1` disables it). Build Rosemary with the FFmpeg development headers installed (on Ubuntu, `libavcodec-dev` and `libavutil-dev`). The decoder loads the matching major version of the host's `libavcodec` at runtime; missing headers, a different ABI or an unavailable device fall back cleanly to software decoding.

Close CapCut between runs. From this checkout, play the same local clip at the same preview quality for 30 seconds in each mode. Set `ROSEMARY_BIN` if the build is outside the standard work directory.

```sh
./scripts/test-playback.sh baseline
./scripts/test-playback.sh hardware
```

The script sets session-only variables (`baseline` sets `ROSEMARY_VT_DECODE=0`, `hardware` sets `ROSEMARY_VT_DECODE=1`). Both runs enable `ROSEMARY_VT_STATS=1` and `ROSEMARY_METAL_STATS=1`. Look for `decoder=nvdec` or `decoder=vaapi`, nonzero `decoded` counts, `hit` vs `miss` counts on the CoreVideo Metal texture pool, and per-layer Metal FPS (`rosemary: Metal: layers ...`). For exports routed through VideoToolbox, look for a real `encoder=Nvenc size=2560x1440` session, nonzero `encode` counts and `exit_ok=true reader_ok=true missing=0` at completion.

### Check a 2K H.264 export

Use `./scripts/check-export.py` to decode and validate an exported MP4/MOV file (codec, resolution, frame count, audio stream, and detection of corrupted near-zero YUV green frames):

```sh
./scripts/check-export.py "/path/to/export.mp4"
```

## What's new in 0.4.0

- **Visual Theme Gallery & CapCut Theme (`Settings → Appearance`)**: Replaced the plain theme dropdown with a live-preview theme card gallery featuring **CapCut** (deep studio obsidian + electric cyan), **Aurora**, **Midnight**, **Wave**, **Sakura**, **Forest**, **High Contrast**, plus standard **System**, **Dark**, and **Light** presets.
- **Direct CapCut Launch & App Menu Shortcut (`cutmary --capcut`)**: Added a **CapCut App Menu Shortcut** switch in Settings (plus a right-click *Launch CapCut Directly* desktop action) that starts CapCut directly without showing the Cutmary window. Cutmary stays quietly in the background to keep AppImages mounted and handle `capcut://` browser sign-in links, exits cleanly when CapCut closes normally, and automatically opens the Cutmary window with crash details and *Show Logs* if CapCut fails to start or crashes.
- **Cloud Downloads & Disk-Space Fix (`darwin::stat::statvfs` / `fstatvfs`)**: Implemented Darwin's 64-byte `struct statvfs` ABI with prefix path translation and >16 TiB block-size scaling in Rosemary (and blocked direct host passthrough in `divergent.rs`), fixing false "low disk space" warnings in CapCut (`libbase.dylib` / CEF) and unblocking cloud project downloads.
- **Accented / Non-ASCII Filename Support (Unicode NFD ↔ NFC)**: Extended Rosemary's path lookup fallback (`crates/prefix/src/ns/case.rs`) with `icu_normalizer` NFC folding so macOS/Qt NFD-encoded paths match Linux NFC filenames seamlessly (fixing missing media and *"Couldn't link"* errors on files containing `áéíóúñ` and other accented/international characters).
- **Gear Lever / Closed-Pipe Crash Fix**: Replaced panicking `eprintln!` calls in the launcher with fallible `stderr` writes so closing the parent wrapper (such as Gear Lever) never aborts Cutmary with `Broken pipe (os error 32)`.

## What's new in 0.3.0

- **Hardware-accelerated H.264 playback (`VTDecompressionSession`)**: Enabled by default with NVDEC → VA-API → automatic software fallback (`ROSEMARY_VT_DECODE=0` or `ROSEMARY_VT_SOFTWARE=1` to opt out), shared per-process CUDA/VA-API device contexts (~0.08 ms session open/close vs ~140 ms), and `kCFAllocatorNull` borrowed-packet support in `CoreMedia`.
- **Reliable 2K60 H.264 NVENC export (~115–120 fps, zero green frames)**: Implemented `AVAssetWriter` / `AVAssetWriterInput` / `AVAssetWriterInputPixelBufferAdaptor`, `MetalPerformanceShaders` (`MPSImageBilinearScale`, `MPSImageLanczosScale`, `MPSImageGaussianBlur`), audio `CoreMedia` buffer helpers, and a fused AVX2 BT.709 BGRA→YUV420p converter (bit-identical to scalar). Eliminates CapCut 9.9's silent fallback to corrupted green software HEVC exports.
- **Major playback & editor fluidity overhaul**:
  - Fixed multi-threaded offscreen `NSOpenGLContext` `HANDOFF` stalls (`108` stalls of 57–2,000 ms → `2` one-time 20 ms handoffs) by releasing contended primary contexts immediately on `clearCurrentContext` and capping offscreen EGL handoffs to 20 ms.
  - CoreVideo `CVPixelBufferPool` now recycles uniquely-owned Metal textures (FIFO queue with refcount guard) and tracks `rosemaryGpuWriteGeneration` on `RosemaryMTLTexture` to skip redundant GPU→CPU readbacks on read-only sampled textures.
  - Added per-layer Metal presentation stats (`ROSEMARY_METAL_STATS=1`) and `ROSEMARY_VT_STATS=1` diagnostics.
- **Audio effects & speed/pitch crash fixes**:
  - Implemented 24 missing `Accelerate` symbols (`vDSP_biquadm*`, double-precision FFTs `vDSP_fft_*D`, `vDSP_vclr*`, `vDSP_vspdp`, `vForce` `vvexpf`/`vvsqrt`, and 5 `vImageConvert_Planar*` conversions), fixing `libsamicore.dylib` `SIGSEGV` crashes on projects with audio filters/EQ.
  - Fixed Darwin x86_64 `<fenv.h>` Mach-O double-underscore data exports (`__FE_DFL_ENV`, `__FE_DFL_DISABLE_SSE_DENORMS_ENV`) and null guards, fixing `PitchTempoAdjuster` (speed/pitch adjustment) `SIGSEGV` crashes.
- **Launcher disk hygiene**: Automatically cleans orphan `*.dmg` / `*.dmg.part` files in `~/.cache/cutmary/` and abandoned `staging/` / `CapCut.app.old` installer leftovers on startup and after install.

## What's new in 0.2.0

- **Native fractional HiDPI rendering**: Crisp native-resolution rendering on fractional Wayland scales (e.g. 2560×1440 at 1.25×) with automatic Metal layer `contentsScale` synchronization (`ROSEMARY_NO_FRACTIONAL_HIDPI=1` to opt out).
- **Hardware-accelerated H.264 export**: VideoToolbox compression automatically selects `h264_nvenc` (NVIDIA) or `h264_vaapi` (AMD / Intel) with transparent fallback to `libx264` (`ROSEMARY_VT_SOFTWARE=1` forces software encoding), plus the `____chkstk_darwin` x86_64 stack-probe export required by `libcccreator.dylib`.
- **Linux XDG user folders & desktop notifications**: File dialogs and standard macOS user folders (`Desktop`, `Downloads`, `Documents`, `Pictures`, `Music`, and `Videos` for Save/Movies panels) map directly to your real Linux XDG directories while keeping CapCut projects intact inside the prefix (`ROSEMARY_ISOLATE_USER_DIRS=1` to isolate). `UserNotifications.framework` and `NSUserNotificationCenter` bridge local notifications directly to native Linux desktop notifications (`notify-send` / D-Bus; `ROSEMARY_NO_NOTIFICATIONS=1` to mute).
- **Wayland window, modal & Flutter/Lynx input fixes**: Restored the editor maximize button (`NSWindowStyleMaskResizable` updates after show), fixed `NSWindow -orderWindow:relativeTo:` and floating overlay (`EditPilot`) focus ping-pong with `SDL_MOUSE_FOCUS_CLICKTHROUGH=1`, stacked nested `NSApplication` modal sessions, wired `NSViewController` into the responder chain, and fixed flipped `NSView -convertPointToBacking:` Y-axis sign so Lynx/Flutter modals (such as the Pro-feature prompt) receive clicks accurately.
- **Responsiveness & runtime fixes**: Cached case-insensitive directory lookups (eliminating multi-second Btrfs/filesystem stalls on large asset caches), pooled Metal command-buffer staging buffers, 60 Hz pacing for hidden `CAMetalLayer` views (preventing ~1000 FPS GPU saturation), Metal 3 capability queries (`PSOCacheOpt` crash fix), CEF `vDSP` FFT/vector ops, in-process `ioreg`/`sw_vers`/`IOPlatformExpertDevice` emulation, and fixed volume free-space reporting for cloud downloads.
- **Clean session exit detection**: Closing CapCut normally no longer triggers a false crash notification in Cutmary when CapCut exits via `SIGKILL` after Qt teardown.

## Current status

Verified on CachyOS x86_64 with KDE Plasma Wayland at 2560×1440 and 1.25× scale, using an NVIDIA GeForce RTX 5060 Ti (CapCut 9.9.0.4841 on 31 December 2026).

| Workflow | Result on this system |
| --- | --- |
| Start CapCut and open a project | Home and editor render natively at 2560×1440 (1.25× fractional scale). Maximizing the editor fills the window. |
| Import and edit media | Photos and MP4 videos import, preview and play on the timeline. SDF text and effects render. |
| Play media from Library | Photos and videos load and play. |
| Open Wayland menus and popups | Context menus, export dropdowns and timeline drag tooltips work. |
| File dialogs & default folders | Open/Save panels default to real Linux XDG folders (`Videos`, `Desktop`, `Downloads`, `Documents`, `Pictures`, `Music`). |
| Export H.264 MP4 | Export uses GPU hardware encoding (`h264_nvenc` / `h264_vaapi`) with automatic `libx264` fallback. |
| Sign in with a Pro account | The CEF dialog opens the browser and the `capcut://` callback completes sign-in. |
| Open the Pro subscription window | **Subscription Service** renders and closes cleanly. |

The handoff records the live runtime tests and the launcher smoke tests. [Verification notes](HANDOFF.md)

## Architecture & Patch Series

All Rosemary modifications live as five clean, auditable patches in [`patches/`](patches/) pinned to upstream Rosemary commit `411f2844cbd44754f727c2ebd22d7a168a506097`:

```
patches/
├── 01-darwin-gcd-mach-net-sandbox.patch   # GCD barriers/queues/sources, OSAtomic, kevent64, Mach traps/exception ports, DNS/notifyd, __sandbox_ms, kern.uuid, in-process ioreg/sw_vers, cached case-folding
├── 02-cf-foundation-iokit-coretext.patch  # Per-thread NSRunLoop fix, NSString/NSData/NSBundle/NSTimeZone, CFNotificationCenter, volume capacity keys, XDG user dirs, DiskArbitration, CoreText, IOKit platform service
├── 03-security-tls-codesign.patch         # Real LC_CODE_SIGNATURE CodeDirectory parser (SecCodeCopySigningInformation), SSL SecTrust + 48-byte CSSM evidence
├── 04-appkit-coregraphics-globals.patch   # NSColor/NSWorkspace/CoreGraphics/ImageIO/LaunchServices/Carbon HotKeys, 445 framework globals, native fractional Wayland HiDPI, XDG open/save panels, titlebar accessories, QuickLook
└── 05-media-pipeline-metal-corevideo-runtime.patch  # CVMetal/CVOpenGL texture caches, VideoToolbox NVENC/VA-API/x264 encoder, Accelerate (vImage/vDSP), AVFoundation/AudioToolbox, Metal staging buffer pooling & reflection, C++ unwinding for dlopen'ed images
```

### Technical Highlights

1. **Per-thread `NSRunLoop` Isolation (`crates/foundation/src/timer.rs`)**
   Upstream Rosemary mapped both `+currentRunLoop` and `+mainRunLoop` to a single main-thread `CFRunLoop`. Under CEF + Qt 6, Chromium worker threads calling `[[NSRunLoop currentRunLoop] runMode:beforeDate:]` pumped Qt's main-thread `QCocoaEventDispatcher` timers concurrently with the main thread, causing cross-thread `QObject` races. Each thread now owns an isolated `NSRunLoop` backed by `corefoundation::runloop::current()`.
2. **Real Mach-O `LC_CODE_SIGNATURE` Inspection (`crates/security/src/codesign.rs`)**
   `libvideoeditor.dylib` validates the host executable's Apple code signature (`kSecCodeInfoIdentifier`, `kSecCodeInfoTeamIdentifier`, `kSecCodeInfoFlags`) via `SecCodeCopySigningInformation` before initializing its internal Lyra RPC services. Instead of bypassing the check, Rosemary now parses the binary's actual `CS_CodeDirectory` blob directly from `LC_CODE_SIGNATURE`.
3. **Exact 48-Byte `CSSM_TP_APPLE_EVIDENCE_INFO` & `notify_register_file_descriptor` Pipe Lifetime**
   Fixed Cronet TLS verification (`SecTrustGetResult` struct layout matching macOS LP64) and Chromium's `FileDescriptorWatcherPosix` crash by keeping the write end of `notifyd` pipes open in a global table until `notify_cancel`.
4. **XNU-Accurate `task_get_exception_ports` Default Entry**
   ByteDance's `Parfait.framework` indexes `ports[count - 1]` unconditionally after `KERN_SUCCESS`. Matching XNU's behavior (returning 1 entry with `MACH_PORT_NULL` when no custom handler is registered) prevents an unsigned underflow (`0xFFFFFFFF`) `SIGBUS`.
5. **Hardware VideoToolbox Encoding & Low-Overhead I/O (`crates/videotoolbox`, `crates/prefix`, `crates/metal`)**
   VideoToolbox H.264 compression probes and caches `h264_nvenc` → `h264_vaapi` → `libx264` while reusing per-session YUV scratch buffers. Case-insensitive path lookups cache directory metadata (with an `AllLowercase` zero-map fast path for large hash caches), and Metal command-buffer snapshots recycle pooled staging buffers instead of creating/destroying Vulkan buffers every frame.

---

## Requirements

- **OS:** Linux `x86_64` (tested on CachyOS / Arch Linux with KDE Plasma Wayland + XWayland)
- **Toolchain:** Rust (`cargo` / `rustc`), `git`, `python3`, `curl`, `7zz` (7-Zip)
- **System libraries & tools:** SDL3, libcurl, zlib, turbojpeg, WebP, Vulkan with a GPU driver, and `ffmpeg` (for H.264 export; GPU drivers with NVENC or VA-API enable hardware-accelerated export). The AppImage can use FUSE 3.

On Arch Linux / CachyOS:
```bash
sudo pacman -S --needed git rust curl 7zip python sdl3 zlib libjpeg-turbo libwebp vulkan-icd-loader gtk4 libadwaita xdg-utils fuse3 ffmpeg
```

---

## Manual runtime workflow

```bash
# 1. Clone this repository
git clone https://github.com/oriilol/cutmary.git
cd cutmary

# 2. Clone upstream Rosemary, apply our patch series, and build with two jobs
./scripts/build-rosemary.sh

# 3. Download the latest macOS CapCut DMG directly from ByteDance's CDN & restore QML symlinks
./scripts/fetch-capcut-dmg.sh

# 4. (Optional) Strip arm64 slices to save ~1.12 GB
python3 ./scripts/thin-x86_64.py ./work/extracted/CapCut.app

# 5. With CapCut closed, remove stale empty locks before a manual launch
drafts="$HOME/.local/share/rosemary/prefixes/default/root/Users/$USER/Movies/CapCut/User Data/Projects/com.lveditor.draft"
if [ -d "$drafts" ]; then
    find "$drafts" -mindepth 2 -maxdepth 2 -type f -name '*.locked' -size 0c -delete
fi
(ulimit -c 0; ./work/rosemary-src/target/release/rosemary run --new-instance ./work/extracted/CapCut.app)
```

---

## Credits

- [**Rosemary (`microlift/rosemary`)**](https://github.com/microlift/rosemary) — the incredible Rust macOS-on-Linux compatibility layer that makes running native `x86_64` Darwin apps on Linux possible.
- **CapCut** is a trademark and proprietary product of ByteDance Ltd. All rights belong to their respective owners.

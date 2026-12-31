# Cutmary Launcher

A native **GTK4 + Libadwaita** launcher (Rust) that installs the official macOS
CapCut and runs it on Linux through [Rosemary](https://github.com/microlift/rosemary).
It never bundles CapCut: on first launch it downloads the official DMG from
ByteDance's CDN and prepares it locally.

## What it does

**Home**
- **Install CapCut** runs the setup pipeline with live progress:
  resolve the latest DMG (Homebrew cask metadata) → resumable download →
  SHA-256 check → `7zz` extraction → restore the internal QML/framework
  symlinks 7-Zip refuses → thin universal Mach-O binaries to `x86_64`
  (≈1.1 GB saved) → atomic swap into place.
- **Use local .dmg…** installs from a DMG you already have.
- **Launch** runs `rosemary run --new-instance CapCut.app`. While CapCut is
  running the button shows **Running…** next to **Stop**, which sends SIGTERM
  to the process group and SIGKILL after 5 s.
- **Browser sign-in** registers Cutmary as the desktop handler for `capcut://`
  when you launch CapCut. Choose **Open CapCut** after signing in. Cutmary
  reuses the session's Rosemary binary, prefix and bundle and leaves the
  login URL out of the launcher log.
- **Show Logs** opens a live viewer for `latest.log`, with Copy and Open Logs Folder buttons.
- If CapCut exits with an error, Cutmary opens or restores its window, shows
  the exit status and offers **Show Logs**. The session log retains the output
  from Rosemary.
- Before every launch, while no CapCut instance is running, the 0-byte
  `*.locked` markers that a crashed CapCut leaves in
  `com.lveditor.draft/<draft>/` are removed and logged. Without this, those
  projects refuse to open.
- A banner lists missing system requirements. You can still choose **Launch**.

**Settings**
- *Cutmary*: version + GitHub Releases update check, theme, advanced mode.
- *CapCut Installation*: status and size, Reinstall / Repair, arm64 thinning,
  projects folder, and **Repair Drafts**. Repair Drafts cleans stale locks,
  restores a missing or empty `draft_info.json` from CapCut's
  `draft_info.json.bak`, and offers to archive drafts that can't be restored
  into `Projects/Cutmary Archived Drafts` (it never deletes them).
- *Runtime (Rosemary)*: runner (auto / bundled / custom), prefix directory,
  prefix status with `rosemary prefix create|repair`.
- *System Requirements*: `libturbojpeg.so.0`, `libwebpdecoder.so.3`/`libwebp.so.7`,
  `libSDL3.so.0`, `libvulkan.so.1`, a Vulkan ICD and 7-Zip. The Flatpak checks
  libraries on the host and finds its extractor inside the sandbox. When a
  requirement is missing, Settings shows a distro-specific install command
  where available.
- *Graphics & Window*: decorations, application menu, Vulkan present mode, fault handler,
  Ctrl editing shortcuts, custom environment variables (advanced).

| Setting | Rosemary variable |
| --- | --- |
| Window Decorations: Native / Client | `ROSEMARY_DECORATIONS=server` / `client` |
| Application Menu: Auto (default) / Hidden / Strip / Titlebar | `ROSEMARY_MENU=none` on Wayland (unset elsewhere) / `none` / `strip` / `titlebar` |
| Vulkan Presentation Mode | `ROSEMARY_METAL_PRESENTATION_MODE=fifo\|fifo_relaxed\|mailbox\|immediate` |
| Keep Fault Handler (default on) | `ROSEMARY_KEEP_FAULT_HANDLER=1` |
| Ctrl for Editing Shortcuts (default on) | `ROSEMARY_CONTROL_EDIT_KEYS=1` |
| Prefix Directory | `ROSEMARY_PREFIX=<dir>` |
| Log All Unbound Imports (advanced) | `ROSEMARY_UNBOUND_DETAIL=all` |
| Custom Environment Variables (advanced) | applied last, override the above |

All of these variables exist in the Rosemary revision pinned by `scripts/build-rosemary.sh`.

## Files

| Path | Contents |
| --- | --- |
| `~/.config/cutmary/config.toml` | settings |
| `~/.local/share/cutmary/CapCut.app` | prepared CapCut bundle |
| `~/.local/share/cutmary/install.toml` | installed version, thinning savings |
| `~/.local/share/cutmary/logs/latest.log` | launcher + Rosemary output (`previous.log` = last session) |
| `~/.cache/cutmary/` | in-progress DMG download (resumable; orphan `*.dmg`/`*.dmg.part` cleaned automatically on startup and after install) |
| `~/.local/share/rosemary/prefixes/default` | Rosemary prefix (CapCut projects live under `root/Users/<you>/Movies/CapCut`) |

Closing Cutmary's window during a CapCut session hides the launcher. This keeps
the AppImage available to Rosemary's helpers and lets the browser reach the
active session. Opening Cutmary again brings the window back. If the launcher
process exits while CapCut keeps running, a later launch can reattach through
`session.pid`.

On the AppImage, keep the file at a stable path. If you move it, use **Launch**
again to refresh the link handler. `xdg-mime query default x-scheme-handler/capcut`
shows the desktop entry in use. Start with
`APPIMAGE_EXTRACT_AND_RUN=1 ./Cutmary-0.4.0-x86_64.AppImage` if FUSE is unavailable.

## Build

Needs Rust 1.92+, GTK ≥ 4.12, libadwaita ≥ 1.5 and `glib-compile-resources`.
At runtime you also need `7zz` (Arch package `7zip`), Cutmary's patched Rosemary
and `xdg-utils` for browser sign-in.

```bash
cd launcher
nice -n 19 ionice -c 3 cargo build -j 2 --release --locked
./target/release/cutmary
```

## Tests

```bash
nice -n 19 ionice -c 3 cargo test -j 2 --locked
nice -n 19 ionice -c 3 cargo clippy -j 2 --locked --all-targets
```

The end-to-end install test is opt-in. It downloads about 1.3 GB:

```bash
CUTMARY_E2E_DIR="$PWD/../work/cutmary-e2e" \
  nice -n 19 ionice -c 3 cargo test -j 2 --release --locked -- --ignored e2e --nocapture
# optional: CUTMARY_E2E_DMG=/path/CapCut.dmg  SEVENZZ=/path/7zz
```

## Layout

```
src/main.rs         application setup, resources, CSS, accelerators
src/oauth.rs        capcut:// validation and desktop handler registration
src/config.rs       XDG paths + TOML config
src/installer.rs    download, verify, 7-Zip extraction, symlink restoration, pipeline
src/macho.rs        native FAT Mach-O → x86_64 thinner
src/runner.rs       runner discovery, command/env builder, process sessions, prefix status
src/drafts.rs       stale draft lock cleanup, damaged-draft restore/archive, running-CapCut check
src/preflight.rs    host library / Vulkan ICD checks with distro install hints
src/update.rs       GitHub Releases check
src/logging.rs      shared log file
src/ui/             controller (state + background work), window, home, settings, logs
assets/             app icons, symbolic icons, stylesheet (compiled into a GResource)
```

## Packages

- **AppImage**. From the repository root, set `ROSEMARY_BIN` to the patched
  executable and run `./packaging/appimage/build-appimage.sh`. Use
  `SEVENZZ_BIN` for a local copy of the official `7zz`. The builder takes
  `ROSEMARY_LICENSE` and `SEVENZZ_LICENSE` when the license files are stored
  separately. GTK, Libadwaita and the runtime's GPU and windowing libraries
  are provided by the host. The GitHub Actions workflow builds a downloadable
  artifact on demand from `main` and attaches the AppImage and SHA-256 to
  published releases with a matching version tag from `main`.
- **Arch**. Run `makepkg -si` in `packaging/aur` to build the launcher recipe.
  Install a patched `rosemary` on PATH or select its executable under
  **Settings → Runtime (Rosemary)**.
- **Flatpak**. The bundle needs the GNOME 50 runtime and includes patched
  Rosemary and 7-Zip. Cutmary runs the included Rosemary on the host through
  `flatpak-spawn` and uses host `xdg-mime` to register the exported desktop
  entry. [Flatpak manifest](../packaging/flatpak/org.cutmary.Cutmary.yml)

To build the Flatpak bundle from the repository root, install Flatpak Builder,
`org.gnome.Sdk//50` and `org.freedesktop.Sdk.Extension.rust-stable//25.08`.
Use a patched Rosemary built for the host systems you want to support.

```sh
ROSEMARY_BIN="$PWD/work/rosemary-src/target/release/rosemary" \
  ./packaging/flatpak/build-flatpak.sh
```

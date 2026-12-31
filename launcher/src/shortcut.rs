//! Standalone "CapCut" application-menu shortcut (`cutmary --capcut`).
//!
//! Launches CapCut directly without showing the Cutmary window unless CapCut
//! is not installed, fails to start, or exits unexpectedly.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use gtk::{gio, glib};

use crate::config::{APP_ID, Paths};
use crate::util;

pub const CAPCUT_DESKTOP_ID: &str = "org.cutmary.Cutmary.CapCut.desktop";
const EMBEDDED_ICON_RESOURCE: &str = "/org/cutmary/Cutmary/icons/256x256/apps/org.cutmary.Cutmary.png";

/// Where `~/.local/share/applications/org.cutmary.Cutmary.CapCut.desktop` lives.
pub fn desktop_file_path(paths: &Paths) -> PathBuf {
    applications_dir(paths).join(CAPCUT_DESKTOP_ID)
}

fn applications_dir(paths: &Paths) -> PathBuf {
    if paths.in_flatpak {
        if let Some(host_data) = std::env::var_os("HOST_XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
        {
            return host_data.join("applications");
        }
        return paths.home.join(".local/share/applications");
    }
    glib::user_data_dir().join("applications")
}

/// Whether the standalone CapCut shortcut currently exists on disk.
pub fn is_installed(paths: &Paths) -> bool {
    desktop_file_path(paths).is_file()
}

/// Formats an absolute executable path safely for a Desktop Entry `Exec=` line.
pub fn quote_desktop_exec_arg(program: &Path) -> Result<String, String> {
    let program = program
        .to_str()
        .filter(|path| !path.chars().any(char::is_control))
        .ok_or("The path to Cutmary cannot be written to a desktop entry")?;
    let mut exec = String::from("\"");
    for ch in program.chars() {
        match ch {
            '%' => exec.push('%'),
            '"' | '`' | '$' | '\\' => exec.push('\\'),
            _ => {}
        }
        exec.push(ch);
    }
    exec.push('"');
    Ok(exec)
}

/// Builds the `.desktop` file contents for the standalone CapCut entry.
pub fn build_desktop_entry(exec: &str, icon: &str) -> glib::KeyFile {
    let key = glib::KeyFile::new();
    let group = "Desktop Entry";
    key.set_string(group, "Type", "Application");
    key.set_string(group, "Name", "CapCut");
    key.set_string(group, "GenericName", "Video Editor");
    key.set_string(group, "Comment", "Starts CapCut without opening Cutmary");
    key.set_string(group, "Exec", exec);
    key.set_string(group, "Icon", icon);
    key.set_boolean(group, "Terminal", false);
    key.set_string(group, "Categories", "AudioVideo;Video;AudioVideoEditing;");
    key.set_string(group, "Keywords", "CapCut;video;editor;Cutmary;");
    key.set_boolean(group, "StartupNotify", true);
    key
}

fn resolve_exec_and_icon(paths: &Paths) -> Result<(String, String), String> {
    if paths.in_flatpak {
        return Ok((format!("flatpak run {APP_ID} --capcut"), APP_ID.to_owned()));
    }

    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    let image = std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute() && util::is_executable(path));

    if image.is_none()
        && util::which("cutmary").and_then(|p| p.canonicalize().ok()).as_ref() == Some(&current)
    {
        return Ok(("cutmary --capcut".to_owned(), APP_ID.to_owned()));
    }

    let program = image.as_deref().unwrap_or(&current);
    let mut exec = quote_desktop_exec_arg(program)?;
    if image.is_some()
        && std::env::var_os("APPIMAGE_EXTRACT_AND_RUN").as_deref() == Some("1".as_ref())
    {
        exec.push_str(" --appimage-extract-and-run");
    }
    exec.push_str(" --capcut");

    // Portable AppImages unmount when closed, so copy the icon to a stable
    // location under ~/.local/share/cutmary/icons/ for desktop menus.
    let icon = ensure_persistent_icon(paths).unwrap_or_else(|| APP_ID.to_owned());
    Ok((exec, icon))
}

fn ensure_persistent_icon(paths: &Paths) -> Option<String> {
    let icon_path = paths.data_dir.join("icons").join(format!("{APP_ID}.png"));
    let data = gio::resources_lookup_data(EMBEDDED_ICON_RESOURCE, gio::ResourceLookupFlags::NONE).ok()?;
    if let Some(parent) = icon_path.parent() {
        std::fs::create_dir_all(parent).ok()?;
    }
    std::fs::write(&icon_path, data.as_ref()).ok()?;
    icon_path.to_str().map(str::to_owned)
}

fn refresh_desktop_database(dir: &Path, in_flatpak: bool) {
    let mut cmd = if in_flatpak {
        let mut c = Command::new("flatpak-spawn");
        c.args(["--host", "update-desktop-database"]);
        c
    } else {
        Command::new("update-desktop-database")
    };
    let _ = cmd.arg(dir).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

/// Installs or updates the standalone "CapCut" application-menu shortcut.
pub fn install(paths: &Paths) -> Result<PathBuf, String> {
    let (exec, icon) = resolve_exec_and_icon(paths)?;
    let entry = build_desktop_entry(&exec, &icon);
    let dir = applications_dir(paths);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
    let path = dir.join(CAPCUT_DESKTOP_ID);
    entry.save_to_file(&path).map_err(|e| format!("Could not write {}: {e}", path.display()))?;
    refresh_desktop_database(&dir, paths.in_flatpak);
    Ok(path)
}

/// Removes the standalone "CapCut" application-menu shortcut if it exists.
pub fn remove(paths: &Paths) -> Result<(), String> {
    let path = desktop_file_path(paths);
    match std::fs::remove_file(&path) {
        Ok(()) => {
            if let Some(dir) = path.parent() {
                refresh_desktop_database(dir, paths.in_flatpak);
            }
            Ok(())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("Could not remove {}: {e}", path.display())),
    }
}

/// Keeps an existing shortcut pointing at the current AppImage/binary location.
pub fn refresh_if_installed(paths: &Paths) {
    if is_installed(paths) {
        let _ = install(paths);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_direct_launch_desktop_entry() {
        let entry = build_desktop_entry("\"/home/user/Cutmary.AppImage\" --capcut", "/icons/cutmary.png");
        assert_eq!(entry.string("Desktop Entry", "Name").unwrap(), "CapCut");
        assert_eq!(
            entry.string("Desktop Entry", "Comment").unwrap(),
            "Starts CapCut without opening Cutmary"
        );
        assert_eq!(
            entry.string("Desktop Entry", "Exec").unwrap(),
            "\"/home/user/Cutmary.AppImage\" --capcut"
        );
        assert_eq!(entry.string("Desktop Entry", "Icon").unwrap(), "/icons/cutmary.png");
        assert!(!entry.boolean("Desktop Entry", "Terminal").unwrap());
    }

    #[test]
    fn quotes_special_characters_in_exec_path() {
        assert_eq!(
            quote_desktop_exec_arg(Path::new("/home/u/My Cutmary-50%$`\\\".AppImage")).unwrap(),
            "\"/home/u/My Cutmary-50%%\\$\\`\\\\\\\".AppImage\""
        );
        assert!(quote_desktop_exec_arg(Path::new("/home/u/bad\npath")).is_err());
    }
}

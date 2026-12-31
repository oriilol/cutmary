//! Desktop registration and command-line intake for CapCut browser callbacks.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use gtk::glib;

use crate::{config::APP_ID, util};

const MIME_TYPE: &str = "x-scheme-handler/capcut";
const DESKTOP_ID: &str = concat!("org.cutmary.Cutmary", ".desktop");
const LOCAL_DESKTOP_ID: &str = concat!("org.cutmary.Cutmary", ".OpenCapCut.desktop");

/// What a `cutmary` invocation asked the launcher to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchAction<'a> {
    /// Open the launcher window normally.
    ShowLauncher,
    /// Launch CapCut directly without showing the launcher window unless it
    /// is not installed, fails to start, or exits unexpectedly.
    LaunchCapCut,
    /// Forward a `capcut://` browser callback URI to the running session.
    OpenCallback(&'a str),
}

/// Parses CLI arguments after argv[0], keeping any OAuth URI byte-for-byte.
pub fn parse_args(args: &[OsString]) -> Result<LaunchAction<'_>, &'static str> {
    match args {
        [] => Ok(LaunchAction::ShowLauncher),
        [arg] if arg == "--capcut" || arg == "--launch" => Ok(LaunchAction::LaunchCapCut),
        [arg] => arg
            .to_str()
            .filter(|uri| {
                uri.split_once("://").is_some_and(|(scheme, rest)| {
                    scheme.eq_ignore_ascii_case("capcut")
                        && !rest.is_empty()
                        && !rest.chars().any(|c| c.is_control() || c.is_whitespace())
                })
            })
            .map(LaunchAction::OpenCallback)
            .ok_or("Usage: cutmary [--capcut | capcut://URL]"),
        _ => Err("Usage: cutmary [--capcut | capcut://URL]"),
    }
}

/// GIO applies the Desktop Entry string escaping on top of the Exec quoting.
fn desktop_entry(program: &Path, extract_image: bool) -> Result<glib::KeyFile, String> {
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
    if extract_image {
        exec.push_str(" --appimage-extract-and-run");
    }
    exec.push_str(" %u");

    let key = glib::KeyFile::new();
    let group = "Desktop Entry";
    key.set_string(group, "Type", "Application");
    key.set_string(group, "Name", "Cutmary");
    key.set_string(group, "Icon", APP_ID);
    key.set_string(group, "Exec", &exec);
    key.set_string(group, "MimeType", &format!("{MIME_TYPE};"));
    key.set_boolean(group, "NoDisplay", true);
    Ok(key)
}

fn native_desktop_id() -> Result<&'static str, String> {
    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    let data = glib::user_data_dir();
    let image =
        std::env::var_os("APPIMAGE").map(PathBuf::from).filter(|path| path.is_absolute() && util::is_executable(path));
    if image.is_none()
        && util::which("cutmary").and_then(|p| p.canonicalize().ok()).as_ref() == Some(&current)
        && std::iter::once(&data)
            .chain(glib::system_data_dirs().iter())
            .any(|dir| dir.join("applications").join(DESKTOP_ID).is_file())
    {
        return Ok(DESKTOP_ID);
    }

    // AppImage's mounted executable is temporary. Use the outer image path
    // so desktop and browser launches still work after it is unmounted.
    let extract_image =
        image.is_some() && std::env::var_os("APPIMAGE_EXTRACT_AND_RUN").as_deref() == Some("1".as_ref());
    let entry = desktop_entry(image.as_deref().unwrap_or(&current), extract_image)?;
    let applications = data.join("applications");
    std::fs::create_dir_all(&applications).map_err(|e| e.to_string())?;
    entry.save_to_file(applications.join(LOCAL_DESKTOP_ID)).map_err(|e| e.to_string())?;
    Ok(LOCAL_DESKTOP_ID)
}

pub fn register(in_flatpak: bool) -> Result<(), String> {
    let (mut command, desktop_id) = if in_flatpak {
        let mut command = Command::new("flatpak-spawn");
        command.args(["--host", "xdg-mime"]);
        (command, DESKTOP_ID)
    } else {
        (Command::new("xdg-mime"), native_desktop_id()?)
    };
    let status = command
        .args(["default", desktop_id, MIME_TYPE])
        .stdin(Stdio::null())
        .status()
        .map_err(|e| format!("Could not run xdg-mime: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("xdg-mime could not register Cutmary ({status})")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn callback_keeps_oauth_query_and_fragment_byte_for_byte() {
        let uri = "CaPCut://oauth/return?value=A%2fb+%26&state=one#two";
        assert_eq!(parse_args(&[uri.into()]), Ok(LaunchAction::OpenCallback(uri)));
        assert_eq!(parse_args(&[]), Ok(LaunchAction::ShowLauncher));
        assert_eq!(parse_args(&["--capcut".into()]), Ok(LaunchAction::LaunchCapCut));
        assert_eq!(parse_args(&["--launch".into()]), Ok(LaunchAction::LaunchCapCut));
    }

    #[test]
    fn callback_rejects_other_schemes_control_characters_and_extra_arguments() {
        for uri in ["https://example.org", "capcut://", "capcut://a\nb", "capcut://a b", "--new-instance"] {
            assert!(parse_args(&[uri.into()]).is_err());
        }
        assert!(parse_args(&["capcut://a".into(), "capcut://b".into()]).is_err());
        assert!(parse_args(&["--capcut".into(), "extra".into()]).is_err());
    }

    #[test]
    fn portable_handler_quotes_the_image_path_without_expanding_literals() {
        let entry = desktop_entry(Path::new("/home/user/My Cutmary-50%$`\\\".AppImage"), false).unwrap();
        assert_eq!(
            entry.string("Desktop Entry", "Exec").unwrap(),
            "\"/home/user/My Cutmary-50%%\\$\\`\\\\\\\".AppImage\" %u"
        );
        assert!(entry.to_data().contains("MimeType=x-scheme-handler/capcut;"));
        assert!(desktop_entry(Path::new("/home/user/line\nbreak"), false).is_err());
    }

    #[test]
    fn portable_handler_keeps_extract_and_run_enabled_for_callback_invocations() {
        let entry = desktop_entry(Path::new("/home/user/Cutmary.AppImage"), true).unwrap();
        assert_eq!(
            entry.string("Desktop Entry", "Exec").unwrap(),
            "\"/home/user/Cutmary.AppImage\" --appimage-extract-and-run %u"
        );
    }
}

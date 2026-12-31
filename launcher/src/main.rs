//! Cutmary: a native GTK4/Libadwaita launcher that installs the official macOS
//! CapCut and runs it on Linux through the Rosemary compatibility runtime.

mod config;
mod drafts;
mod installer;
mod logging;
mod macho;
mod oauth;
mod preflight;
mod runner;
mod shortcut;
mod ui;
mod update;
mod util;

use std::cell::RefCell;
use std::io::Write;
use std::rc::{Rc, Weak};

use adw::prelude::*;
use gtk::{gdk, gio, glib};

use crate::config::APP_ID;
use crate::oauth::LaunchAction;

fn ensure_controller(
    app: &adw::Application,
    slot: &RefCell<Weak<ui::controller::Controller>>,
    present_window: bool,
) -> Rc<ui::controller::Controller> {
    if let Some(ctl) = slot.borrow().upgrade() {
        if present_window && let Some(window) = ctl.window() {
            window.present();
        }
        return ctl;
    }
    let ctl = ui::controller::Controller::new();
    *slot.borrow_mut() = Rc::downgrade(&ctl);
    let window = ui::window::build(app, ctl.clone());
    if present_window {
        window.present();
    }
    ctl
}

fn main() -> glib::ExitCode {
    gio::resources_register_include!("cutmary.gresource").expect("embedded resources are valid");
    glib::set_application_name("Cutmary");

    let app =
        adw::Application::builder().application_id(APP_ID).flags(gio::ApplicationFlags::HANDLES_COMMAND_LINE).build();
    app.connect_startup(|app| {
        if let Some(display) = gdk::Display::default() {
            gtk::IconTheme::for_display(&display).add_resource_path("/org/cutmary/Cutmary/icons");
            let css = gtk::CssProvider::new();
            css.load_from_resource("/org/cutmary/Cutmary/style.css");
            gtk::style_context_add_provider_for_display(&display, &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        }
        gtk::Window::set_default_icon_name(APP_ID);
        app.set_accels_for_action("win.quit", &["<Control>q"]);
        app.set_accels_for_action("win.logs", &["<Control>l"]);
        app.set_accels_for_action("window.close", &["<Control>w"]);
    });
    let controller = Rc::new(RefCell::new(Weak::<ui::controller::Controller>::new()));
    app.connect_activate({
        let controller = controller.clone();
        move |app| {
            ensure_controller(app, &controller, true);
        }
    });
    app.connect_command_line(move |app, command_line| {
        match oauth::parse_args(&command_line.arguments()[1..]) {
            Ok(LaunchAction::ShowLauncher) => {
                ensure_controller(app, &controller, true);
            }
            Ok(LaunchAction::LaunchCapCut) => {
                let ctl = ensure_controller(app, &controller, false);
                ctl.launch_direct(app);
            }
            Ok(LaunchAction::OpenCallback(uri)) => {
                let ctl = ensure_controller(app, &controller, false);
                if let Err(error) = ctl.open_capcut_url(uri) {
                    let _ = writeln!(std::io::stderr(), "cutmary: {error}");
                    return glib::ExitCode::FAILURE;
                }
            }
            Err(error) => {
                let _ = writeln!(std::io::stderr(), "cutmary: {error}");
                return glib::ExitCode::FAILURE;
            }
        }
        glib::ExitCode::SUCCESS
    });
    app.run()
}

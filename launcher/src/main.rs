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
mod ui;
mod update;
mod util;

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use adw::prelude::*;
use gtk::{gdk, gio, glib};

use crate::config::APP_ID;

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
            if let Some(window) = controller.borrow().upgrade().and_then(|ctl| ctl.window()) {
                window.present();
                return;
            }
            let ctl = ui::controller::Controller::new();
            *controller.borrow_mut() = Rc::downgrade(&ctl);
            ui::window::build(app, ctl).present();
        }
    });
    app.connect_command_line(move |app, command_line| {
        match oauth::callback_arg(&command_line.arguments()[1..]) {
            Ok(None) => app.activate(),
            Ok(Some(uri)) => {
                if controller.borrow().upgrade().is_none() {
                    app.activate();
                }
                let ctl = controller.borrow().upgrade().expect("activation creates a controller");
                if let Err(error) = ctl.open_capcut_url(uri) {
                    eprintln!("cutmary: {error}");
                    return glib::ExitCode::FAILURE;
                }
            }
            Err(error) => {
                eprintln!("cutmary: {error}");
                return glib::ExitCode::FAILURE;
            }
        }
        glib::ExitCode::SUCCESS
    });
    app.run()
}

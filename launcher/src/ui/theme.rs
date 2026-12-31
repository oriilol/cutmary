//! Launcher color themes (Libadwaita CSS palette overrides + preview metadata).

use adw::ColorScheme;
use gtk::gdk;

use crate::config::Theme;

/// Preview swatch colors used both for live CSS generation and for the Settings
/// appearance gallery cards.
#[derive(Clone, Copy, Debug)]
pub struct ThemePalette {
    pub bg: &'static str,
    pub header_bg: &'static str,
    pub card_bg: &'static str,
    pub fg: &'static str,
    pub accent_bg: &'static str,
    pub accent_fg: &'static str,
    pub accent_text: &'static str,
    /// Optional subtle ambient gradient over the window background.
    pub glow: Option<&'static str>,
    /// Optional border override (used by High Contrast).
    pub border: Option<&'static str>,
}

/// Visual preview metadata for every theme, including System/Dark/Light.
#[derive(Clone, Copy, Debug)]
pub struct ThemePreview {
    pub bg: &'static str,
    pub header_bg: &'static str,
    pub card_bg: &'static str,
    pub accent: &'static str,
    pub split_light: bool,
    pub tagline: &'static str,
}

pub fn color_scheme(theme: Theme) -> ColorScheme {
    match theme {
        Theme::System => ColorScheme::Default,
        Theme::Light => ColorScheme::ForceLight,
        Theme::Dark
        | Theme::Capcut
        | Theme::Aurora
        | Theme::Midnight
        | Theme::Wave
        | Theme::Sakura
        | Theme::Forest
        | Theme::HighContrast => ColorScheme::ForceDark,
    }
}

pub fn palette(theme: Theme) -> Option<ThemePalette> {
    match theme {
        Theme::System | Theme::Dark | Theme::Light => None,
        Theme::Capcut => Some(ThemePalette {
            bg: "#0e1014",
            header_bg: "#13161c",
            card_bg: "#191d26",
            fg: "#f2f5f9",
            accent_bg: "#00c8b8",
            accent_fg: "#041615",
            accent_text: "#2ef2df",
            glow: Some(
                "radial-gradient(ellipse 85% 55% at 50% 0%, alpha(#00e5d1, 0.14), transparent 72%)",
            ),
            border: None,
        }),
        Theme::Aurora => Some(ThemePalette {
            bg: "#0f1221",
            header_bg: "#14182c",
            card_bg: "#1b2038",
            fg: "#eef2ff",
            accent_bg: "#7c5cff",
            accent_fg: "#ffffff",
            accent_text: "#b49bff",
            glow: Some(
                "radial-gradient(ellipse 70% 50% at 20% 0%, alpha(#2dd4bf, 0.14), transparent 70%), \
                 radial-gradient(ellipse 75% 55% at 85% 10%, alpha(#8b5cf6, 0.18), transparent 72%)",
            ),
            border: None,
        }),
        Theme::Midnight => Some(ThemePalette {
            bg: "#07080d",
            header_bg: "#0c0e16",
            card_bg: "#131622",
            fg: "#f1f5f9",
            accent_bg: "#3b82f6",
            accent_fg: "#ffffff",
            accent_text: "#60a5fa",
            glow: Some(
                "radial-gradient(ellipse 80% 45% at 50% 0%, alpha(#3b82f6, 0.12), transparent 70%)",
            ),
            border: None,
        }),
        Theme::Wave => Some(ThemePalette {
            bg: "#0c1824",
            header_bg: "#102131",
            card_bg: "#162c40",
            fg: "#e8f4fc",
            accent_bg: "#0ea5e9",
            accent_fg: "#041621",
            accent_text: "#38bdf8",
            glow: Some(
                "radial-gradient(ellipse 90% 55% at 50% 0%, alpha(#0ea5e9, 0.16), transparent 72%)",
            ),
            border: None,
        }),
        Theme::Sakura => Some(ThemePalette {
            bg: "#181119",
            header_bg: "#211723",
            card_bg: "#2a1e2d",
            fg: "#fdf2f8",
            accent_bg: "#ec4899",
            accent_fg: "#ffffff",
            accent_text: "#f472b6",
            glow: Some(
                "radial-gradient(ellipse 85% 50% at 50% 0%, alpha(#f472b6, 0.15), transparent 72%)",
            ),
            border: None,
        }),
        Theme::Forest => Some(ThemePalette {
            bg: "#0d1612",
            header_bg: "#122019",
            card_bg: "#182b22",
            fg: "#ecfdf5",
            accent_bg: "#10b981",
            accent_fg: "#041710",
            accent_text: "#34d399",
            glow: Some(
                "radial-gradient(ellipse 85% 50% at 50% 0%, alpha(#10b981, 0.14), transparent 72%)",
            ),
            border: None,
        }),
        Theme::HighContrast => Some(ThemePalette {
            bg: "#000000",
            header_bg: "#0a0a0a",
            card_bg: "#141414",
            fg: "#ffffff",
            accent_bg: "#facc15",
            accent_fg: "#000000",
            accent_text: "#fde047",
            glow: None,
            border: Some("alpha(#ffffff, 0.35)"),
        }),
    }
}

pub fn preview(theme: Theme) -> ThemePreview {
    match theme {
        Theme::System => ThemePreview {
            bg: "#242424",
            header_bg: "#303030",
            card_bg: "#383838",
            accent: "#3584e4",
            split_light: true,
            tagline: "Follows desktop",
        },
        Theme::Dark => ThemePreview {
            bg: "#242424",
            header_bg: "#303030",
            card_bg: "#383838",
            accent: "#3584e4",
            split_light: false,
            tagline: "Adwaita Dark",
        },
        Theme::Light => ThemePreview {
            bg: "#fafafa",
            header_bg: "#ebebeb",
            card_bg: "#ffffff",
            accent: "#3584e4",
            split_light: false,
            tagline: "Adwaita Light",
        },
        Theme::Capcut => ThemePreview {
            bg: "#0e1014",
            header_bg: "#13161c",
            card_bg: "#191d26",
            accent: "#00c8b8",
            split_light: false,
            tagline: "Studio cyan",
        },
        Theme::Aurora => ThemePreview {
            bg: "#0f1221",
            header_bg: "#14182c",
            card_bg: "#1b2038",
            accent: "#7c5cff",
            split_light: false,
            tagline: "Teal & violet",
        },
        Theme::Midnight => ThemePreview {
            bg: "#07080d",
            header_bg: "#0c0e16",
            card_bg: "#131622",
            accent: "#3b82f6",
            split_light: false,
            tagline: "OLED black",
        },
        Theme::Wave => ThemePreview {
            bg: "#0c1824",
            header_bg: "#102131",
            card_bg: "#162c40",
            accent: "#0ea5e9",
            split_light: false,
            tagline: "Deep ocean",
        },
        Theme::Sakura => ThemePreview {
            bg: "#181119",
            header_bg: "#211723",
            card_bg: "#2a1e2d",
            accent: "#ec4899",
            split_light: false,
            tagline: "Plum & rose",
        },
        Theme::Forest => ThemePreview {
            bg: "#0d1612",
            header_bg: "#122019",
            card_bg: "#182b22",
            accent: "#10b981",
            split_light: false,
            tagline: "Pine & mint",
        },
        Theme::HighContrast => ThemePreview {
            bg: "#000000",
            header_bg: "#0a0a0a",
            card_bg: "#141414",
            accent: "#facc15",
            split_light: false,
            tagline: "Sharp contrast",
        },
    }
}

/// Builds the CSS stylesheet for `theme` (empty for native Adwaita presets).
pub fn css_for(theme: Theme) -> String {
    let Some(p) = palette(theme) else {
        return String::new();
    };
    let mut css = format!(
        "@define-color window_bg_color {bg};\n\
         @define-color window_fg_color {fg};\n\
         @define-color view_bg_color {bg};\n\
         @define-color view_fg_color {fg};\n\
         @define-color headerbar_bg_color {hdr};\n\
         @define-color headerbar_fg_color {fg};\n\
         @define-color headerbar_backdrop_color {bg};\n\
         @define-color card_bg_color {card};\n\
         @define-color card_fg_color {fg};\n\
         @define-color dialog_bg_color {hdr};\n\
         @define-color dialog_fg_color {fg};\n\
         @define-color popover_bg_color {card};\n\
         @define-color popover_fg_color {fg};\n\
         @define-color accent_bg_color {acc_bg};\n\
         @define-color accent_fg_color {acc_fg};\n\
         @define-color accent_color {acc_txt};\n",
        bg = p.bg,
        fg = p.fg,
        hdr = p.header_bg,
        card = p.card_bg,
        acc_bg = p.accent_bg,
        acc_fg = p.accent_fg,
        acc_txt = p.accent_text,
    );

    if let Some(glow) = p.glow {
        css.push_str(&format!(".cutmary-home {{ background-image: {glow}; }}\n"));
    }
    if let Some(border) = p.border {
        css.push_str(&format!(
            "list.boxed-list > row {{ box-shadow: inset 0 0 0 1px {border}; }}\n\
             button {{ box-shadow: inset 0 0 0 1px {border}; }}\n"
        ));
    }
    css
}

/// CSS class slug for a theme's gallery preview card.
pub fn css_slug(theme: Theme) -> &'static str {
    match theme {
        Theme::System => "system",
        Theme::Dark => "dark",
        Theme::Light => "light",
        Theme::Capcut => "capcut",
        Theme::Aurora => "aurora",
        Theme::Midnight => "midnight",
        Theme::Wave => "wave",
        Theme::Sakura => "sakura",
        Theme::Forest => "forest",
        Theme::HighContrast => "high-contrast",
    }
}

/// Static CSS rules painting every miniature preview card in Settings -> Appearance.
pub fn gallery_css() -> String {
    use crate::config::Choice;
    let mut css = String::new();
    for &theme in Theme::ALL {
        let slug = css_slug(theme);
        let p = preview(theme);
        if p.split_light {
            css.push_str(&format!(
                ".cutmary-swatch-{slug} .cutmary-theme-preview {{ \
                 background: linear-gradient(135deg, #fafafa 50%, #242424 50%); }}\n\
                 .cutmary-swatch-{slug} .cutmary-theme-bar {{ \
                 background: linear-gradient(90deg, #e5e5e5 50%, #303030 50%); }}\n\
                 .cutmary-swatch-{slug} .cutmary-theme-card-line {{ \
                 background-color: alpha(#888888, 0.35); }}\n\
                 .cutmary-swatch-{slug} .cutmary-theme-pill {{ \
                 background-color: {acc}; }}\n",
                acc = p.accent,
            ));
        } else {
            let bg_extra = palette(theme)
                .and_then(|pal| pal.glow)
                .map(|g| format!("background-image: {g}; "))
                .unwrap_or_default();
            let dot_color = if theme == Theme::Light {
                "alpha(black, 0.25)"
            } else {
                "alpha(white, 0.35)"
            };
            let border = if theme == Theme::HighContrast {
                "border-color: alpha(white, 0.55); "
            } else if theme == Theme::Light {
                "border-color: alpha(black, 0.14); "
            } else {
                ""
            };
            css.push_str(&format!(
                ".cutmary-swatch-{slug} .cutmary-theme-preview {{ \
                 background-color: {bg}; {bg_extra}{border}}}\n\
                 .cutmary-swatch-{slug} .cutmary-theme-bar {{ \
                 background-color: {hdr}; }}\n\
                 .cutmary-swatch-{slug} .cutmary-theme-dot {{ \
                 background-color: {dot_color}; }}\n\
                 .cutmary-swatch-{slug} .cutmary-theme-card-line {{ \
                 background-color: {card}; }}\n\
                 .cutmary-swatch-{slug} .cutmary-theme-pill {{ \
                 background-color: {acc}; }}\n",
                bg = p.bg,
                hdr = p.header_bg,
                card = p.card_bg,
                acc = p.accent,
            ));
        }
    }
    css
}

/// Applies `theme` to the Libadwaita style manager and the active display CSS.
pub fn apply(theme: Theme, provider: &gtk::CssProvider) {
    adw::StyleManager::default().set_color_scheme(color_scheme(theme));
    let mut css = gallery_css();
    css.push_str(&css_for(theme));
    provider.load_from_string(&css);
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Choice;

    #[test]
    fn every_custom_theme_generates_valid_palette_css() {
        for &theme in Theme::ALL {
            let css = css_for(theme);
            let _ = preview(theme);
            match theme {
                Theme::System | Theme::Dark | Theme::Light => assert!(css.is_empty()),
                _ => {
                    assert!(css.contains("@define-color window_bg_color"), "{theme:?}");
                    assert!(css.contains("@define-color accent_bg_color"), "{theme:?}");
                }
            }
        }
    }
}

//! Draws the GUI to PNG files without a window, so a theme can be judged
//! by eye. Not a test of anything: run it on purpose with
//!
//! ```text
//! cargo test -p logger-gui render_theme_previews -- --ignored
//! ```
//!
//! The session is the demo one (CWT, callsign TEST) in the layout saved
//! on this machine.
//!
//! - `CLOGGER_PREVIEW_DIR`: where the images go (default
//!   `target/theme-previews`).
//! - `CLOGGER_PREVIEW_THEMES`: which themes to draw, as a comma-separated
//!   list of names, or `all` (default: iced's built-ins, the baseline).
//! - `CLOGGER_PREVIEW_VIEWS`: which of `main`, `picker` and `editor`
//!   (default: `main`).

use std::path::PathBuf;

use iced::{Settings, Size};
use iced_test::Simulator;

use crate::panes::style;
use crate::theme::spec::Role;
use crate::theme::{self, Source};
use crate::theme_editor::{EditorMessage, ThemeEditor};
use crate::{init, modals, view};

const WINDOW: Size = Size::new(1440.0, 900.0);

fn env_list(key: &str) -> Option<Vec<String>> {
    let value = std::env::var(key).ok()?;
    let items: Vec<String> =
        value.split(',').map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()).collect();
    (!items.is_empty()).then_some(items)
}

/// `Retro: Luna XP` drawn as `picker` to `retro-luna-xp-picker`.
fn file_stem(theme: &str, view: &str) -> String {
    let mut out = String::new();
    for c in theme.chars().chain(['-']).chain(view.chars()) {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out
}

#[test]
fn preview_file_names_are_plain() {
    assert_eq!(file_stem("Retro: Luna XP", "picker"), "retro-luna-xp-picker");
    assert_eq!(file_stem("Dark", "main"), "dark-main");
}

#[test]
#[ignore = "writes images; run on purpose"]
fn render_theme_previews() {
    let dir = std::env::var("CLOGGER_PREVIEW_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/theme-previews"));
    std::fs::create_dir_all(&dir).expect("preview directory");
    let views = env_list("CLOGGER_PREVIEW_VIEWS").unwrap_or_else(|| vec!["main".to_owned()]);
    let wanted = env_list("CLOGGER_PREVIEW_THEMES");
    let all = wanted.as_ref().is_some_and(|names| names.iter().any(|n| n == "all"));

    // The demo session spawns its log publisher on a runtime.
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    let _guard = runtime.enter();
    let (mut app, _) = init();

    let (themes_all, _) = theme::load();
    let themes: Vec<&theme::Entry> = themes_all
        .iter()
        .filter(|entry| match &wanted {
            _ if all => true,
            Some(names) => names.iter().any(|n| n.eq_ignore_ascii_case(&entry.name)),
            None => entry.source == Source::BuiltIn,
        })
        .collect();
    assert!(!themes.is_empty(), "no theme matched CLOGGER_PREVIEW_THEMES");

    for entry in themes {
        app.theme = entry.theme.clone();
        for which in &views {
            app.modal = (which == "picker").then_some(modals::Modal::ThemePicker);
            // The editor on a copy of the theme, with one colour's
            // sliders open.
            app.theme_editor = (which == "editor").then(|| {
                let mut editor = ThemeEditor::open(&entry.theme, &themes_all, true);
                editor.update(EditorMessage::Toggle(Role::Pane));
                editor
            });
            // The simulator swaps iced's default font for Fira Sans, so
            // clogger's fonts are loaded and the UI font named outright.
            let settings = Settings {
                default_font: style::FONT_UI,
                fonts: style::FONT_FILES.iter().map(|bytes| (*bytes).into()).collect(),
                ..Settings::default()
            };
            let mut ui = Simulator::with_size(settings, WINDOW, view(&app));
            let shot = ui.snapshot(&entry.theme).expect("snapshot");
            drop(ui);
            let stem = file_stem(&entry.name, which);
            // `matches_image` only writes when the file is missing.
            for old in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                if old.file_name().to_string_lossy().starts_with(&format!("{stem}-")) {
                    let _ = std::fs::remove_file(old.path());
                }
            }
            shot.matches_image(dir.join(&stem)).expect("write image");
        }
    }
    println!("theme previews written to {}", dir.display());
}

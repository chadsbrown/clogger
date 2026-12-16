//! Theme editor: a panel docked at the right of the window that changes
//! every colour of a theme while the rest of clogger, still live beside
//! it, shows the result.
//!
//! What is edited is always a named copy held in a [`Spec`]: nothing ties
//! it to the theme it was taken from, and the themes clogger ships are
//! never changed. Saving writes a theme file to the themes folder.

use std::path::PathBuf;

use iced::widget::{button, column, container, row, scrollable, slider, text, text_input, themer, Space};
use iced::{Border, Color, Element, Length, Theme};
use theme_data::{from_hsl, to_hex, to_hsl};

use crate::panes::style;
use crate::panes::widgets::{self, ButtonVariant};
use crate::theme::spec::{Role, Spec};
use crate::theme::{self, Entry};

/// What the theme under edit is called while it is being previewed. It
/// is never saved under this name.
pub const PREVIEW_NAME: &str = "Theme being edited";

const PANEL_WIDTH: f32 = 372.0;

/// An edit in progress.
#[derive(Debug, Clone)]
pub struct ThemeEditor {
    spec: Spec,
    /// What is typed in each colour's box; the spec only follows once it
    /// is a whole colour.
    hex: [String; Role::COUNT],
    /// The colour whose sliders are showing, with their positions (hue,
    /// saturation, lightness). Kept here because a grey has no hue to
    /// read back.
    open: Option<(Role, [f32; 3])>,
    /// The theme file being changed; `None` for a new copy.
    file: Option<PathBuf>,
    /// The theme to go back to on Cancel.
    revert: Theme,
    error: Option<String>,
}

#[derive(Debug, Clone)]
pub enum EditorMessage {
    Name(String),
    Hex(Role, String),
    /// Show or hide a colour's sliders.
    Toggle(Role),
    /// A slider moved: 0 hue, 1 saturation, 2 lightness.
    Hsl(usize, f32),
    Save,
    Cancel,
}

/// What an editor message leaves for the application to do.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Still editing; draw in this preview.
    Preview(Theme),
    /// Cancelled; go back to this theme.
    Cancelled(Theme),
    /// Saved under this name; reload the list and switch to it.
    Saved { name: String, revert: Theme },
}

impl ThemeEditor {
    /// Opens the editor on `current`: on the file itself when that is a
    /// theme of the user's own and `copy` is false, otherwise on a new
    /// copy with a name nothing else has.
    pub fn open(current: &Theme, themes: &[Entry], copy: bool) -> Self {
        let name = current.to_string();
        let file = themes
            .iter()
            .find(|entry| entry.name == name)
            .and_then(|entry| entry.file.clone())
            .filter(|_| !copy);
        let mut spec = Spec::from_theme(current);
        if file.is_none() {
            spec.name = copy_name(&name, themes);
        }
        let hex = Role::ALL.map(|role| to_hex(spec.get(role)));
        ThemeEditor { spec, hex, open: None, file, revert: current.clone(), error: None }
    }

    /// The theme as edited so far.
    pub fn preview(&self) -> Theme {
        self.spec.theme_named(PREVIEW_NAME.to_owned())
    }

    /// The theme that was in use before the edit began. Its name is the
    /// one to keep saved while the preview is showing.
    pub fn revert(&self) -> &Theme {
        &self.revert
    }

    /// Says why something outside the editor cannot happen yet.
    pub fn complain(&mut self, why: &str) {
        self.error = Some(why.to_owned());
    }

    fn set(&mut self, role: Role, color: Color) {
        self.spec.set(role, color);
        self.hex[role as usize] = to_hex(color);
    }

    pub fn update(&mut self, message: EditorMessage) -> Outcome {
        self.error = None;
        match message {
            EditorMessage::Name(name) => self.spec.name = name,
            EditorMessage::Hex(role, typed) => {
                if let Some(color) = parse_hex(&typed) {
                    self.spec.set(role, color);
                    if let Some((open, hsl)) = self.open.as_mut()
                        && *open == role
                    {
                        *hsl = to_hsl(color);
                    }
                }
                self.hex[role as usize] = typed;
            }
            EditorMessage::Toggle(role) => {
                self.open = match self.open {
                    Some((open, _)) if open == role => None,
                    _ => Some((role, to_hsl(self.spec.get(role)))),
                };
            }
            EditorMessage::Hsl(channel, value) => {
                if let Some((role, mut hsl)) = self.open {
                    hsl[channel.min(2)] = value;
                    self.open = Some((role, hsl));
                    self.set(role, from_hsl(hsl));
                }
            }
            EditorMessage::Cancel => return Outcome::Cancelled(self.revert.clone()),
            EditorMessage::Save => {
                return match self.save() {
                    Ok(name) => Outcome::Saved { name, revert: self.revert.clone() },
                    Err(why) => {
                        self.error = Some(why);
                        Outcome::Preview(self.preview())
                    }
                };
            }
        }
        Outcome::Preview(self.preview())
    }

    /// Writes the theme file. `Err` is what to tell the operator.
    fn save(&mut self) -> Result<String, String> {
        self.save_in(theme::themes_dir().as_deref())
    }

    fn save_in(&mut self, dir: Option<&std::path::Path>) -> Result<String, String> {
        let name = self.spec.name.trim().to_owned();
        if name.is_empty() {
            return Err("Give the theme a name.".into());
        }
        // Another theme may not share the name; the file being edited may
        // keep its own.
        let (themes, _) = theme::load_from(dir);
        let clash = themes.iter().any(|entry| {
            entry.name == name && (self.file.is_none() || entry.file != self.file)
        });
        if clash || name == PREVIEW_NAME {
            return Err(format!("There is already a theme named {name}."));
        }
        let Some(dir) = dir else {
            return Err("No configuration folder to save themes in.".into());
        };
        self.spec.name = name.clone();
        match self.spec.save(dir, self.file.as_deref()) {
            Ok(path) => {
                tracing::info!(theme = %name, path = %path.display(), "saved theme");
                Ok(name)
            }
            Err(e) => {
                tracing::warn!(dir = %dir.display(), "save theme: {e}");
                Err(format!("Could not save: {e}"))
            }
        }
    }
}

/// A name for a copy of `name` that no theme has yet.
fn copy_name(name: &str, themes: &[Entry]) -> String {
    let base = name.trim_end_matches(" (custom)");
    let taken = |candidate: &str| themes.iter().any(|e| e.name == candidate);
    let first = format!("{base} copy");
    if !taken(&first) {
        return first;
    }
    (2..)
        .map(|n| format!("{base} copy {n}"))
        .find(|candidate| !taken(candidate))
        .unwrap_or(first)
}

/// `#rrggbb` or `rrggbb`, once all six digits are there.
fn parse_hex(typed: &str) -> Option<Color> {
    let hex = typed.trim().trim_start_matches('#');
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some(Color::from_rgb8(channel(0)?, channel(2)?, channel(4)?))
}

/// The editor panel. Drawn in a fixed theme of its own so it can be read
/// whatever the colours being edited are.
pub fn view(editor: &ThemeEditor) -> Element<'_, EditorMessage> {
    let spec = &editor.spec;

    let name = column![
        widgets::section_label("Name"),
        text_input("Theme name", &spec.name)
            .on_input(EditorMessage::Name)
            .size(style::TEXT_BODY)
            .padding([style::SP_2 + 1.0, style::SP_3])
            .style(crate::modals::export::input_style),
    ]
    .spacing(style::SP_2);

    let mut colors = column![].spacing(style::SP_2 + 1.0);
    let mut group = "";
    for role in Role::ALL {
        if role.group() != group {
            group = role.group();
            colors = colors
                .push(Space::new().height(style::SP_2))
                .push(widgets::section_label(group));
        }
        colors = colors.push(color_row(editor, role));
        if let Some((open, hsl)) = editor.open
            && open == role
        {
            colors = colors.push(sliders(hsl));
        }
    }

    let warnings = spec.warnings();
    let mut notes = column![Space::new().height(style::SP_2), widgets::section_label("Hard to read")]
        .spacing(style::SP_2);
    if warnings.is_empty() {
        notes = notes.push(
            text("Nothing: every pairing checked can be read.")
                .size(style::TEXT_LABEL)
                .style(style::muted),
        );
    }
    for warning in warnings {
        notes = notes.push(text(warning).size(style::TEXT_LABEL).style(style::danger));
    }

    let body = scrollable(container(column![colors, notes].spacing(style::SP_3)).padding(
        iced::Padding { right: style::SP_4 + 2.0, ..iced::Padding::ZERO },
    ))
    .height(Length::Fill);

    let mut footer = column![].spacing(style::SP_3);
    if let Some(error) = &editor.error {
        footer = footer.push(text(error.as_str()).size(style::TEXT_BODY).style(style::danger));
    }
    footer = footer.push(
        row![
            text(match &editor.file {
                Some(_) => "Saves over this theme's file.",
                None => "Saves as a new theme.",
            })
            .size(style::TEXT_LABEL)
            .style(style::muted)
            .width(Length::Fill),
            widgets::text_button("Cancel", ButtonVariant::Secondary, Some(EditorMessage::Cancel)),
            widgets::text_button("Save", ButtonVariant::Primary, Some(EditorMessage::Save)),
        ]
        .spacing(style::SP_3)
        .align_y(iced::Alignment::Center),
    );

    let panel = container(
        column![
            text("Edit theme")
                .size(style::TEXT_HEADER)
                .font(style::FONT_UI_SEMIBOLD)
                .style(style::body),
            name,
            body,
            footer,
        ]
        .spacing(style::SP_4),
    )
    .padding(style::SP_4)
    .width(Length::Fixed(PANEL_WIDTH))
    .height(Length::Fill)
    .style(|t: &Theme| container::Style {
        background: Some(style::surface_pane(t).into()),
        text_color: Some(style::text_color(t)),
        border: Border { color: style::border_color(t), width: 1.0, radius: 0.0.into() },
        ..container::Style::default()
    });
    themer(Some(theme::default_theme()), panel).into()
}

/// One colour: a swatch that opens its sliders, its name, and its hex
/// value.
fn color_row(editor: &ThemeEditor, role: Role) -> Element<'_, EditorMessage> {
    let color = editor.spec.get(role);
    let typed = &editor.hex[role as usize];
    let is_open = editor.open.is_some_and(|(open, _)| open == role);
    let swatch = button(Space::new().width(30).height(18))
        .padding(0)
        .on_press(EditorMessage::Toggle(role))
        .style(move |t: &Theme, _| button::Style {
            background: Some(color.into()),
            border: Border {
                color: if is_open { style::accent_color(t) } else { style::muted_color(t) },
                width: if is_open { 2.0 } else { 1.0 },
                radius: 3.0.into(),
            },
            ..button::Style::default()
        });
    let valid = parse_hex(typed).is_some();
    row![
        swatch,
        text(role.label()).size(style::TEXT_BODY).style(style::body).width(Length::Fill),
        text(if valid { "" } else { "?" }).size(style::TEXT_BODY).style(style::danger),
        text_input("#rrggbb", typed)
            .on_input(move |s| EditorMessage::Hex(role, s))
            .font(style::FONT_MONO)
            .size(style::TEXT_BODY)
            .padding([style::SP_1, style::SP_2 + 2.0])
            .width(88)
            .style(crate::modals::export::input_style),
    ]
    .spacing(style::SP_3)
    .align_y(iced::Alignment::Center)
    .into()
}

fn sliders<'a>([h, s, l]: [f32; 3]) -> Element<'a, EditorMessage> {
    let one = |name: &'static str, channel: usize, value: f32, max: f32, shown: String| {
        row![
            text(name).size(style::TEXT_LABEL).style(style::muted).width(70),
            slider(0.0..=max, value, move |v| EditorMessage::Hsl(channel, v)).step(max / 360.0),
            text(shown).size(style::TEXT_LABEL).font(style::FONT_MONO).style(style::muted).width(36),
        ]
        .spacing(style::SP_3)
        .align_y(iced::Alignment::Center)
    };
    container(
        column![
            one("Hue", 0, h, 359.0, format!("{h:.0}°")),
            one("Saturation", 1, s, 1.0, format!("{:.0}%", s * 100.0)),
            one("Lightness", 2, l, 1.0, format!("{:.0}%", l * 100.0)),
        ]
        .spacing(style::SP_2),
    )
    .padding(iced::Padding { left: 38.0, top: 2.0, bottom: 6.0, right: 0.0 })
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panes::style;

    fn themes() -> Vec<Entry> {
        theme::load_from(None).0
    }

    #[test]
    fn editing_a_shipped_theme_starts_a_named_copy_and_previews_changes() {
        let before = Theme::Nord;
        let mut editor = ThemeEditor::open(&before, &themes(), false);
        assert_eq!(editor.spec.name, "Nord copy");
        assert!(editor.file.is_none());
        assert_eq!(editor.preview().to_string(), PREVIEW_NAME);
        // The copy starts as the original.
        let pane = style::surface_pane(&before);
        assert_eq!(editor.spec.get(Role::Pane), pane);

        editor.update(EditorMessage::Hex(Role::Pane, "#12345".into()));
        assert_eq!(editor.spec.get(Role::Pane), pane, "not a colour yet");
        let outcome = editor.update(EditorMessage::Hex(Role::Pane, "#123456".into()));
        assert_eq!(to_hex(editor.spec.get(Role::Pane)), "#123456");
        // The colours are checked through the spec: tests run side by
        // side and share the one preview name.
        assert!(matches!(outcome, Outcome::Preview(t) if t.to_string() == PREVIEW_NAME));

        editor.update(EditorMessage::Toggle(Role::Field));
        editor.update(EditorMessage::Hsl(2, 0.0));
        assert_eq!(to_hex(editor.spec.get(Role::Field)), "#000000");
        assert_eq!(editor.hex[Role::Field as usize], "#000000");
        editor.update(EditorMessage::Toggle(Role::Field));
        assert!(editor.open.is_none());

        assert_eq!(editor.update(EditorMessage::Cancel), Outcome::Cancelled(before));
    }

    #[test]
    fn a_theme_cannot_be_saved_without_a_name_or_under_a_taken_one() {
        let dir = std::env::temp_dir().join(format!("clogger-editor-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut editor = ThemeEditor::open(&Theme::Dark, &themes(), true);

        editor.spec.name = "  ".into();
        assert!(editor.save_in(Some(&dir)).is_err());
        editor.spec.name = "Nord".into();
        assert!(editor.save_in(Some(&dir)).unwrap_err().contains("already"));
        editor.spec.name = PREVIEW_NAME.into();
        assert!(editor.save_in(Some(&dir)).is_err());
        editor.spec.name = "Mine".into();
        assert!(editor.save_in(None).is_err(), "nowhere to save");

        // Saved, it is a theme of the user's own that can be edited in
        // place and keeps its name; a second copy may not take it.
        editor.set(Role::Mult, Color::from_rgb8(0x12, 0x34, 0x56));
        assert_eq!(editor.save_in(Some(&dir)).unwrap(), "Mine");
        let (listed, problems) = theme::load_from(Some(&dir));
        assert!(problems.is_empty(), "{problems:?}");
        let mine = theme::by_name(&listed, "Mine").unwrap();
        assert_eq!(to_hex(style::mult_color(&mine)), "#123456");

        let mut again = ThemeEditor::open(&mine, &listed, false);
        assert!(again.file.is_some());
        assert_eq!(again.spec.name, "Mine");
        assert_eq!(again.save_in(Some(&dir)).unwrap(), "Mine");
        let mut copy = ThemeEditor::open(&mine, &listed, true);
        assert_eq!(copy.spec.name, "Mine copy");
        copy.spec.name = "Mine".into();
        assert!(copy.save_in(Some(&dir)).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn copies_get_names_nothing_else_has() {
        let mut themes = themes();
        assert_eq!(copy_name("Nord", &themes), "Nord copy");
        assert_eq!(copy_name("Mine (custom)", &themes), "Mine copy");
        let mut taken = themes[0].clone();
        taken.name = "Nord copy".into();
        themes.push(taken);
        assert_eq!(copy_name("Nord", &themes), "Nord copy 2");
    }
}

//! Theme-picker modal: every theme clogger offers, grouped by where it
//! comes from, with a search box and a dark/light filter. Clicking a tile
//! selects it; the active theme is outlined and marked with a check.
//!
//! Each tile is a small preview drawn in that theme's own colors, with a
//! pane surface, a line of text and accent/success/warning/danger
//! swatches, so the operator can judge it before choosing.

use iced::widget::{button, column, container, row, scrollable, text, text_input, Space};
use iced::{Border, Color, Element, Length, Theme};

use crate::panes::style::{self, Icon};
use crate::panes::widgets::{self, ButtonVariant};
use crate::theme::{Entry, Source};

const PER_ROW: usize = 3;

/// Widget id of the search box, so it can be focused when the picker
/// opens. Typing then filters the list and stays out of the entry field.
pub const SEARCH_ID: &str = "theme-picker-search";

/// Which themes the picker shows by background.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shade {
    #[default]
    All,
    Dark,
    Light,
}

impl Shade {
    const ALL: [Shade; 3] = [Shade::All, Shade::Dark, Shade::Light];

    fn label(self) -> &'static str {
        match self {
            Shade::All => "All",
            Shade::Dark => "Dark",
            Shade::Light => "Light",
        }
    }

    fn admits(self, entry: &Entry) -> bool {
        match self {
            Shade::All => true,
            Shade::Dark => entry.dark,
            Shade::Light => !entry.dark,
        }
    }
}

/// What the operator has typed and chosen in the picker. Reset each time
/// it opens.
#[derive(Debug, Clone, Default)]
pub struct PickerState {
    pub query: String,
    pub shade: Shade,
}

impl PickerState {
    /// Whether `entry` passes the search text and the dark/light filter.
    /// Every word typed must appear in the theme's name or its section's
    /// title, in any case.
    pub fn admits(&self, entry: &Entry) -> bool {
        if !self.shade.admits(entry) {
            return false;
        }
        let name = entry.name.to_lowercase();
        let section = entry.source.title().to_lowercase();
        self.query
            .split_whitespace()
            .map(str::to_lowercase)
            .all(|word| name.contains(&word) || section.contains(&word))
    }
}

/// Callbacks and data the picker needs from the application.
pub struct Picker<'a, M> {
    pub themes: &'a [Entry],
    /// Notes about theme files that could not be used.
    pub problems: &'a [String],
    pub state: &'a PickerState,
    pub current: &'a Theme,
    /// Where the user's palette files live, shown as a hint.
    pub themes_dir: Option<String>,
    pub on_select: fn(Theme) -> M,
    pub on_query: fn(String) -> M,
    pub on_shade: fn(Shade) -> M,
    /// Open the editor on the theme in use: `true` for a new copy,
    /// `false` to change the theme's own file.
    pub on_edit: fn(bool) -> M,
    pub on_delete: M,
    /// Whether the delete button has been pressed once and now asks to
    /// be pressed again.
    pub delete_armed: bool,
    pub on_close: M,
}

pub fn view<'a, M: 'a + Clone + 'static>(picker: Picker<'a, M>) -> Element<'a, M> {
    let Picker {
        themes,
        problems,
        state,
        current,
        themes_dir,
        on_select,
        on_query,
        on_shade,
        on_edit,
        on_delete,
        delete_armed,
        on_close,
    } = picker;
    let current_name = current.to_string();

    let mut filters = row![].spacing(style::SP_2);
    for shade in Shade::ALL {
        let variant = if shade == state.shade {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        };
        filters = filters.push(widgets::text_button(shade.label(), variant, Some(on_shade(shade))));
    }
    let controls = row![
        text_input("Search themes", &state.query)
            .id(SEARCH_ID)
            .on_input(on_query)
            .padding([style::SP_3 - 1.0, style::SP_4 - 2.0])
            .size(style::TEXT_BODY)
            .style(super::export::input_style),
        filters,
    ]
    .spacing(style::SP_4)
    .align_y(iced::alignment::Vertical::Center);

    let mut sections = column![].spacing(style::SP_4).width(Length::Fill).padding(iced::Padding {
        right: style::SP_4,
        ..iced::Padding::ZERO
    });
    let mut shown = 0;
    for source in Source::ALL {
        let tiles: Vec<Element<M>> = themes
            .iter()
            .filter(|e| e.source == source && state.admits(e))
            .map(|e| tile(e, e.name == current_name, on_select))
            .collect();
        if tiles.is_empty() {
            continue;
        }
        shown += tiles.len();
        let heading = format!("{} \u{b7} {}", source.title(), tiles.len());
        sections = sections.push(
            column![
                widgets::section_label(&heading),
                column(split_into_rows(tiles, PER_ROW)).spacing(style::SP_3),
            ]
            .spacing(style::SP_3),
        );
    }
    if shown == 0 {
        sections = sections.push(
            text("No themes match.")
                .size(style::TEXT_BODY)
                .style(style::muted),
        );
    }
    if !problems.is_empty() {
        let mut notes = column![widgets::section_label("Theme files with problems")]
            .spacing(style::SP_2);
        for problem in problems {
            notes = notes.push(
                text(problem.as_str())
                    .size(style::TEXT_LABEL)
                    .style(|t: &Theme| text::Style {
                        color: Some(style::danger_text_color(t)),
                    }),
            );
        }
        sections = sections.push(notes);
    }

    let body: Element<M> = column![
        controls,
        scrollable(sections).width(Length::Fill).height(Length::Fill),
    ]
    .spacing(style::SP_4)
    .into();

    // A theme of the user's own, saved by the editor, can be changed in
    // place or deleted. Any theme can be copied and the copy edited.
    let own_file = crate::theme::entry(themes, &current_name).is_some_and(|e| e.file.is_some());
    let mut actions = row![
        text("Current").size(style::TEXT_TINY).style(style::very_muted),
        text(current_name)
            .size(style::TEXT_LABEL)
            .font(style::FONT_UI_MEDIUM)
            .style(style::body),
        Space::new().width(Length::Fill),
    ]
    .spacing(style::SP_3)
    .align_y(iced::alignment::Vertical::Center);
    if own_file {
        actions = actions
            .push(widgets::text_button(
                if delete_armed { "Really delete?" } else { "Delete" },
                ButtonVariant::Secondary,
                Some(on_delete),
            ))
            .push(widgets::text_button("Edit", ButtonVariant::Secondary, Some(on_edit(false))));
    }
    actions = actions.push(widgets::text_button(
        "Edit a copy",
        ButtonVariant::Secondary,
        Some(on_edit(true)),
    ));
    let mut footer = column![actions].spacing(style::SP_3);
    if let Some(dir) = themes_dir {
        footer = footer.push(
            row![
                text("Your theme files").size(style::TEXT_TINY).style(style::very_muted),
                text(dir).size(style::TEXT_TINY).font(style::FONT_MONO).style(style::muted),
            ]
            .spacing(style::SP_3),
        );
    }

    widgets::modal_frame("Theme", body, Some(footer.into()), on_close, 680.0, Some(640.0))
}

fn tile<'a, M: 'a + Clone + 'static>(
    entry: &'a Entry,
    is_current: bool,
    on_select: fn(Theme) -> M,
) -> Element<'a, M> {
    let theme = &entry.theme;
    // The tile is drawn in the theme's own colors, worked out once when
    // the list was loaded and not per frame.
    let look = entry.preview;
    let name_color = look.text;

    let name_row = row![
        text(entry.name.as_str())
            .size(style::TEXT_BODY)
            .font(style::FONT_UI_MEDIUM)
            .color(name_color)
            .wrapping(text::Wrapping::None)
            .width(Length::Fill),
        if is_current {
            Element::from(style::icon(Icon::Check, style::TEXT_BODY).color(look.accent))
        } else {
            Space::new().width(0).into()
        },
    ]
    .align_y(iced::alignment::Vertical::Center);

    let inner = container(
        column![
            name_row,
            row![
                swatch(look.accent),
                swatch(look.good),
                swatch(look.warn),
                swatch(look.bad),
                Space::new().width(Length::Fill),
                // A miniature "text line" in the theme's muted tone.
                container(Space::new().width(28).height(4))
                    .style(move |_t: &Theme| container::Style {
                        background: Some(look.muted.into()),
                        border: Border {
                            radius: 2.0.into(),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    }),
            ]
            .spacing(style::SP_2)
            .align_y(iced::alignment::Vertical::Center),
        ]
        .spacing(style::SP_3),
    )
    .padding([style::SP_3 + 2.0, style::SP_4])
    .width(Length::Fill)
    .clip(true)
    .style({
        let bg = look.pane;
        move |_t: &Theme| container::Style {
            background: Some(bg.into()),
            border: Border {
                radius: (style::RADIUS_MD - 1.0).into(),
                ..Border::default()
            },
            ..container::Style::default()
        }
    });

    let theme_for_press = theme.clone();
    button(inner)
        .on_press(on_select(theme_for_press))
        .padding(1)
        .width(Length::Fill)
        .style(move |t: &Theme, status| {
            let border_color = if is_current {
                style::accent_color(t)
            } else if matches!(status, button::Status::Hovered) {
                style::muted_color(t)
            } else {
                style::border_color(t)
            };
            button::Style {
                background: Some(border_color.into()),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: style::RADIUS_MD.into(),
                },
                ..button::Style::default()
            }
        })
        .into()
}

fn swatch<'a, M: 'a>(color: Color) -> Element<'a, M> {
    container(Space::new().width(14).height(14))
        .width(14)
        .height(14)
        .style(move |_t: &Theme| container::Style {
            background: Some(color.into()),
            border: Border {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.2),
                width: 1.0,
                radius: 7.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn split_into_rows<'a, M: 'a>(items: Vec<Element<'a, M>>, per_row: usize) -> Vec<Element<'a, M>> {
    let mut out: Vec<Element<M>> = Vec::new();
    let mut current: Vec<Element<M>> = Vec::with_capacity(per_row);
    for item in items {
        current.push(item);
        if current.len() == per_row {
            out.push(row(std::mem::take(&mut current)).spacing(style::SP_3).into());
        }
    }
    if !current.is_empty() {
        // Pad the final partial row so tiles keep a consistent width.
        while current.len() < per_row {
            current.push(Space::new().width(Length::Fill).into());
        }
        out.push(row(current).spacing(style::SP_3).into());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, source: Source, dark: bool) -> Entry {
        let mut entry = Entry::new(source, Theme::Dark);
        entry.name = name.to_owned();
        entry.dark = dark;
        entry
    }

    #[test]
    fn search_matches_every_word_in_the_name_or_section() {
        let nord = entry("Nord", Source::BuiltIn, true);
        let luna = entry("Retro: Luna XP", Source::Community, false);
        let with = |query: &str, shade| PickerState { query: query.to_owned(), shade };

        assert!(with("", Shade::All).admits(&nord));
        assert!(with("NOR", Shade::All).admits(&nord));
        assert!(!with("nor", Shade::All).admits(&luna));
        assert!(with("xp retro", Shade::All).admits(&luna));
        assert!(!with("xp nord", Shade::All).admits(&luna));
        // A section title finds everything in it.
        assert!(with("omarchy", Shade::All).admits(&luna));
        assert!(with("classics", Shade::All).admits(&nord));

        assert!(with("", Shade::Dark).admits(&nord));
        assert!(!with("", Shade::Light).admits(&nord));
        assert!(with("luna", Shade::Light).admits(&luna));
        assert!(!with("luna", Shade::Dark).admits(&luna));
    }
}

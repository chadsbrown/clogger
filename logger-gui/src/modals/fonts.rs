//! Font picker: one drop-down for text and one for data, each with a
//! sample drawn in the font chosen. A choice applies at once.

use iced::widget::{column, container, pick_list, row, text};
use iced::{Border, Element, Length, Theme};
use theme_data::fonts::Families;

use crate::fonts::{self, FontChoice, FontKind};
use crate::panes::style;
use crate::panes::widgets;

const LABEL_WIDTH: f32 = 60.0;

pub fn view<'a, M: 'a + Clone + 'static>(
    families: &Families,
    saved_text: Option<&str>,
    saved_data: Option<&str>,
    on_pick: fn(FontKind, FontChoice) -> M,
    on_close: M,
) -> Element<'a, M> {
    let picker = |kind: FontKind, caption: &'static str, saved: Option<&str>| {
        let choices = fonts::choices(kind, families);
        let current = fonts::selected(kind, saved, &choices);
        row![
            container(widgets::section_label(caption)).width(LABEL_WIDTH),
            pick_list(choices, Some(current), move |choice: FontChoice| on_pick(kind, choice))
                .text_size(style::TEXT_BODY)
                .width(Length::Fill),
        ]
        .spacing(style::SP_4)
        .align_y(iced::Alignment::Center)
    };
    let sample = |content: Element<'a, M>| {
        container(content)
            .padding([style::SP_3, style::SP_4])
            .width(Length::Fill)
            .style(|t: &Theme| container::Style {
                background: Some(style::surface_sunken(t).into()),
                border: Border {
                    color: style::border_color(t),
                    width: 1.0,
                    radius: style::RADIUS_SM.into(),
                },
                ..container::Style::default()
            })
    };

    let body = column![
        picker(FontKind::Text, "Text", saved_text),
        sample(
            column![
                text("Labels, buttons and messages: Bandmap, Rate, Export log")
                    .size(style::TEXT_BODY)
                    .style(style::body),
                text("MULTS  CALLS  LAST 5 QS")
                    .size(style::TEXT_TINY)
                    .font(style::FONT_UI_SEMIBOLD)
                    .style(style::muted),
            ]
            .spacing(style::SP_2)
            .into()
        ),
        picker(FontKind::Data, "Data", saved_data),
        sample(
            column![
                text("W1AW  K0OIL  DL1I0O  JA8Q/1")
                    .size(style::TEXT_VALUE)
                    .font(style::FONT_MONO_BOLD)
                    .style(style::body),
                text("14.025.00  7.005.25  0O 1lI  5NN 001")
                    .size(style::TEXT_VALUE)
                    .font(style::FONT_MONO)
                    .style(style::body),
            ]
            .spacing(style::SP_2)
            .into()
        ),
        text(
            "Only fixed-width fonts are offered for data. Panes are sized for the built-in \
             fonts, so another may leave a column a little wide or narrow.",
        )
        .size(style::TEXT_LABEL)
        .style(style::muted),
    ]
    .spacing(style::SP_4);

    widgets::modal_frame("Fonts", body.into(), None, on_close, 480.0, None)
}

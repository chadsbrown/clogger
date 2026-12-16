//! Design tokens and theme-derived colors for the GUI.
//!
//! Every pane, modal and piece of chrome takes sizes, spacing, radii,
//! fonts and colors from here instead of hardcoding them. That keeps the
//! app consistent, and it makes every iced built-in theme (Dracula, Nord,
//! Gruvbox, Solarized, Catppuccin, …) readable, not only Dark and Light.
//!
//! Design rationale lives in `docs/gui-visual-design.md`. In short:
//! * **Neutral chrome, restrained accent.** The primary/accent color is
//!   reserved for focus, the active radio, the newest QSO and alerts, so
//!   those are what the eye finds first.
//! * **Neutrals are derived from the palette** (blends of the theme's
//!   background and text colors) rather than fixed grays, so they pick up
//!   each theme's tint (Gruvbox warm, Nord cool, …).
//! * **Semantic colors stay fixed in meaning.** DUPE is danger, MULT is
//!   warning, TX is danger and the rig cursor is primary. Operators learn
//!   these and they must not move between releases.

use crate::theme::roles::Roles;
use iced::widget::{container, text};
use iced::{Border, Color, Font, Padding, Shadow, Theme, Vector, font};

// ---------------------------------------------------------------------
// Typography
// ---------------------------------------------------------------------

// Type scale in logical pixels. The global font scale multiplies these
// via iced's `scale_factor`. Nothing goes below 11px: in an earlier
// version, muted 10px text was hard to read on dark themes.
pub const TEXT_TINY: f32 = 11.0;
pub const TEXT_LABEL: f32 = 12.0;
pub const TEXT_BODY: f32 = 13.0;
pub const TEXT_VALUE: f32 = 15.0;
pub const TEXT_HEADER: f32 = 16.0;
pub const TEXT_DISPLAY: f32 = 28.0;

/// UI face: iced's generic sans-serif, which `crate::fonts` points at
/// Inter unless the operator has chosen an installed family. Inter is
/// bundled (see `FONT_FILES`) so the default look is the same on every
/// machine instead of depending on whatever sans-serif fontconfig picks.
pub const FONT_UI: Font = Font {
    family: font::Family::SansSerif,
    ..Font::DEFAULT
};
pub const FONT_UI_MEDIUM: Font = Font {
    weight: font::Weight::Medium,
    ..FONT_UI
};
pub const FONT_UI_SEMIBOLD: Font = Font {
    weight: font::Weight::Semibold,
    ..FONT_UI
};
/// Data face, for calls, frequencies, exchanges and numbers: iced's
/// generic monospace, which `crate::fonts` points at JetBrains Mono
/// unless the operator has chosen another fixed-width family. Fixed-width
/// digits keep columns and changing counters steady.
pub const FONT_MONO: Font = Font {
    family: font::Family::Monospace,
    ..Font::DEFAULT
};
pub const FONT_MONO_BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..FONT_MONO
};
/// Icon face: Lucide, subset to the glyphs in [`Icon`].
pub const FONT_ICON: Font = Font::with_name(ICON_FAMILY);
/// The icon font's family name.
pub const ICON_FAMILY: &str = "lucide";

/// Font binaries registered with iced at startup. They are subset to
/// Latin plus the punctuation, arrows and symbols the app draws, which
/// keeps the binary small (about 400 KB in total). Licenses sit next to
/// the files in `assets/fonts/`.
pub const FONT_FILES: &[&[u8]] = &[
    include_bytes!("../../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../../assets/fonts/JetBrainsMono-Bold.ttf"),
    include_bytes!("../../assets/fonts/lucide.ttf"),
];

/// Icons available in the bundled Lucide subset. To add one, find its
/// codepoint in lucide-static's `font/info.json`, add it to the
/// `pyftsubset --unicodes` list (see `assets/fonts/README.md`), then add
/// a variant here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    X,
    Palette,
    Help,
    Download,
    TextSmaller,
    TextLarger,
    Alert,
    Check,
}

impl Icon {
    pub fn codepoint(self) -> char {
        match self {
            Icon::X => '\u{e1b2}',
            Icon::Palette => '\u{e1dd}',
            Icon::Help => '\u{e082}',
            Icon::Download => '\u{e0b6}',
            Icon::TextSmaller => '\u{e58a}',
            Icon::TextLarger => '\u{e58b}',
            Icon::Alert => '\u{e193}',
            Icon::Check => '\u{e070}',
        }
    }
}

/// A Lucide glyph as a text widget. The line height is 1.0 so the glyph
/// box is square and centers cleanly in buttons.
pub fn icon<'a>(i: Icon, size: f32) -> iced::widget::Text<'a> {
    text(i.codepoint().to_string())
        .font(FONT_ICON)
        .size(size)
        .line_height(1.0)
}

// ---------------------------------------------------------------------
// Spacing, padding, radii
// ---------------------------------------------------------------------

// A 4px-based spacing scale (with a 2px half-step). Use these for
// `.spacing()` and `Space` sizes so rhythm stays consistent.
pub const SP_1: f32 = 2.0;
pub const SP_2: f32 = 4.0;
pub const SP_3: f32 = 8.0;
pub const SP_4: f32 = 12.0;
pub const SP_5: f32 = 16.0;
#[allow(dead_code)]
pub const SP_6: f32 = 24.0;

/// Inner padding of a pane body.
pub const PAD_PANE: Padding = Padding {
    top: 8.0,
    right: 10.0,
    bottom: 8.0,
    left: 10.0,
};
/// Padding for a table row.
pub const PAD_ROW: Padding = Padding {
    top: 3.0,
    right: 6.0,
    bottom: 3.0,
    left: 6.0,
};
/// Padding for a badge or chip.
pub const PAD_BADGE: Padding = Padding {
    top: 1.0,
    right: 6.0,
    bottom: 1.0,
    left: 6.0,
};
/// Padding for a text button.
pub const PAD_BUTTON: Padding = Padding {
    top: 5.0,
    right: 14.0,
    bottom: 5.0,
    left: 14.0,
};
/// Padding for a raised tile (metric/stat cards).
pub const PAD_TILE: Padding = Padding {
    top: 8.0,
    right: 10.0,
    bottom: 8.0,
    left: 10.0,
};

/// Badges, inputs, keycaps and table rows.
pub const RADIUS_SM: f32 = 4.0;
/// Panes, buttons and tiles.
pub const RADIUS_MD: f32 = 6.0;
/// Modals.
pub const RADIUS_LG: f32 = 10.0;

// ---------------------------------------------------------------------
// Color math
// ---------------------------------------------------------------------

pub fn lerp(a: Color, b: Color, t: f32) -> Color {
    Color::from_rgba(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

pub fn with_alpha(c: Color, a: f32) -> Color {
    Color { a, ..c }
}

fn channel_lin(x: f32) -> f32 {
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

/// WCAG relative luminance.
fn luminance(c: Color) -> f32 {
    0.2126 * channel_lin(c.r) + 0.7152 * channel_lin(c.g) + 0.0722 * channel_lin(c.b)
}

/// WCAG contrast ratio, from 1.0 up to 21.0.
pub fn contrast(a: Color, b: Color) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Nudge `fg` toward black or white, whichever moves it away from `bg`,
/// until it reaches `min` contrast against `bg`. This lets a theme's
/// accent hue be used for text without losing legibility. Some
/// built-ins (Solarized Light, Gruvbox Light) have primaries too pale to
/// read as text on their own background.
pub fn ensure_contrast(fg: Color, bg: Color, min: f32) -> Color {
    if contrast(fg, bg) >= min {
        return fg;
    }
    let target = if luminance(bg) > 0.4 {
        Color::BLACK
    } else {
        Color::WHITE
    };
    let toward = |target: Color| {
        let mut t = 0.0;
        while t <= 1.0 {
            let c = lerp(fg, target, t);
            if contrast(c, bg) >= min {
                return Some(c);
            }
            t += 0.05;
        }
        None
    };
    // On a mid-grey surface the nearer of black and white may not reach
    // `min` at all; the other one then does.
    let other = if target == Color::BLACK { Color::WHITE } else { Color::BLACK };
    toward(target).or_else(|| toward(other)).unwrap_or(target)
}

/// Whether the theme's pane surface is light (Rec. 709 luminance above
/// 0.5). This checks the actual color rather than matching
/// `Theme::Light`, so it also works for SolarizedLight, CatppuccinLatte,
/// TokyoNightLight, KanagawaLotus and custom themes.
pub fn is_light(t: &Theme) -> bool {
    crate::theme::roles::is_light(roles(t).pane)
}

/// The theme's roles: every color below comes from here. Built-in
/// themes and palettes have theirs blended (`Roles::derive`); a theme
/// that sets its own has them taken as written.
fn roles(t: &Theme) -> Roles {
    crate::theme::roles::of(t)
}

// ---------------------------------------------------------------------
// Neutrals and surfaces
// ---------------------------------------------------------------------

pub fn text_color(t: &Theme) -> Color {
    roles(t).text
}

/// Secondary text: labels, units, column headers. For a derived theme
/// the blend is guaranteed at least 3:1 contrast, which matters for
/// themes whose own body text is already low-contrast (Solarized Light).
pub fn muted_color(t: &Theme) -> Color {
    roles(t).muted
}

/// Tertiary text: placeholders, captions, worked spots. It is meant to
/// recede, but a derived theme keeps it at 2:1 or better so it stays
/// visible.
pub fn very_muted_color(t: &Theme) -> Color {
    roles(t).faint
}

/// Hairline borders and dividers.
pub fn border_color(t: &Theme) -> Color {
    roles(t).border
}

/// The workspace behind the panes. In a derived theme it is a step
/// darker than the pane surface in both modes, so panes read as sitting
/// on top of it.
pub fn surface_canvas(t: &Theme) -> Color {
    roles(t).frame
}

/// Pane, toolbar, status-bar and modal surface.
pub fn surface_pane(t: &Theme) -> Color {
    roles(t).pane
}

/// A slightly raised surface for metric tiles and input boxes.
pub fn surface_raised(t: &Theme) -> Color {
    roles(t).raised
}

/// A sunken surface for text-entry boxes, set into the raised radio card.
pub fn surface_sunken(t: &Theme) -> Color {
    roles(t).field
}

/// Background of the alternating stripe in tables.
pub fn row_stripe(t: &Theme) -> Color {
    roles(t).stripe
}

/// A faint tint behind something the accent marks, such as the newest
/// QSO or the active radio.
pub fn accent_tint(t: &Theme) -> Color {
    roles(t).selection
}

/// The ground a table's rows are drawn on: the well it is set into (see
/// `widgets::well`), a step below the pane, as an entry field is.
pub fn table_ground(t: &Theme) -> Color {
    surface_sunken(t)
}

/// A pane's title bar and the text on it. Every pane's is filled: the
/// focused one with the accent, the rest with a softer tone of it.
pub fn title_fill(t: &Theme, focused: bool) -> Fill {
    if focused {
        accent_fill(t, false)
    } else {
        let color = roles(t).title;
        Fill { color, text: theme_data::ink_on(color) }
    }
}

/// The toolbar and the status bar.
pub fn bar_ground(t: &Theme) -> Color {
    roles(t).bar
}

// ---------------------------------------------------------------------
// Accent and semantic colors
// ---------------------------------------------------------------------

/// The theme's primary color. Used for fills and lines (focus border,
/// caret, rig cursor, accent bars).
pub fn accent_color(t: &Theme) -> Color {
    roles(t).accent
}

/// A fill and the text that goes on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fill {
    pub color: Color,
    pub text: Color,
}

/// The accent as a solid fill (a primary button, a selected chip), at
/// rest or under the pointer.
pub fn accent_fill(t: &Theme, hovered: bool) -> Fill {
    let r = roles(t);
    if hovered {
        Fill { color: r.accent_hover, text: r.accent_hover_on }
    } else {
        Fill { color: r.accent, text: r.accent_on }
    }
}

pub fn success_fill(t: &Theme) -> Fill {
    let r = roles(t);
    Fill { color: r.good, text: r.good_on }
}

pub fn warning_fill(t: &Theme) -> Fill {
    let r = roles(t);
    Fill { color: r.warn, text: r.warn_on }
}

pub fn danger_fill(t: &Theme) -> Fill {
    let r = roles(t);
    Fill { color: r.bad, text: r.bad_on }
}

/// A solid neutral badge.
pub fn neutral_fill(t: &Theme) -> Fill {
    let r = roles(t);
    Fill { color: r.chip, text: r.chip_on }
}

/// The primary hue adjusted so it is readable as text on the pane
/// surface. It follows the theme's own accent (a non-blue primary stays
/// non-blue), unlike the earlier hardcoded blue.
pub fn accent_text_color(t: &Theme) -> Color {
    ensure_contrast(accent_color(t), surface_pane(t), 4.5)
}

pub fn danger_color(t: &Theme) -> Color {
    roles(t).bad
}

pub fn danger_text_color(t: &Theme) -> Color {
    ensure_contrast(danger_color(t), surface_pane(t), 4.5)
}

pub fn success_color(t: &Theme) -> Color {
    roles(t).good
}

pub fn warning_color(t: &Theme) -> Color {
    roles(t).warn
}

pub fn focused_border_color(t: &Theme) -> Color {
    accent_color(t)
}

/// Resting elevation for every pane: a soft, tight shadow.
pub fn shadow_rest(t: &Theme) -> Shadow {
    Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, if is_light(t) { 0.08 } else { 0.30 }),
        offset: Vector::new(0.0, 1.0),
        blur_radius: 4.0,
    }
}

/// Raised elevation for the focused pane and modals.
pub fn shadow_focus(t: &Theme) -> Shadow {
    Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, if is_light(t) { 0.16 } else { 0.50 }),
        offset: Vector::new(0.0, 4.0),
        blur_radius: 16.0,
    }
}

// Semantic palette slots. DUPE, QRM, TX and errors use `danger` (red
// in every built-in). MULT uses `warning` (yellow or gold), which reads
// as "act on this" without the alarm of DUPE. The cursor uses primary.
// Badges reach these through `widgets::Tone`.

pub fn error_banner_fill(t: &Theme) -> Fill {
    let r = roles(t);
    Fill { color: r.banner, text: r.banner_on }
}

/// MULT as a foreground color (bandmap call labels, score and available
/// counts). It is contrast-adjusted because raw warning yellow is
/// unreadable on light themes.
pub fn mult_color(t: &Theme) -> Color {
    roles(t).mult
}

pub fn cursor_color(t: &Theme) -> Color {
    roles(t).cursor
}

/// Unworked, non-mult spot dot on the bandmap.
pub fn new_spot_color(t: &Theme) -> Color {
    roles(t).spot_new
}

pub fn worked_spot_color(t: &Theme) -> Color {
    roles(t).spot_worked
}

// ---------------------------------------------------------------------
// Container styles
// ---------------------------------------------------------------------

/// Raised tile: metric cards and grouped stats. Use it sparingly.
/// Tables are flat (see `widgets::table_row`), not a card per row.
pub fn tile_style(t: &Theme) -> container::Style {
    container::Style {
        background: Some(surface_raised(t).into()),
        border: Border {
            color: border_color(t),
            width: 1.0,
            radius: RADIUS_MD.into(),
        },
        ..container::Style::default()
    }
}

// ---------------------------------------------------------------------
// Text style closures (for `.style(...)` on text widgets)
// ---------------------------------------------------------------------

// Kinds of data each have a colour, so a table reads as structured the
// way highlighted code does. A state (DUPE, VOID, a multiplier) still
// takes precedence over the kind.

/// A callsign.
pub fn call(t: &Theme) -> text::Style {
    text::Style { color: Some(roles(t).call) }
}

/// A band.
pub fn band(t: &Theme) -> text::Style {
    text::Style { color: Some(roles(t).band) }
}

/// A frequency.
pub fn freq(t: &Theme) -> text::Style {
    text::Style { color: Some(freq_color(t)) }
}

pub fn freq_color(t: &Theme) -> Color {
    roles(t).freq
}

/// A mode.
pub fn mode(t: &Theme) -> text::Style {
    text::Style { color: Some(roles(t).mode) }
}

pub fn body(t: &Theme) -> text::Style {
    text::Style {
        color: Some(text_color(t)),
    }
}

pub fn muted(t: &Theme) -> text::Style {
    text::Style {
        color: Some(muted_color(t)),
    }
}

pub fn very_muted(t: &Theme) -> text::Style {
    text::Style {
        color: Some(very_muted_color(t)),
    }
}

pub fn accent(t: &Theme) -> text::Style {
    text::Style {
        color: Some(accent_text_color(t)),
    }
}

pub fn danger(t: &Theme) -> text::Style {
    text::Style {
        color: Some(danger_text_color(t)),
    }
}

pub fn mult(t: &Theme) -> text::Style {
    text::Style {
        color: Some(mult_color(t)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every colour accessor's value for a theme, one per line, as text.
    fn colours_of(t: &Theme) -> String {
        let hex = |c: Color| {
            let [r, g, b, a] = c.into_rgba8();
            format!("{r:02x}{g:02x}{b:02x}{a:02x}")
        };
        let banner = error_banner_fill(t);
        let rows = [
            ("canvas", surface_canvas(t)),
            ("pane", surface_pane(t)),
            ("raised", surface_raised(t)),
            ("sunken", surface_sunken(t)),
            ("stripe", row_stripe(t)),
            ("border", border_color(t)),
            ("text", text_color(t)),
            ("muted", muted_color(t)),
            ("very_muted", very_muted_color(t)),
            ("accent", accent_color(t)),
            ("accent_text", accent_text_color(t)),
            ("accent_tint", accent_tint(t)),
            ("bar", bar_ground(t)),
            ("title", title_fill(t, false).color),
            ("title_text", title_fill(t, false).text),
            ("call", call(t).color.unwrap()),
            ("band", band(t).color.unwrap()),
            ("freq", freq_color(t)),
            ("mode", mode(t).color.unwrap()),
            ("focused_border", focused_border_color(t)),
            ("danger", danger_color(t)),
            ("danger_text", danger_text_color(t)),
            ("success", success_color(t)),
            ("warning", warning_color(t)),
            ("mult", mult_color(t)),
            ("cursor", cursor_color(t)),
            ("new_spot", new_spot_color(t)),
            ("worked_spot", worked_spot_color(t)),
            ("banner", banner.color),
            ("banner_text", banner.text),
            ("shadow_rest", shadow_rest(t).color),
            ("shadow_focus", shadow_focus(t).color),
        ];
        let mut out = format!("[{t}] light={}\n", is_light(t));
        for (name, color) in rows {
            out.push_str(&format!("{name} {}\n", hex(color)));
        }
        out
    }

    /// The colours every built-in theme draws in are recorded, so that
    /// none moves by accident; this fails if one does. After a
    /// deliberate change, record them again with `CLOGGER_BLESS=1 cargo
    /// test -p logger-gui built_in_themes_draw_as_recorded`.
    #[test]
    fn built_in_themes_draw_as_recorded() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/builtin-colours.txt");
        let now: String = Theme::ALL.iter().map(colours_of).collect();
        if std::env::var_os("CLOGGER_BLESS").is_some() {
            std::fs::write(path, &now).expect("write recorded colours");
        }
        let recorded = std::fs::read_to_string(path).expect("recorded colours");
        for (was, is) in recorded.lines().zip(now.lines()) {
            assert_eq!(was, is, "a built-in theme's colour changed");
        }
        assert_eq!(recorded.lines().count(), now.lines().count());
    }

    #[test]
    fn contrast_extremes() {
        let c = contrast(Color::BLACK, Color::WHITE);
        assert!((c - 21.0).abs() < 0.01, "{c}");
        assert!((contrast(Color::WHITE, Color::WHITE) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn ensure_contrast_reaches_target_on_every_builtin() {
        for theme in Theme::ALL {
            let bg = surface_pane(theme);
            let fg = accent_text_color(theme);
            assert!(
                contrast(fg, bg) >= 4.5 - 1e-3,
                "{theme}: accent text contrast {}",
                contrast(fg, bg)
            );
            assert!(contrast(muted_color(theme), bg) >= 3.0, "{theme}: muted too faint");
        }
    }
}

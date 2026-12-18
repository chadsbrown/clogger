//! Roles: every colour the GUI draws in, by what it is for.
//!
//! A palette gives six colours. The GUI needs about thirty: four
//! surfaces, borders, three weights of text, fills and the text that
//! goes on them. [`Roles::derive`] blends the rest from a palette, with
//! the formulas `panes/style.rs` has always used, so iced's built-in
//! themes and palette files look as they did. A theme that wants to
//! choose every colour registers its own roles under its name with
//! [`register`].
//!
//! iced hands a style closure nothing but `&Theme`, which carries a
//! palette and a name. So roles are found from the theme: [`of`] derives
//! them for a built-in, and looks a custom theme's up by name. The last
//! answer is kept, since nearly every call in a frame asks about the
//! same theme.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, RwLock};

use iced::{Color, Theme};

use crate::panes::style::{ensure_contrast, lerp};

/// Every colour a theme supplies. `panes/style.rs` hands them out; panes
/// and widgets ask it, never this.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Roles {
    /// The workspace behind the panes.
    pub frame: Color,
    /// Pane and modal surface: a shade off the palette's background.
    pub pane: Color,
    /// Metric tiles and secondary buttons: a step up from the pane.
    pub raised: Color,
    /// Text-entry boxes, and the wells tables and the bandmap sit in:
    /// the palette's background, a step down from the pane.
    pub field: Color,
    /// The alternating stripe in tables, on the field colour.
    pub stripe: Color,
    /// Hairline borders and dividers.
    pub border: Color,
    pub text: Color,
    /// Labels, units, column headers.
    pub muted: Color,
    /// Placeholders, captions: text meant to recede.
    pub faint: Color,
    /// Focus borders, the caret, accent bars, primary buttons.
    pub accent: Color,
    /// Text on an accent fill.
    pub accent_on: Color,
    /// A primary button under the pointer, and the text on it.
    pub accent_hover: Color,
    pub accent_hover_on: Color,
    /// A faint tint behind what the accent marks: the newest QSO, the
    /// active radio.
    pub selection: Color,
    /// Status fills, and the text on each.
    pub good: Color,
    pub good_on: Color,
    pub warn: Color,
    pub warn_on: Color,
    pub bad: Color,
    pub bad_on: Color,
    /// A solid neutral badge, and the text on it.
    pub chip: Color,
    pub chip_on: Color,
    /// A multiplier, as text or a dot.
    pub mult: Color,
    /// An unworked spot that is not a multiplier.
    pub spot_new: Color,
    /// A spot already worked.
    pub spot_worked: Color,
    /// The rig cursor on the bandmap.
    pub cursor: Color,
    /// The error banner, and the text on it.
    pub banner: Color,
    pub banner_on: Color,
    /// The toolbar and the status bar.
    pub bar: Color,
    /// The title bar of a pane that does not have the focus: a softer
    /// tone of the accent. The one that has it is filled with the accent.
    pub title: Color,
    /// Kinds of data, coloured as syntax highlighting colours code: a
    /// callsign, a band, a frequency, a mode.
    pub call: Color,
    pub band: Color,
    pub freq: Color,
    pub mode: Color,
}

/// How far the alternate row of a table leans from its ground (the
/// field colour) towards the text.
pub const STRIPE_TINT: f32 = 0.035;

/// How strongly the accent tints the row or tile it marks.
pub const SELECTION_TINT: f32 = 0.22;

/// The toolbar and status bar ground: the pane, leaning to the accent
/// as far as the text and dim text on it stay easy to read.
pub fn bar_of(pane: Color, accent: Color, text: Color, muted: Color) -> Color {
    use crate::panes::style::contrast;
    [0.16, 0.12, 0.08, 0.04]
        .into_iter()
        .map(|tint| lerp(pane, accent, tint))
        .find(|&bar| contrast(text, bar) >= 4.6 && contrast(muted, bar) >= 2.6)
        .unwrap_or(pane)
}

/// The title bar of a pane without the focus: the accent, softened
/// towards the pane so the focused pane's full accent stands out from it.
pub fn title_of(pane: Color, accent: Color) -> Color {
    lerp(pane, accent, 0.55)
}

/// A colour's hue in degrees and its saturation.
fn hue_sat(c: Color) -> (f32, f32) {
    let [h, s, _] = theme_data::to_hsl(c);
    (h, s)
}

/// How far apart two hues are, in degrees.
fn hue_gap(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d)
}

/// The colours for callsigns, bands and frequencies, in that order.
///
/// They come first from `spare`, the hues a palette has no other job
/// for, and then from a few fixed hues given the accent's strength. A
/// hue is passed over if it could be taken for one of `reserved` (DUPE,
/// MULT, a new spot) or for one already chosen. A theme with no colour
/// in it at all keeps its data in its text colours. Each is made to
/// read on the pane and in an entry field.
pub fn data_colors(
    pane: Color,
    field: Color,
    text: Color,
    muted: Color,
    accent: Color,
    reserved: [Color; 3],
    spare: &[Color],
) -> [Color; 3] {
    const NEAR: f32 = 28.0;
    const GREY: f32 = 0.15;
    let (_, accent_sat) = hue_sat(accent);
    let lightness = if is_light(pane) { 0.36 } else { 0.68 };
    let made = [195.0, 275.0, 230.0, 320.0, 150.0]
        .map(|hue| theme_data::from_hsl::<Color>([hue, accent_sat.min(0.7), lightness]));
    let mut avoid: Vec<f32> =
        reserved.iter().map(|&c| hue_sat(c)).filter(|&(_, s)| s > GREY).map(|(h, _)| h).collect();
    let mut chosen = vec![];
    for candidate in spare.iter().chain(&made) {
        let (hue, sat) = hue_sat(*candidate);
        if chosen.len() < 3 && sat > GREY && avoid.iter().all(|&h| hue_gap(h, hue) > NEAR) {
            avoid.push(hue);
            chosen.push(*candidate);
        }
    }
    let pick = |i: usize, min: f32, fallback: Color| {
        chosen
            .get(i)
            .map_or(fallback, |&c| ensure_contrast(ensure_contrast(c, pane, min), field, min))
    };
    [pick(0, 4.5, text), pick(1, 3.5, muted), pick(2, 3.5, text)]
}

impl Roles {
    /// Blends every role from a theme's palette and lifts the panes off
    /// its background ([`lift`]). A test in `panes/style.rs` holds the
    /// built-in themes to the result.
    pub fn derive(theme: &Theme) -> Roles {
        lift(Roles::flat(theme))
    }

    /// Blends every role from a theme's palette, with the panes on the
    /// palette's background itself. A theme file starts from this, since
    /// it names its own pane and field.
    pub fn flat(theme: &Theme) -> Roles {
        let ext = theme.extended_palette();
        let (pane, text) = (ext.background.base.color, ext.background.base.text);
        let light = is_light(pane);
        let frame = if light {
            lerp(pane, text, 0.07)
        } else {
            lerp(pane, Color::BLACK, 0.32)
        };
        let faint = ensure_contrast(lerp(pane, text, 0.44), pane, 2.0);
        let accent = ext.primary.base.color;
        let muted = ensure_contrast(lerp(pane, text, 0.64), pane, 3.0);
        let mult = ensure_contrast(ext.warning.base.color, pane, 3.0);
        let field = lerp(pane, frame, 0.6);
        let [call, band, freq] = data_colors(
            pane,
            field,
            text,
            muted,
            accent,
            [ext.danger.base.color, mult, ext.success.base.color],
            &[],
        );
        Roles {
            frame,
            pane,
            raised: lerp(pane, text, 0.05),
            field,
            stripe: lerp(field, text, STRIPE_TINT),
            border: lerp(pane, text, if light { 0.16 } else { 0.14 }),
            text,
            muted,
            faint,
            accent,
            accent_on: ext.primary.base.text,
            accent_hover: ext.primary.strong.color,
            accent_hover_on: ext.primary.strong.text,
            selection: lerp(pane, accent, SELECTION_TINT),
            good: ext.success.base.color,
            good_on: ext.success.base.text,
            warn: ext.warning.base.color,
            warn_on: ext.warning.base.text,
            bad: ext.danger.base.color,
            bad_on: ext.danger.base.text,
            chip: ext.background.strong.color,
            chip_on: ext.background.strong.text,
            mult,
            spot_new: ensure_contrast(ext.success.base.color, pane, 3.0),
            spot_worked: faint,
            cursor: accent,
            banner: ext.danger.strong.color,
            banner_on: ext.danger.strong.text,
            bar: bar_of(pane, accent, text, muted),
            title: title_of(pane, accent),
            call,
            band,
            freq,
            mode: muted,
        }
    }
}

/// Lifts the panes a shade off the palette's background, which is left
/// to the wells that tables, the bandmap and entry fields sit in. Data
/// is then on the colour the palette was drawn for, and pane, well and
/// workspace are three grounds, not two.
///
/// `r` is a theme's roles with the pane on the background and `raised`
/// the palette's own surface shade, if it has one.
pub fn lift(r: Roles) -> Roles {
    let contrast = |a: Color, b: Color| theme_data::contrast(a, b);
    let ground = r.pane;
    let tile = |pane: Color| lerp(pane, r.text, 0.06);
    // The palette's surface shade where it is a visible step, else a
    // blend; either way only as far as text still reads on a tile.
    let step = if contrast(r.raised, ground) >= 1.12 { r.raised } else { lerp(ground, r.text, 0.08) };
    let pane = [1.0, 0.6, 0.3]
        .into_iter()
        .map(|amount| lerp(ground, step, amount))
        .find(|&p| contrast(r.text, tile(p)) >= 4.6)
        .unwrap_or(ground);
    // The workspace has to stay apart from the lifted pane.
    let frame = if contrast(r.frame, pane) >= 1.15 {
        r.frame
    } else if is_light(pane) {
        lerp(pane, r.text, 0.12)
    } else {
        lerp(ground, Color::BLACK, 0.32)
    };
    let raised = tile(pane);
    let on_panes = |c: Color, min: f32| ensure_contrast(ensure_contrast(c, pane, min), raised, min);
    let muted = on_panes(r.muted, 3.0);
    let faint = ensure_contrast(r.faint, pane, 2.0);
    Roles {
        frame,
        pane,
        raised,
        field: ground,
        stripe: lerp(ground, r.text, STRIPE_TINT),
        border: if contrast(r.border, pane) >= 1.3 { r.border } else { lerp(pane, r.text, 0.2) },
        muted,
        faint,
        spot_worked: ensure_contrast(r.spot_worked, pane, 2.0),
        mult: ensure_contrast(r.mult, pane, 3.0),
        spot_new: ensure_contrast(r.spot_new, pane, 3.0),
        selection: lerp(pane, r.accent, SELECTION_TINT),
        bar: bar_of(pane, r.accent, r.text, muted),
        title: title_of(pane, r.accent),
        call: ensure_contrast(ensure_contrast(r.call, pane, 4.5), ground, 4.5),
        band: ensure_contrast(ensure_contrast(r.band, pane, 3.5), ground, 3.5),
        freq: ensure_contrast(ensure_contrast(r.freq, pane, 3.5), ground, 3.5),
        mode: muted,
        ..r
    }
}

/// Whether a surface is light (Rec. 709 luminance above 0.5). Shadows
/// and a few blends differ by this.
pub fn is_light(surface: Color) -> bool {
    0.2126 * surface.r + 0.7152 * surface.g + 0.0722 * surface.b > 0.5
}

/// Roles that themes set for themselves, by theme name.
static REGISTRY: LazyLock<RwLock<HashMap<String, Roles>>> = LazyLock::new(Default::default);

thread_local! {
    /// The theme last asked about and its roles. Holding the theme keeps
    /// a custom theme's allocation alive, so comparing by pointer cannot
    /// mistake a new theme at a reused address for the old one.
    static LAST: RefCell<Option<(Theme, Roles)>> = const { RefCell::new(None) };
}

/// Gives the theme called `name` its own roles, replacing any it had.
/// The theme must be a custom one; a built-in's roles are always derived.
pub fn register(name: impl Into<String>, roles: Roles) {
    if let Ok(mut registry) = REGISTRY.write() {
        registry.insert(name.into(), roles);
    }
}

/// The roles `theme` draws in.
pub fn of(theme: &Theme) -> Roles {
    LAST.with(|last| {
        if let Some((cached, roles)) = &*last.borrow()
            && same(cached, theme)
        {
            return *roles;
        }
        let roles = find(theme);
        *last.borrow_mut() = Some((theme.clone(), roles));
        roles
    })
}

/// Whether two themes are the same object: for custom themes the same
/// allocation, which needs no string comparison.
fn same(a: &Theme, b: &Theme) -> bool {
    match (a, b) {
        (Theme::Custom(a), Theme::Custom(b)) => Arc::ptr_eq(a, b),
        (Theme::Custom(_), _) | (_, Theme::Custom(_)) => false,
        _ => a == b,
    }
}

fn find(theme: &Theme) -> Roles {
    if matches!(theme, Theme::Custom(_))
        && let Ok(registry) = REGISTRY.read()
        && let Some(roles) = registry.get(&theme.to_string())
    {
        return *roles;
    }
    Roles::derive(theme)
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::theme::Palette;

    fn custom(name: &str) -> Theme {
        Theme::custom(name.to_owned(), Palette::DARK)
    }

    #[test]
    fn a_registered_theme_draws_in_its_own_roles() {
        let theme = custom("roles-test registered");
        let derived = Roles::derive(&theme);
        assert_eq!(of(&theme), derived);

        let red = Color::from_rgb(1.0, 0.0, 0.0);
        register("roles-test registered", Roles { stripe: red, ..derived });
        // The same object is still cached; a theme built afresh (as the
        // picker and the editor do) picks the new roles up.
        let rebuilt = custom("roles-test registered");
        assert_eq!(of(&rebuilt).stripe, red);
        assert_eq!(of(&rebuilt).pane, derived.pane);
    }

    #[test]
    fn built_ins_are_derived_and_told_apart() {
        assert_eq!(of(&Theme::Nord), Roles::derive(&Theme::Nord));
        assert_eq!(of(&Theme::Light), Roles::derive(&Theme::Light));
        assert_ne!(of(&Theme::Nord).pane, of(&Theme::Light).pane);
        // A custom theme named like a built-in does not disturb it.
        register("Nord", Roles { pane: Color::WHITE, ..Roles::derive(&Theme::Nord) });
        assert_eq!(of(&Theme::Nord), Roles::derive(&Theme::Nord));
    }

    #[test]
    fn two_custom_themes_with_one_palette_keep_their_own_roles() {
        let (a, b) = (custom("roles-test a"), custom("roles-test b"));
        let blue = Color::from_rgb(0.0, 0.0, 1.0);
        register("roles-test b", Roles { frame: blue, ..Roles::derive(&b) });
        assert_ne!(of(&a).frame, blue);
        assert_eq!(of(&b).frame, blue);
        assert_ne!(of(&a).frame, blue);
    }
}

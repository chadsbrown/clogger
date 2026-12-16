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
    /// Pane, toolbar, status-bar and modal surface.
    pub pane: Color,
    /// Metric tiles and secondary buttons: a step up from the pane.
    pub raised: Color,
    /// Text-entry boxes: a step down from the pane.
    pub field: Color,
    /// The alternating stripe in tables.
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
}

impl Roles {
    /// Blends every role from a theme's palette. These are the formulas
    /// the GUI used before themes could set roles themselves; a test in
    /// `panes/style.rs` holds the built-in themes to them.
    pub fn derive(theme: &Theme) -> Roles {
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
        Roles {
            frame,
            pane,
            raised: lerp(pane, text, 0.05),
            field: lerp(pane, frame, 0.6),
            stripe: lerp(pane, text, 0.028),
            border: lerp(pane, text, if light { 0.16 } else { 0.14 }),
            text,
            muted: ensure_contrast(lerp(pane, text, 0.64), pane, 3.0),
            faint,
            accent,
            accent_on: ext.primary.base.text,
            accent_hover: ext.primary.strong.color,
            accent_hover_on: ext.primary.strong.text,
            selection: lerp(pane, accent, 0.10),
            good: ext.success.base.color,
            good_on: ext.success.base.text,
            warn: ext.warning.base.color,
            warn_on: ext.warning.base.text,
            bad: ext.danger.base.color,
            bad_on: ext.danger.base.text,
            chip: ext.background.strong.color,
            chip_on: ext.background.strong.text,
            mult: ensure_contrast(ext.warning.base.color, pane, 3.0),
            spot_new: ensure_contrast(ext.success.base.color, pane, 3.0),
            spot_worked: faint,
            cursor: accent,
            banner: ext.danger.strong.color,
            banner_on: ext.danger.strong.text,
        }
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

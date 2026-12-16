//! Fonts: the pair clogger ships, and the user's choice of an installed
//! one instead.
//!
//! Every view asks iced for its generic sans-serif or monospace font
//! (`style::FONT_UI`, `style::FONT_MONO` and their weights). This module
//! decides which family each of those means, so a change of font needs
//! no change to any view.

use std::borrow::Cow;

use iced::advanced::graphics::text::font_system;
use theme_data::fonts::{self, Families};

use crate::panes::style;

/// Which of the two fonts a choice is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontKind {
    /// Labels, buttons and prose.
    Text,
    /// Callsigns, frequencies and tables.
    Data,
}

impl FontKind {
    /// The family clogger ships for this kind.
    pub fn bundled(self) -> &'static str {
        match self {
            FontKind::Text => fonts::SANS,
            FontKind::Data => fonts::MONO,
        }
    }
}

/// One entry in a font drop-down.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontChoice {
    /// The font clogger ships.
    Bundled(&'static str),
    /// A family installed on this machine.
    Installed(String),
}

impl FontChoice {
    /// What the layout file stores: nothing for the shipped font.
    pub fn to_saved(&self) -> Option<String> {
        match self {
            FontChoice::Bundled(_) => None,
            FontChoice::Installed(name) => Some(name.clone()),
        }
    }
}

impl std::fmt::Display for FontChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FontChoice::Bundled(name) => write!(f, "{name} (built in)"),
            FontChoice::Installed(name) => f.write_str(name),
        }
    }
}

/// The drop-down for one kind of font: the shipped one first, then what
/// is installed.
pub fn choices(kind: FontKind, families: &Families) -> Vec<FontChoice> {
    let installed = match kind {
        FontKind::Text => &families.all,
        FontKind::Data => &families.monospace,
    };
    std::iter::once(FontChoice::Bundled(kind.bundled()))
        .chain(
            installed
                .iter()
                // The icon font is in the list of faces but is no font
                // to read in.
                .filter(|name| name.as_str() != kind.bundled() && name.as_str() != style::ICON_FAMILY)
                .cloned()
                .map(FontChoice::Installed),
        )
        .collect()
}

/// The entry of `choices` that a saved name selects: the shipped font
/// when nothing is saved, or the saved family is not on this machine.
pub fn selected(kind: FontKind, saved: Option<&str>, choices: &[FontChoice]) -> FontChoice {
    saved
        .map(|name| FontChoice::Installed(name.to_owned()))
        .filter(|choice| choices.contains(choice))
        .unwrap_or(FontChoice::Bundled(kind.bundled()))
}

/// Registers the shipped fonts and makes them the default. Call once,
/// before anything is drawn.
pub fn install() {
    if let Ok(mut system) = font_system().write() {
        for bytes in style::FONT_FILES {
            system.load_font(Cow::Borrowed(bytes));
        }
    }
    apply(None, None);
}

/// Every font family this machine has, as iced found them.
pub fn families() -> Families {
    let Ok(mut system) = font_system().write() else {
        return Families::default();
    };
    let faces = system.raw().db().faces();
    Families::from_faces(
        faces.flat_map(|face| face.families.iter().map(|(name, _)| (name.clone(), face.monospaced))),
    )
}

/// Draws text in the chosen families from now on, or in the shipped
/// ones where a choice is `None` or not installed.
pub fn apply(text: Option<&str>, data: Option<&str>) {
    let installed = families();
    let text = fonts::resolve(text, &installed.all, fonts::SANS);
    let data = fonts::resolve(data, &installed.monospace, fonts::MONO);
    let Ok(mut system) = font_system().write() else {
        return;
    };
    let db = system.raw().db_mut();
    db.set_sans_serif_family(text);
    db.set_monospace_family(data);
    // Text already on screen is only laid out again when the font system
    // says it has changed, and loading a font is the one thing that makes
    // it say so. An empty one adds nothing.
    system.load_font(Cow::Owned(vec![]));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some_families() -> Families {
        Families::from_faces([
            ("Arial", false),
            ("Consolas", true),
            ("Inter", false),
            ("JetBrains Mono", true),
            ("lucide", false),
        ])
    }

    #[test]
    fn the_shipped_font_leads_each_list_and_is_not_repeated() {
        let families = some_families();
        let text: Vec<String> =
            choices(FontKind::Text, &families).iter().map(ToString::to_string).collect();
        assert_eq!(text, ["Inter (built in)", "Arial", "Consolas", "JetBrains Mono"]);
        let data: Vec<String> =
            choices(FontKind::Data, &families).iter().map(ToString::to_string).collect();
        assert_eq!(data, ["JetBrains Mono (built in)", "Consolas"]);
    }

    #[test]
    fn a_saved_font_that_is_gone_selects_the_shipped_one() {
        let list = choices(FontKind::Data, &some_families());
        assert_eq!(
            selected(FontKind::Data, Some("Consolas"), &list),
            FontChoice::Installed("Consolas".into())
        );
        assert_eq!(selected(FontKind::Data, Some("Menlo"), &list), FontChoice::Bundled("JetBrains Mono"));
        // A proportional font is never offered for tables.
        assert_eq!(selected(FontKind::Data, Some("Arial"), &list), FontChoice::Bundled("JetBrains Mono"));
        assert_eq!(selected(FontKind::Text, None, &list), FontChoice::Bundled("Inter"));
        assert_eq!(FontChoice::Bundled("Inter").to_saved(), None);
        assert_eq!(FontChoice::Installed("Arial".into()).to_saved(), Some("Arial".into()));
    }

    #[test]
    fn the_shipped_fonts_are_installed_and_found() {
        install();
        let families = families();
        assert!(families.all.iter().any(|name| name == fonts::SANS));
        assert!(families.monospace.iter().any(|name| name == fonts::MONO));
        assert!(families.all.iter().any(|name| name == style::ICON_FAMILY));

        // iced's generic families now mean the shipped fonts, and a font
        // that does not exist leaves them in place.
        use iced::advanced::graphics::text::cosmic_text::fontdb::Family;
        let generic = || {
            let mut system = font_system().write().unwrap();
            let db = system.raw().db();
            (db.family_name(&Family::SansSerif).to_owned(), db.family_name(&Family::Monospace).to_owned())
        };
        assert_eq!(generic(), (fonts::SANS.to_owned(), fonts::MONO.to_owned()));
        let before = font_system().read().unwrap().version();
        apply(Some("No Such Font"), Some("Nor This One"));
        assert_eq!(generic(), (fonts::SANS.to_owned(), fonts::MONO.to_owned()));
        // Text already laid out is redone only when this moves on.
        assert_ne!(font_system().read().unwrap().version(), before);
    }
}

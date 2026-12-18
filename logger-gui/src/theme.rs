//! The themes the picker offers, and where they come from.
//!
//! A theme here is an iced [`Theme`] built from a palette: a background,
//! text, an accent and three status colours. Everything else the GUI
//! draws is blended from those in `panes/style.rs`, the same way it is
//! for iced's built-in themes, so a palette from any source looks like
//! clogger in those colours.
//!
//! Sources, in the order the picker shows them:
//!
//! - palette files in `~/.config/clogger/themes/`;
//! - the designed families and two-colour themes, where every colour is
//!   chosen by hand and set as a role (see [`roles`]);
//! - iced's built-in themes;
//! - the collection and the Omarchy community palettes.
//!
//! The shipped themes' colours come from the `theme-data` crate shared
//! with slogger.
//!
//! The chosen theme is saved by name, so names are unique: shipped themes
//! claim theirs first, and a file that collides is shown with "(custom)"
//! appended.

pub mod roles;
pub mod spec;

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use iced::theme::Palette;
use iced::{Color, Theme};
use theme_data::{contrast, ink_on, is_yaml, mix, theme_files, Accents, Look, Scheme};

use crate::panes::style::ensure_contrast;
use roles::Roles;
use spec::Spec;

/// Where a picker theme comes from. The picker groups its tiles by this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// A palette file in the user's themes folder.
    Custom,
    /// A designed family: six grounds at three strengths of contrast,
    /// and two for a dark shack.
    Designed,
    /// Built on a primary and a secondary colour.
    Duo,
    /// A scheme from a well-known editor or terminal theme.
    Bundled,
    /// A palette from the Omarchy community theme list.
    Community,
    /// One of iced's built-in themes.
    BuiltIn,
}

impl Source {
    /// Picker sections, in the order they are shown.
    pub const ALL: [Source; 6] = [
        Source::Custom,
        Source::Designed,
        Source::Duo,
        Source::BuiltIn,
        Source::Bundled,
        Source::Community,
    ];

    /// Section heading in the picker.
    pub fn title(self) -> &'static str {
        match self {
            Source::Custom => "Your themes",
            Source::Designed => "Families",
            Source::Duo => "Two-colour",
            Source::BuiltIn => "Classics",
            Source::Bundled => "Collection",
            Source::Community => "Omarchy community",
        }
    }
}

/// One theme the picker offers.
#[derive(Debug, Clone)]
pub struct Entry {
    pub source: Source,
    pub theme: Theme,
    /// The name the picker shows and the layout file stores.
    pub name: String,
    /// Whether the background is dark, for the picker's filter.
    pub dark: bool,
    /// The colours the picker draws this theme's tile in.
    pub preview: Preview,
    /// The full theme file this came from, if it is one the editor can
    /// change in place.
    pub file: Option<PathBuf>,
}

/// A theme in miniature: enough of its colours to draw a picker tile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Preview {
    pub pane: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub good: Color,
    pub warn: Color,
    pub bad: Color,
}

impl Entry {
    pub fn new(source: Source, theme: Theme) -> Self {
        let name = theme.to_string();
        let r = roles::of(&theme);
        let preview = Preview {
            pane: r.pane,
            text: r.text,
            muted: r.muted,
            accent: r.accent,
            good: r.good,
            warn: r.warn,
            bad: r.bad,
        };
        Entry { source, theme, name, dark: theme_data::dark(r.pane), preview, file: None }
    }
}

/// The theme a first run starts in, and the fallback when a saved name
/// no longer resolves.
pub fn default_theme() -> Theme {
    Theme::Dark
}

/// Where the user's palette files live: `themes/` beside the layout file.
pub fn themes_dir() -> Option<PathBuf> {
    crate::mdi::layout_path()?.parent().map(|dir| dir.join("themes"))
}

/// Every theme the picker offers, with a note for each palette file that
/// could not be used. Reads the themes folder, so call it at startup and
/// when the picker opens, not per frame.
pub fn load() -> (Vec<Entry>, Vec<String>) {
    load_from(themes_dir().as_deref())
}

/// Looks an entry up by the name the picker shows.
pub fn entry<'a>(themes: &'a [Entry], name: &str) -> Option<&'a Entry> {
    themes.iter().find(|e| e.name == name)
}

/// Looks a theme up by the name the picker shows.
pub fn by_name(themes: &[Entry], name: &str) -> Option<Theme> {
    themes.iter().find(|e| e.name == name).map(|e| e.theme.clone())
}

pub fn load_from(custom: Option<&Path>) -> (Vec<Entry>, Vec<String>) {
    let designed = theme_data::LOOKS.iter().map(|l| Entry::new(Source::Designed, look_theme(l)));
    let duos = theme_data::DUOS.iter().map(|l| Entry::new(Source::Duo, look_theme(l)));
    let built_in = Theme::ALL.iter().cloned().map(|t| Entry::new(Source::BuiltIn, t));
    let bundled = theme_data::bundled().map(|(name, s)| Entry::new(Source::Bundled, theme_of(name, &s)));
    let community =
        theme_data::community().map(|(name, s)| Entry::new(Source::Community, theme_of(name, &s)));
    let shipped: Vec<Entry> =
        designed.chain(duos).chain(built_in).chain(bundled).chain(community).collect();

    // The shipped themes claim their names first, so a saved choice keeps
    // meaning the same theme whatever files appear later.
    let mut names: HashSet<String> = shipped.iter().map(|e| e.name.clone()).collect();
    let mut entries = vec![];
    let mut problems = vec![];

    for (stem, path) in custom.map(theme_files).unwrap_or_default() {
        let shown = path.file_name().and_then(|f| f.to_str()).unwrap_or(&stem).to_owned();
        // Omarchy keeps each theme in a folder as `colors.toml`; name the
        // folder, or every such file reads the same.
        let shown = if shown == "colors.toml" { format!("{stem}/{shown}") } else { shown };
        let mut problem = |what: String| {
            tracing::warn!(path = %path.display(), "theme file: {what}");
            problems.push(format!("{shown}: {what}"));
        };
        let (name, parsed) = match read_theme_file(&path, &stem) {
            Ok((name, parsed, notes)) => {
                notes.into_iter().for_each(&mut problem);
                (name, parsed)
            }
            Err(why) => {
                problem(format!("skipped, {why}"));
                continue;
            }
        };
        let name = if names.insert(name.clone()) {
            name
        } else {
            let tagged = format!("{name} (custom)");
            if !names.insert(tagged.clone()) {
                problem(format!("skipped, there is already a theme named {name}"));
                continue;
            }
            tagged
        };
        let (theme, file) = match parsed {
            Parsed::Palette(scheme) => (theme_of(name, &scheme), None),
            Parsed::Full(spec) => (spec.theme_named(name), Some(path.clone())),
        };
        entries.push(Entry { file, ..Entry::new(Source::Custom, theme) });
    }
    entries.extend(shipped);
    (entries, problems)
}

enum Parsed {
    /// A handful of colours; clogger decides where they go.
    Palette(Scheme),
    /// Every colour.
    Full(Box<Spec>),
}

/// Reads one theme file: its name, what it holds, and a note for each
/// entry that could not be used. `Err` says why the file is no theme.
fn read_theme_file(path: &Path, stem: &str) -> Result<(String, Parsed, Vec<String>), String> {
    let src = std::fs::read_to_string(path).map_err(|e| format!("could not be read ({e})"))?;
    let accents = fallback();
    if is_yaml(path) {
        let (name, scheme) = theme_data::parse_base16(&src, stem, &accents)
            .ok_or("it has no base00 and base05 colours")?;
        return Ok((name, Parsed::Palette(scheme), vec![]));
    }
    let table: toml::Table = src
        .parse()
        .map_err(|e: toml::de::Error| format!("it is not valid TOML ({})", e.message()))?;
    if spec::is_spec(&table) {
        let (spec, notes) = Spec::from_table(&table, stem)?;
        return Ok((spec.name.clone(), Parsed::Full(Box::new(spec)), notes));
    }
    let (name, scheme) = theme_data::parse_palette(&table, stem, &accents)
        .ok_or("it has no background and foreground colours")?;
    Ok((name, Parsed::Palette(scheme), vec![]))
}

/// The accent and status colours a palette file gets when it names none:
/// those of clogger's default theme, so a two-colour file still looks
/// like clogger.
fn fallback() -> Accents {
    let p = default_theme().palette();
    Accents {
        accent: p.primary.into(),
        green: p.success.into(),
        yellow: p.warning.into(),
        red: p.danger.into(),
    }
}

/// Builds the iced theme for a palette. Only six of the scheme's twelve
/// colours are used: `panes/style.rs` blends surfaces, borders and muted
/// text from the background and text, and keeps accent and status
/// colours readable where they are used as text.
///
/// clogger gives two of those colours fixed meanings: the danger colour
/// is DUPE and the warning colour is MULT. Some palettes have a yellow
/// that is all but their red, so the warning colour is the first of the
/// palette's yellow, its orange and clogger's own yellow that can be
/// told from the red.
fn theme_of(name: impl Into<String>, scheme: &Scheme) -> Theme {
    let red: Color = scheme.red.into();
    let own: Color = fallback().yellow.into();
    let warning = [scheme.yellow.into(), scheme.orange.into(), own]
        .into_iter()
        .find(|&c| apart(c, red) > 0.3)
        .unwrap_or(own);
    let name = name.into();
    let theme = Theme::custom(
        name.clone(),
        Palette {
            background: scheme.background.into(),
            text: scheme.text.into(),
            primary: scheme.accent.into(),
            success: scheme.green.into(),
            warning,
            danger: red,
        },
    );

    // The palette's own shades stand in for clogger's blends where they
    // can do the job, and its spare hues colour the data.
    let base = Roles::flat(&theme);
    let pane = base.pane;
    let (surface, line, muted): (Color, Color, Color) =
        (scheme.surface.into(), scheme.line.into(), scheme.muted.into());
    // The surface shade is used as far as text still reads on it; some
    // palettes mean it for a selection, not for something to read on.
    let surface = [1.0, 0.5, 0.25]
        .into_iter()
        .map(|amount| mix(pane, surface, amount))
        .find(|&s| contrast(base.text, s) >= 4.6)
        .unwrap_or(base.raised);
    let border = mix(pane, line, 0.6);
    // The palette's dim text has to read on its surface shade too.
    let muted = ensure_contrast(ensure_contrast(muted, pane, 3.0), surface, 3.0);
    let [call, band, freq] = roles::data_colors(
        pane,
        base.field,
        base.text,
        muted,
        base.accent,
        [base.bad, base.mult, base.good],
        &[scheme.cyan.into(), scheme.magenta.into(), scheme.accent.into(), scheme.orange.into()],
    );
    // The panes then take the surface shade, and the background is left
    // to the wells.
    roles::register(
        name,
        roles::lift(Roles {
            raised: surface,
            // A line too close to the background cannot edge a pane.
            border: if contrast(border, pane) >= 1.3 { border } else { base.border },
            chip: line,
            chip_on: ink_on(line),
            muted,
            faint: ensure_contrast(mix(pane, muted, 0.7), pane, 2.0),
            spot_worked: ensure_contrast(mix(pane, muted, 0.7), pane, 2.0),
            bar: roles::bar_of(pane, base.accent, base.text, muted),
            call,
            band,
            freq,
            mode: muted,
            ..base
        }),
    );
    theme
}

/// How far apart two colours are, as a distance in RGB from 0 to about
/// 1.7. A rough measure, used only to tell "the same colour" from "not".
pub(crate) fn apart(a: Color, b: Color) -> f32 {
    ((a.r - b.r).powi(2) + (a.g - b.g).powi(2) + (a.b - b.b).powi(2)).sqrt()
}

/// Builds the theme for a designed look and registers its roles.
///
/// A look names three grounds as slogger lays them out: the window
/// frame, the panes, and the fields data sits in. They map onto
/// clogger's canvas, pane and sunken surfaces. Its highlight bar is a
/// solid colour that inverts the row; clogger marks a row with a tint
/// under ordinary text, so the bar's hue is blended into the pane. The
/// colours a look has no word for (a raised tile, a table stripe) are
/// blended from its pane and text.
fn look_theme(look: &Look) -> Theme {
    let rgb = |hex: u32| -> Color { theme_data::rgb(hex).into() };
    let (pane, text) = (rgb(look.pane), rgb(look.text));
    let (accent, good, warn, bad) =
        (rgb(look.accent), rgb(look.green), rgb(look.amber), rgb(look.red));
    let theme = Theme::custom(
        look.name.to_owned(),
        Palette { background: pane, text, primary: accent, success: good, warning: warn, danger: bad },
    );
    let faint = ensure_contrast(mix(pane, text, 0.44), pane, 2.0);
    let accent_on = ink_on(accent);
    let mult = ensure_contrast(warn, pane, 3.0);
    let [call, band, freq] =
        roles::data_colors(pane, rgb(look.field), text, rgb(look.muted), accent, [bad, mult, good], &[]);
    roles::register(
        look.name,
        Roles {
            frame: rgb(look.chrome),
            pane,
            raised: mix(pane, text, 0.05),
            field: rgb(look.field),
            stripe: mix(rgb(look.field), text, roles::STRIPE_TINT),
            border: rgb(look.line),
            text,
            muted: rgb(look.muted),
            faint,
            accent,
            accent_on,
            accent_hover: mix(accent, accent_on, 0.12),
            accent_hover_on: accent_on,
            selection: mix(pane, rgb(look.select), roles::SELECTION_TINT),
            good,
            good_on: ink_on(good),
            warn,
            warn_on: ink_on(warn),
            bad,
            bad_on: ink_on(bad),
            chip: rgb(look.line),
            chip_on: ink_on(rgb(look.line)),
            mult,
            spot_new: ensure_contrast(good, pane, 3.0),
            spot_worked: faint,
            cursor: accent,
            banner: bad,
            banner_on: ink_on(bad),
            bar: roles::bar_of(pane, accent, text, rgb(look.muted)),
            title: roles::title_of(pane, accent),
            call,
            band,
            freq,
            mode: rgb(look.muted),
        },
    );
    theme
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panes::style;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("clogger-themes-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The community palettes are other people's work, so their notice
    /// ships in this repository too. It is a copy of the crate's; this
    /// fails when the crate's changes, so the copy gets refreshed.
    #[test]
    fn the_third_party_notice_in_docs_matches_the_crate() {
        let doc = include_str!("../../docs/third-party-themes.md");
        assert!(
            doc.ends_with(theme_data::THIRD_PARTY_NOTICE),
            "docs/third-party-themes.md is out of date: replace everything after its \
             introduction with theme-data's THIRD-PARTY-THEMES.md"
        );
    }

    #[test]
    fn theme_names_are_unique() {
        let (themes, problems) = load_from(None);
        assert!(problems.is_empty());
        let names: HashSet<&str> = themes.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names.len(), themes.len());
        assert_eq!(
            themes.len(),
            Theme::ALL.len()
                + theme_data::LOOKS.len()
                + theme_data::DUOS.len()
                + theme_data::BUNDLED.len()
                + theme_data::COMMUNITY.len()
        );
    }

    /// Existing users must see no change: every built-in theme is still
    /// offered under its own name and is the very same theme.
    #[test]
    fn built_in_themes_are_offered_unchanged() {
        let (themes, _) = load_from(None);
        for built_in in Theme::ALL {
            let found = by_name(&themes, &built_in.to_string()).expect("built-in is offered");
            assert_eq!(&found, built_in);
        }
        assert!(by_name(&themes, &default_theme().to_string()).is_some());
        assert!(by_name(&themes, "No Such Theme").is_none());
    }

    #[test]
    fn palette_files_join_the_list_and_bad_ones_are_reported() {
        let dir = temp_dir("files");
        std::fs::write(
            dir.join("shack-red.toml"),
            "background = \"#201010\"\nforeground = \"#f0e0e0\"\naccent = \"#ff4040\"\n",
        )
        .unwrap();
        // Collides with a built-in: kept, but renamed.
        std::fs::write(
            dir.join("nord.toml"),
            "name = \"Nord\"\nbackground = \"#000000\"\nforeground = \"#ffffff\"\n",
        )
        .unwrap();
        std::fs::write(dir.join("tube.yaml"), "scheme: Tube\nbase00: 101010\nbase05: e0e0e0\n")
            .unwrap();
        std::fs::write(dir.join("broken.toml"), "this is not toml [").unwrap();
        std::fs::write(dir.join("empty.toml"), "accent = \"#ff0000\"\n").unwrap();
        std::fs::create_dir_all(dir.join("osaka")).unwrap();
        std::fs::write(
            dir.join("osaka/colors.toml"),
            "background = \"#111c18\"\nforeground = \"#c1c497\"\n",
        )
        .unwrap();

        let (themes, problems) = load_from(Some(&dir));
        std::fs::remove_dir_all(&dir).unwrap();

        let custom: Vec<&str> = themes
            .iter()
            .filter(|e| e.source == Source::Custom)
            .map(|e| e.name.as_str())
            .collect();
        assert_eq!(custom, ["Nord (custom)", "Osaka", "Shack Red", "Tube"]);
        // The built-in keeps its name and its colours.
        assert_eq!(by_name(&themes, "Nord"), Some(Theme::Nord));

        let red = by_name(&themes, "Shack Red").unwrap();
        assert_eq!(red.palette().primary, iced::Color::from_rgb8(0xff, 0x40, 0x40));
        // A file that names no status colours gets clogger's own.
        assert_eq!(red.palette().success, default_theme().palette().success);

        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems.iter().any(|p| p.starts_with("broken.toml: skipped")));
        assert!(problems.iter().any(|p| p.starts_with("empty.toml: skipped")));
    }

    #[test]
    fn a_full_theme_file_loads_with_every_colour_it_sets() {
        let dir = temp_dir("full");
        std::fs::write(
            dir.join("mine.toml"),
            "name = \"Mine\"\nframe = \"#101010\"\npane = \"#202020\"\nfield = \"#181818\"\n\
             text = \"#eeeeee\"\naccent = \"#3366ff\"\nbad = \"#ff0000\"\nmult = \"#ffcc00\"\n",
        )
        .unwrap();
        let (themes, problems) = load_from(Some(&dir));
        std::fs::remove_dir_all(&dir).unwrap();

        assert!(problems.is_empty(), "{problems:?}");
        let entry = themes.iter().find(|e| e.name == "Mine").unwrap();
        assert!(entry.file.as_ref().is_some_and(|f| f.ends_with("mine.toml")));
        let mine = &entry.theme;
        let rgb = |r, g, b| Color::from_rgb8(r, g, b);
        assert_eq!(style::surface_canvas(mine), rgb(0x10, 0x10, 0x10));
        assert_eq!(style::surface_pane(mine), rgb(0x20, 0x20, 0x20));
        assert_eq!(style::surface_sunken(mine), rgb(0x18, 0x18, 0x18));
        assert_eq!(style::mult_color(mine), rgb(0xff, 0xcc, 0x00));
        assert_eq!(style::danger_color(mine), rgb(0xff, 0x00, 0x00));
    }

    #[test]
    fn a_missing_themes_folder_is_not_a_problem() {
        let (themes, problems) = load_from(Some(Path::new("/nonexistent/clogger/themes")));
        assert!(problems.is_empty());
        assert!(themes.iter().all(|e| e.source != Source::Custom));
    }

    /// The colours `style.rs` draws text in must be readable on every
    /// surface it puts them on, for every theme that ships.
    #[test]
    fn every_shipped_theme_has_readable_text() {
        let (themes, _) = load_from(None);
        for entry in &themes {
            let t = &entry.theme;
            for (what, surface) in [
                ("pane", style::surface_pane(t)),
                ("sunken", style::surface_sunken(t)),
                ("raised", style::surface_raised(t)),
            ] {
                let checks = [
                    ("text", style::text_color(t), 4.5),
                    ("muted", style::muted_color(t), 2.5),
                    ("accent text", style::accent_text_color(t), 2.5),
                    ("danger text", style::danger_text_color(t), 2.5),
                ];
                // Data sits in tables and entry fields, not on tiles.
                let data = [
                    ("callsign", style::call(t).color.unwrap(), 4.0),
                    ("band", style::band(t).color.unwrap(), 2.5),
                    ("frequency", style::freq_color(t), 2.5),
                    ("mode", style::mode(t).color.unwrap(), 2.5),
                ];
                let data = if what == "raised" { &data[..0] } else { &data[..] };
                for &(role, color, min) in checks.iter().chain(data) {
                    let ratio = style::contrast(color, surface);
                    assert!(
                        ratio >= min,
                        "{}: {role} on {what} is only {ratio:.1}:1",
                        entry.name
                    );
                }
            }
        }
    }

    /// The text on the toolbar, the status bar and both kinds of title
    /// bar must be readable in every theme that ships.
    #[test]
    fn every_shipped_theme_has_readable_bars() {
        let (themes, _) = load_from(None);
        for entry in &themes {
            let t = &entry.theme;
            let focused = style::title_fill(t, true);
            let unfocused = style::title_fill(t, false);
            let checks = [
                ("text on the toolbar", style::text_color(t), style::bar_ground(t), 4.5),
                ("dim text on the toolbar", style::muted_color(t), style::bar_ground(t), 2.3),
                ("an unfocused title", unfocused.text, unfocused.color, 3.0),
                ("the focused title", focused.text, focused.color, 3.0),
            ];
            for (what, ink, ground, min) in checks {
                let ratio = style::contrast(ink, ground);
                assert!(ratio >= min, "{}: {what} is only {ratio:.1}:1", entry.name);
            }
        }
    }

    /// A callsign, a band or a frequency must not be taken for a DUPE, a
    /// multiplier or a new spot, nor for one another, wherever a theme
    /// has colour to tell them apart with.
    #[test]
    fn data_colours_are_not_mistaken_for_states_or_each_other() {
        let hue = |c: Color| theme_data::to_hsl(c);
        let gap = |a: f32, b: f32| {
            let d = (a - b).rem_euclid(360.0);
            d.min(360.0 - d)
        };
        let (themes, _) = load_from(None);
        for entry in themes.iter().filter(|e| e.file.is_none()) {
            let r = roles::of(&entry.theme);
            let data = [("callsign", r.call), ("band", r.band), ("frequency", r.freq)];
            let states = [("DUPE", r.bad), ("MULT", r.mult), ("a new spot", r.good)];
            for (i, (what, color)) in data.iter().enumerate() {
                let [h, s, _] = hue(*color);
                if s < 0.15 {
                    continue; // drawn in a text colour
                }
                for (other, c) in states.iter().chain(&data[..i]) {
                    let [oh, os, _] = hue(*c);
                    assert!(
                        os < 0.15 || gap(h, oh) > 15.0,
                        "{}: {what} is too close to {other}",
                        entry.name
                    );
                }
            }
        }
    }

    /// A designed theme's colours are taken as chosen, not blended from
    /// its palette.
    #[test]
    fn designed_themes_draw_in_the_colours_they_name() {
        let (themes, _) = load_from(None);
        for look in theme_data::LOOKS.iter().chain(theme_data::DUOS) {
            let theme = by_name(&themes, look.name).expect("designed theme is offered");
            let rgb = |hex: u32| -> Color { theme_data::rgb(hex).into() };
            assert_eq!(style::surface_canvas(&theme), rgb(look.chrome), "{}", look.name);
            assert_eq!(style::surface_pane(&theme), rgb(look.pane), "{}", look.name);
            assert_eq!(style::surface_sunken(&theme), rgb(look.field), "{}", look.name);
            assert_eq!(style::border_color(&theme), rgb(look.line), "{}", look.name);
            assert_eq!(style::muted_color(&theme), rgb(look.muted), "{}", look.name);
        }
    }

    /// Operators learn that one colour means DUPE and another MULT. In
    /// every shipped theme the two must be told apart at a glance, from
    /// each other and from plain text.
    #[test]
    fn dupe_and_mult_stay_distinct_in_every_shipped_theme() {
        let (themes, _) = load_from(None);
        for entry in &themes {
            let t = &entry.theme;
            let (dupe, mult) = (style::danger_color(t), style::mult_color(t));
            assert!(apart(dupe, mult) > 0.15, "{}: DUPE and MULT look alike", entry.name);
            assert!(apart(mult, style::text_color(t)) > 0.1, "{}: MULT looks like text", entry.name);
        }
    }

    #[test]
    fn dark_and_light_are_told_apart() {
        let (themes, _) = load_from(None);
        let dark = |name: &str| themes.iter().find(|e| e.name == name).unwrap().dark;
        assert!(dark("Dark"));
        assert!(!dark("Light"));
        assert!(!dark("Solarized Light"));
    }
}

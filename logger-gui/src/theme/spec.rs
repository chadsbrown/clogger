//! A theme with every colour spelled out: what the theme editor works
//! on and what a full theme file holds.
//!
//! A [`Spec`] can be taken from any theme (a copy with no tie to where
//! it came from), turned back into a theme, and read from or written to
//! a TOML file of `role = "#rrggbb"` lines in the themes folder.
//!
//! The file format is shared with slogger where the two programs mean
//! the same thing by a key (`frame`, `pane`, `field`, `text`, ...).
//! clogger adds keys for what only it draws (`mult`, `spot_new`, ...),
//! and keeps the keys only slogger uses (`bar`, `button`, ...) so a
//! file saved here still carries them.

use std::path::{Path, PathBuf};

use iced::theme::Palette;
use iced::{Color, Theme};
use theme_data::{contrast, ink_on, mix, parse_hex, title_case, to_hex};

use super::roles::{self, Roles};

/// One colour a theme file sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Frame,
    Bar,
    Pane,
    Raised,
    Field,
    Stripe,
    Border,
    Text,
    Muted,
    Faint,
    Accent,
    Selection,
    Good,
    Warn,
    Bad,
    Mult,
    SpotNew,
    SpotWorked,
    Cursor,
    Call,
    Band,
    Freq,
    Mode,
}

impl Role {
    pub const COUNT: usize = 23;

    /// Every role, in file and editor order.
    pub const ALL: [Role; Role::COUNT] = [
        Role::Frame,
        Role::Bar,
        Role::Pane,
        Role::Raised,
        Role::Field,
        Role::Stripe,
        Role::Border,
        Role::Text,
        Role::Muted,
        Role::Faint,
        Role::Accent,
        Role::Selection,
        Role::Good,
        Role::Warn,
        Role::Bad,
        Role::Mult,
        Role::SpotNew,
        Role::SpotWorked,
        Role::Cursor,
        Role::Call,
        Role::Band,
        Role::Freq,
        Role::Mode,
    ];

    /// The key in a theme file.
    pub fn key(self) -> &'static str {
        match self {
            Role::Frame => "frame",
            Role::Bar => "toolbar",
            Role::Pane => "pane",
            Role::Raised => "raised",
            Role::Field => "field",
            Role::Stripe => "stripe",
            Role::Border => "border",
            Role::Text => "text",
            Role::Muted => "muted",
            Role::Faint => "faint",
            Role::Accent => "accent",
            Role::Selection => "selection",
            Role::Good => "good",
            Role::Warn => "warn",
            Role::Bad => "bad",
            Role::Mult => "mult",
            Role::SpotNew => "spot_new",
            Role::SpotWorked => "spot_worked",
            Role::Cursor => "cursor",
            Role::Call => "callsign",
            Role::Band => "band",
            Role::Freq => "frequency",
            Role::Mode => "mode",
        }
    }

    /// What the editor calls it.
    pub fn label(self) -> &'static str {
        match self {
            Role::Frame => "Workspace",
            Role::Bar => "Toolbar, status bar",
            Role::Pane => "Panes",
            Role::Raised => "Tiles and buttons",
            Role::Field => "Entry fields",
            Role::Stripe => "Table stripe",
            Role::Border => "Borders",
            Role::Text => "Text",
            Role::Muted => "Dim text",
            Role::Faint => "Faint text",
            Role::Accent => "Accent, focus",
            Role::Selection => "Highlight tint",
            Role::Good => "Good",
            Role::Warn => "Caution",
            Role::Bad => "Problem, DUPE, TX",
            Role::Mult => "Multiplier",
            Role::SpotNew => "New spot",
            Role::SpotWorked => "Worked spot",
            Role::Cursor => "Rig cursor",
            Role::Call => "Callsign",
            Role::Band => "Band",
            Role::Freq => "Frequency",
            Role::Mode => "Mode",
        }
    }

    /// The heading the editor lists it under.
    pub fn group(self) -> &'static str {
        match self {
            Role::Frame
            | Role::Bar
            | Role::Pane
            | Role::Raised
            | Role::Field
            | Role::Stripe
            | Role::Border => "Grounds",
            Role::Text | Role::Muted | Role::Faint => "Text",
            Role::Accent | Role::Selection => "Accent",
            Role::Good | Role::Warn | Role::Bad => "Status",
            Role::Mult | Role::SpotNew | Role::SpotWorked | Role::Cursor => "Contest",
            Role::Call | Role::Band | Role::Freq | Role::Mode => "Data",
        }
    }
}

/// Keys a slogger theme file may hold that clogger has no use for. They
/// are carried through a load and save untouched.
const SLOGGER_ONLY: [&str; 12] = [
    "hover",
    "bar",
    "bar_text",
    "button",
    "button_text",
    "control",
    "active_radio",
    "active_radio_text",
    "selection_text",
    "border_width",
    "status_style",
    "striped_rows",
];

/// A whole theme, nothing derived.
#[derive(Debug, Clone, PartialEq)]
pub struct Spec {
    pub name: String,
    /// Indexed by [`Role`].
    colors: [Color; Role::COUNT],
    /// Entries only slogger uses, as the file had them.
    kept: Vec<(String, toml::Value)>,
}

impl Spec {
    pub fn get(&self, role: Role) -> Color {
        self.colors[role as usize]
    }

    pub fn set(&mut self, role: Role, color: Color) {
        self.colors[role as usize] = color;
    }

    /// Everything `theme` shows, as a free-standing copy.
    pub fn from_theme(theme: &Theme) -> Self {
        Spec::from_roles(theme.to_string(), &roles::of(theme))
    }

    fn from_roles(name: String, r: &Roles) -> Self {
        let mut spec = Spec { name, colors: [Color::BLACK; Role::COUNT], kept: vec![] };
        for role in Role::ALL {
            let color = match role {
                Role::Frame => r.frame,
                Role::Bar => r.bar,
                Role::Pane => r.pane,
                Role::Raised => r.raised,
                Role::Field => r.field,
                Role::Stripe => r.stripe,
                Role::Border => r.border,
                Role::Text => r.text,
                Role::Muted => r.muted,
                Role::Faint => r.faint,
                Role::Accent => r.accent,
                Role::Selection => r.selection,
                Role::Good => r.good,
                Role::Warn => r.warn,
                Role::Bad => r.bad,
                Role::Mult => r.mult,
                Role::SpotNew => r.spot_new,
                Role::SpotWorked => r.spot_worked,
                Role::Cursor => r.cursor,
                Role::Call => r.call,
                Role::Band => r.band,
                Role::Freq => r.freq,
                Role::Mode => r.mode,
            };
            // Themes are opaque; a blend may carry a stray alpha.
            spec.set(role, Color { a: 1.0, ..color });
        }
        spec
    }

    /// The roles this theme draws in. The colours a file sets are used as
    /// given; the text that goes on a solid fill is black or white,
    /// whichever reads better on it.
    pub fn roles(&self) -> Roles {
        let c = |role| self.get(role);
        let (pane, text, accent) = (c(Role::Pane), c(Role::Text), c(Role::Accent));
        let (good, warn, bad) = (c(Role::Good), c(Role::Warn), c(Role::Bad));
        let accent_on = ink_on(accent);
        let chip = mix(pane, text, 0.22);
        Roles {
            frame: c(Role::Frame),
            pane,
            raised: c(Role::Raised),
            field: c(Role::Field),
            stripe: c(Role::Stripe),
            border: c(Role::Border),
            text,
            muted: c(Role::Muted),
            faint: c(Role::Faint),
            accent,
            accent_on,
            accent_hover: mix(accent, accent_on, 0.12),
            accent_hover_on: accent_on,
            selection: c(Role::Selection),
            good,
            good_on: ink_on(good),
            warn,
            warn_on: ink_on(warn),
            bad,
            bad_on: ink_on(bad),
            chip,
            chip_on: ink_on(chip),
            mult: c(Role::Mult),
            spot_new: c(Role::SpotNew),
            spot_worked: c(Role::SpotWorked),
            cursor: c(Role::Cursor),
            banner: bad,
            banner_on: ink_on(bad),
            bar: c(Role::Bar),
            title: roles::title_of(pane, accent),
            call: c(Role::Call),
            band: c(Role::Band),
            freq: c(Role::Freq),
            mode: c(Role::Mode),
        }
    }

    fn palette(&self) -> Palette {
        Palette {
            background: self.get(Role::Pane),
            text: self.get(Role::Text),
            primary: self.get(Role::Accent),
            success: self.get(Role::Good),
            warning: self.get(Role::Warn),
            danger: self.get(Role::Bad),
        }
    }

    /// The theme this describes, under `name`, with its roles registered.
    pub fn theme_named(&self, name: String) -> Theme {
        roles::register(name.clone(), self.roles());
        Theme::custom(name, self.palette())
    }

    /// Places where this theme would be hard to read, in plain words.
    /// Empty when there are none.
    pub fn warnings(&self) -> Vec<String> {
        let mut out = vec![];
        let mut reads = |ink: Role, ground: Role, min: f32| {
            let ratio = contrast(self.get(ink), self.get(ground));
            if ratio < min {
                out.push(format!(
                    "{} on {}: contrast {ratio:.1}, aim for {min:.1}",
                    ink.label(),
                    ground.label().to_lowercase()
                ));
            }
        };
        for ground in [Role::Pane, Role::Field, Role::Raised] {
            reads(Role::Text, ground, 4.5);
        }
        reads(Role::Text, Role::Selection, 4.5);
        reads(Role::Muted, Role::Pane, 3.0);
        reads(Role::Faint, Role::Pane, 2.0);
        reads(Role::Accent, Role::Pane, 2.0);
        reads(Role::Accent, Role::Field, 2.0);
        for ink in [Role::Mult, Role::SpotNew] {
            reads(ink, Role::Pane, 3.0);
        }
        reads(Role::Cursor, Role::Pane, 2.0);
        reads(Role::Text, Role::Bar, 4.5);
        reads(Role::Call, Role::Pane, 4.5);
        reads(Role::Call, Role::Selection, 3.0);
        for ink in [Role::Band, Role::Freq, Role::Mode] {
            reads(ink, Role::Pane, 3.0);
        }
        reads(Role::SpotWorked, Role::Pane, 1.5);
        if contrast(self.get(Role::Frame), self.get(Role::Pane)) < 1.05 {
            out.push("Workspace and panes are nearly the same colour".to_owned());
        }
        if contrast(self.get(Role::Pane), self.get(Role::Border)) < 1.15 {
            out.push("Borders can barely be seen on panes".to_owned());
        }
        if super::apart(self.get(Role::Mult), self.get(Role::Bad)) < 0.15 {
            out.push("Multiplier and DUPE are nearly the same colour".to_owned());
        }
        out
    }

    /// The theme file for this spec.
    pub fn to_toml(&self) -> String {
        let mut out = String::from("# A clogger theme. Colours are \"#rrggbb\".\n");
        out.push_str(&format!("name = {}\n", toml::Value::String(self.name.clone())));
        let mut group = "";
        for role in Role::ALL {
            if role.group() != group {
                group = role.group();
                out.push_str(&format!("\n# {group}\n"));
            }
            out.push_str(&format!(
                "{} = \"{}\"  # {}\n",
                role.key(),
                to_hex(self.get(role)),
                role.label()
            ));
        }
        if !self.kept.is_empty() {
            out.push_str("\n# Used by slogger only; kept so the file still works there.\n");
            for (key, value) in &self.kept {
                out.push_str(&format!("{key} = {value}\n"));
            }
        }
        out
    }

    /// Reads a theme file's table. `field` and `text` are required; any
    /// other role left out is derived from the ones given. Returns the
    /// spec with a note for each entry that could not be used, or the
    /// reason there is no spec at all.
    pub fn from_table(table: &toml::Table, stem: &str) -> Result<(Spec, Vec<String>), String> {
        let mut notes = vec![];
        let color = |key: &str| -> Option<Result<Color, String>> {
            let value = table.get(key)?;
            Some(
                value
                    .as_str()
                    .and_then(parse_hex)
                    .map(Color::from)
                    .ok_or_else(|| format!("{key} = {value} is not a colour")),
            )
        };
        let required = |role: Role| match color(role.key()) {
            Some(Ok(c)) => Ok(c),
            Some(Err(e)) => Err(e),
            None => Err(format!("{} is missing", role.key())),
        };
        let field = required(Role::Field)?;
        let text = required(Role::Text)?;
        let given = |key: &str| color(key).and_then(Result::ok);
        let pane = given("pane").unwrap_or(field);

        // What the file leaves out is blended from what it gives, the
        // way a plain palette file is filled in.
        let own = super::default_theme().palette();
        let base = Roles::derive(&Theme::custom(
            String::new(),
            Palette {
                background: pane,
                text,
                primary: given("accent").unwrap_or(own.primary),
                success: given("good").unwrap_or(own.success),
                warning: given("warn").unwrap_or(own.warning),
                danger: given("bad").unwrap_or(own.danger),
            },
        ));
        let name = match table.get("name") {
            Some(toml::Value::String(name)) if !name.trim().is_empty() => name.trim().to_owned(),
            Some(other) => {
                notes.push(format!("name = {other} is not a name"));
                title_case(stem)
            }
            None => title_case(stem),
        };
        let mut spec = Spec::from_roles(name, &base);
        spec.set(Role::Text, text);
        for role in Role::ALL {
            match color(role.key()) {
                Some(Ok(c)) => spec.set(role, c),
                Some(Err(e)) => notes.push(e),
                None => {}
            }
        }
        // slogger has no raised surface; its hovered-row tone is the
        // nearest thing a file from there has.
        if table.get("raised").is_none()
            && let Some(hover) = given("hover")
        {
            spec.set(Role::Raised, hover);
        }
        // A slogger selection that sets its own text colour is a solid
        // bar the row inverts on. clogger tints the row under ordinary
        // text, so only the bar's hue is taken.
        if table.contains_key("selection_text")
            && let Some(bar) = given("selection")
        {
            spec.set(Role::Selection, mix(pane, bar, roles::SELECTION_TINT));
        }

        for (key, value) in table {
            if SLOGGER_ONLY.contains(&key.as_str()) {
                spec.kept.push((key.clone(), value.clone()));
            } else if key != "name" && !Role::ALL.iter().any(|role| role.key() == key) {
                notes.push(format!("{key} is not something a theme sets"));
            }
        }
        Ok((spec, notes))
    }

    /// Writes the theme file: over `existing` when editing one, otherwise
    /// to a new file in `dir` named after the theme.
    pub fn save(&self, dir: &Path, existing: Option<&Path>) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(dir)?;
        let path = match existing {
            Some(path) => path.to_owned(),
            None => {
                let slug = slug(&self.name);
                let mut path = dir.join(format!("{slug}.toml"));
                let mut n = 2;
                while path.exists()
                    || dir.join(&slug).is_dir()
                    || dir.join(&slug).with_extension("yaml").exists()
                {
                    path = dir.join(format!("{slug}-{n}.toml"));
                    n += 1;
                    if n > 99 {
                        break;
                    }
                }
                path
            }
        };
        std::fs::write(&path, self.to_toml())?;
        Ok(path)
    }
}

/// Whether a TOML table is a full theme file rather than a plain
/// palette. slogger tells them apart by the same key.
pub fn is_spec(table: &toml::Table) -> bool {
    table.contains_key(Role::Field.key())
}

/// `My Theme!` to `my-theme`.
fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-');
    if out.is_empty() { "theme".to_owned() } else { out.to_owned() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(src: &str) -> toml::Table {
        src.parse().expect("test TOML")
    }

    fn hex(c: Color) -> String {
        to_hex(c)
    }

    #[test]
    fn a_theme_survives_being_written_and_read_back() {
        for theme in [Theme::Dark, Theme::SolarizedLight, Theme::Nord] {
            let mut spec = Spec::from_theme(&theme);
            spec.name = "Round Trip".to_owned();
            let (read, notes) = Spec::from_table(&table(&spec.to_toml()), "ignored").unwrap();
            assert!(notes.is_empty(), "{notes:?}");
            assert_eq!(read.name, "Round Trip");
            for role in Role::ALL {
                assert_eq!(hex(read.get(role)), hex(spec.get(role)), "{theme}: {}", role.key());
            }
        }
    }

    /// A copy of a theme must look like the theme: every colour the
    /// editor can set starts as the original's.
    #[test]
    fn a_copy_starts_with_the_originals_colours() {
        let original = roles::of(&Theme::TokyoNight);
        let copy = Spec::from_theme(&Theme::TokyoNight).roles();
        assert_eq!(copy.pane, original.pane);
        assert_eq!(copy.frame, original.frame);
        assert_eq!(copy.field, original.field);
        assert_eq!(copy.muted, original.muted);
        assert_eq!(copy.mult, original.mult);
        assert_eq!(copy.selection, original.selection);
    }

    #[test]
    fn a_file_needs_a_field_and_text_and_fills_in_the_rest() {
        assert!(Spec::from_table(&table("field = \"#101010\""), "x").is_err());
        assert!(Spec::from_table(&table("field = \"nope\"\ntext = \"#ffffff\""), "x").is_err());

        let (spec, notes) =
            Spec::from_table(&table("field = \"#101010\"\ntext = \"#f0f0f0\""), "bare-bones")
                .unwrap();
        assert!(notes.is_empty());
        assert_eq!(spec.name, "Bare Bones");
        assert_eq!(hex(spec.get(Role::Field)), "#101010");
        assert_eq!(hex(spec.get(Role::Pane)), "#101010");
        assert!(spec.warnings().iter().all(|w| !w.starts_with("Text on")), "{:?}", spec.warnings());
    }

    #[test]
    fn a_slogger_file_loads_and_keeps_what_only_slogger_uses() {
        let src = r##"
name = "From Slogger"
frame = "#303f9f"
pane = "#d5d9ee"
field = "#ffffff"
hover = "#e8eaf6"
border = "#7986cb"
text = "#212121"
muted = "#555a66"
bar = "#3f51b5"
bar_text = "#ffffff"
accent = "#3f51b5"
selection = "#ff4081"
selection_text = "#000000"
callsign = "#1a237e"
good = "#2e7d32"
warn = "#e65100"
bad = "#b00020"
border_width = 1.0
status_style = "cell"
striped_rows = false
mystery = "#000000"
"##;
        let (spec, notes) = Spec::from_table(&table(src), "x").unwrap();
        assert_eq!(notes, ["mystery is not something a theme sets"]);
        assert_eq!(hex(spec.get(Role::Frame)), "#303f9f");
        assert_eq!(hex(spec.get(Role::Raised)), "#e8eaf6");
        // The solid pink bar becomes a tint of the pane.
        assert_ne!(hex(spec.get(Role::Selection)), "#ff4081");
        assert!(contrast(spec.get(Role::Text), spec.get(Role::Selection)) > 7.0);

        let written = spec.to_toml();
        for kept in ["bar = \"#3f51b5\"", "callsign = \"#1a237e\"", "border_width = 1.0", "striped_rows = false"] {
            assert!(written.contains(kept), "{kept} was dropped:\n{written}");
        }
        assert!(!written.contains("mystery"));
    }

    #[test]
    fn hard_to_read_pairings_are_named() {
        let mut spec = Spec::from_theme(&Theme::Dark);
        assert!(spec.warnings().is_empty(), "{:?}", spec.warnings());
        spec.set(Role::Text, spec.get(Role::Pane));
        spec.set(Role::Mult, spec.get(Role::Bad));
        let warnings = spec.warnings();
        assert!(warnings.iter().any(|w| w.starts_with("Text on panes")));
        assert!(warnings.iter().any(|w| w.contains("Multiplier and DUPE")));
    }

    #[test]
    fn saving_picks_a_file_name_nothing_has() {
        let dir = std::env::temp_dir().join(format!("clogger-spec-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut spec = Spec::from_theme(&Theme::Dark);
        spec.name = "My Theme!".to_owned();
        let first = spec.save(&dir, None).unwrap();
        let second = spec.save(&dir, None).unwrap();
        let again = spec.save(&dir, Some(&first)).unwrap();
        assert!(first.ends_with("my-theme.toml"));
        assert!(second.ends_with("my-theme-2.toml"));
        assert_eq!(again, first);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(slug("  ***  "), "theme");
    }
}

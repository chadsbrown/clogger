# Plan: bring slogger's theme system to the clogger GUI

Status: **proposal, not started.** Written 2026-11-28 from a read of
slogger's theme commits (2026-11-15 to 2026-11-23, `1201bef` through
`9817bed`) and of clogger's GUI styling code. No port has been tried.
Section 12 lists the decisions to settle first.

## 1. Summary

slogger gained a full theme system in late November: about 150 new
themes, theme files the user can drop into a folder, a live theme
editor, and a tool that renders the app to PNG so themes can be judged
by eye. clogger's GUI offers only iced's built-in themes.

clogger is well placed to take this work. Both apps use iced 0.14, and
every colour in the clogger GUI already comes from one file,
`logger-gui/src/panes/style.rs`.

The work falls into three tiers:

1. **More themes and palette files.** Small. Mostly copying data and
   loaders, then pointing the picker and the saved-theme lookup at the
   new list.
2. **Colour roles and full theme files.** Medium, and the real work.
   slogger's themes set 24 named colours directly; clogger blends its
   colours from six. `style.rs` has to look roles up instead of
   blending, and the role list has to be redesigned for a contest
   logger.
3. **Editor and preview renderer.** Medium. Both port fairly directly
   once roles exist.

One design decision dominates the rest. slogger's own themes carry a
look, not only colours: solid title bars, filled status cells, flat
ground tones. clogger's visual refresh (`docs/gui-visual-design.md`,
merged 2026-11-14) deliberately went the other way. This plan
recommends **recolour only** first: clogger keeps its look and themes
supply colours. Bringing the look across is an optional later phase.

## 2. What slogger has

All paths are under `slogger/app-ui/src/app/`.

| Piece | Where | Lines | What it does |
|---|---|---|---|
| Scheme | `theme.rs` | — | A 12-colour description of a theme: background, surface, line, muted, text, accent, and six hues. Builds an iced `Theme` with a custom extended palette |
| Hues | `theme.rs` | — | The colours and options iced's theme has no room for (24 fields). Held in a global registry keyed by theme name, because style functions receive only the `Theme` |
| Designed themes | `theme.rs` `LOOKS` | 20 themes | Six families (Light, Warm, Cool, Grey, Dark, Blue) at three contrast levels, plus two for a dark shack. Every colour chosen by hand; contrast checked by tests |
| Two-colour themes | `theme.rs` `DUOS` | 15 themes | One colour for structure, one for the selection |
| Bundled palettes | `theme.rs` `BUNDLED` | 59 themes | 12-colour schemes from well-known editor and terminal themes |
| Community palettes | `theme/community.rs` | 61 themes | Palettes from the Omarchy community list, with a licence table in `docs/third-party-themes.md` |
| Palette files | `theme.rs` `load_from` and parsers | ~250 | Reads `~/.config/slogger/themes/`: `<name>.toml`, `<name>/colors.toml` (Omarchy layout), and Base16 `<name>.yaml`. Reports files it could not use |
| Full theme files | `theme/spec.rs` | 690 | A TOML file of `role = "#rrggbb"` lines for all 24 roles, plus border width, status style and zebra rows. Reads, writes, and warns about unreadable combinations |
| Editor | `editor.rs` | 504 | A panel docked beside the live app. Edits a named copy of any theme with hex boxes and hue/saturation/lightness sliders, then saves a theme file. Shipped themes are never changed |
| Preview renderer | `preview.rs` | 352 | An ignored test that draws the app with sample data to PNG files, using `iced_test`. Chooses themes and views by environment variable |
| Picker | `modals/theme.rs` | 204 | Tiles grouped by source, three to a row |
| Default | `theme.rs` | — | Starts in a chosen theme ("Fog & Blue") when none is saved |

slogger also has a UI scale setting. clogger already has one
(`font_scale` in `mdi/persistence.rs`), so that part is not needed.

### The 24 roles in a slogger theme file

| Group | Roles |
|---|---|
| Grounds | `frame`, `pane`, `field`, `hover`, `border` |
| Text | `text`, `muted` |
| Structure | `bar`, `bar_text`, `button`, `button_text`, `control`, `accent`, `active_radio`, `active_radio_text` |
| Selection | `selection`, `selection_text` |
| Data | `callsign`, `frequency`, `band`, `mode` |
| Status | `good`, `warn`, `bad` |

## 3. Where clogger is today

Verified in code.

- **Same toolkit.** `logger-gui` uses iced 0.14, as slogger does.
- **One choke point.** `panes/style.rs` (480 lines) has about 40
  functions that turn a `Theme` into colours: surfaces, text shades,
  borders, accent, status colours, and contest meanings (mult, new
  spot, worked spot, rig cursor). Everything is blended from the
  theme's extended palette, with contrast enforced by
  `ensure_contrast`.
- **Few leaks.** Outside `style.rs` there are seven direct palette or
  literal-colour references, in `main.rs`, `modals/theme.rs`,
  `panes/bandmap.rs`, `panes/scp.rs` and `panes/widgets.rs`.
- **Picker.** `modals/theme.rs` lists `Theme::ALL`, iced's built-ins,
  as preview tiles.
- **Persistence.** The chosen theme's name is saved in
  `gui-layout.json` and looked up in `Theme::ALL` at startup
  (`resolve_saved_theme` in `main.rs`). An unknown name falls back to
  `Theme::Dark`.
- **Design rules.** `docs/gui-visual-design.md` fixes how colour is
  used: neutral chrome, accent only where it changes what the operator
  does, fixed meanings for status colours, four surface levels
  separated by shadow, soft badges except for alerts.
- **A contrast test** checks accent and muted text against every
  built-in theme.
- **Demo mode.** Run with no `--config`, the GUI starts a demo session
  with sample spots. The preview renderer can reuse it.
- **The TUI has its own theme system** (`logger-tui/src/theme.rs`): 16
  built-in themes built from a small palette, about 40 semantic roles,
  and a `theme_file` overlay set in `config.toml`. It shares nothing
  with the GUI.

## 4. The design decision: colours, or colours and look

slogger's designed themes assume slogger's visual language. Their
`bar` role expects a solid title bar; `good`/`warn`/`bad` expect filled
cells; `edge` sets border width; grounds are three flat tones with no
shadows.

clogger's refresh chose the opposite on each point, and wrote the
reasons down two weeks ago.

| | Recolour only | Colours and look |
|---|---|---|
| What changes | Themes supply colours; widgets stay as they are | Widgets gain options: bar fill, status style, border width, zebra |
| Work | Tiers 1 and 2 | Adds a pass through `widgets.rs` and every pane |
| Design rules | Unchanged | Reopened; the doc needs rewriting |
| Result | slogger's families look like clogger in those colours | slogger's families look as they do in slogger |

**Recommendation: recolour only, first.** It delivers the themes, the
files and the editor, and leaves the look question open. Phase 7
covers the look if it is wanted afterwards. Roles that only make sense
with slogger's look (`bar`, `bar_text`, `button`, `button_text`,
`control`) are read from files and kept, but unused until then.

## 5. Design

### 5.1 Layers

```
palette (6 to 12 colours)        files, bundled tables, iced built-ins
        │  derive by blending, with contrast guarantees
        ▼
roles (every colour the GUI uses) designed themes and full theme
        │                         files set these directly
        ▼
style.rs accessors                unchanged signatures
        ▼
panes and widgets                 unchanged
```

The key property: **`style.rs` keeps its function signatures.** Panes
and widgets do not change. Each accessor becomes a lookup of the
current theme's roles in place of a blend.

### 5.2 Roles for clogger

The role list is the core design work. Proposed rules:

- **Keep slogger's keys where the meaning is the same**, so a full
  theme file written in slogger loads in clogger.
- **Add clogger's contest meanings as extra roles**, each with a
  default derived from the core roles, so a file that omits them still
  works.
- **Ignore keys the app does not know, with a note**, as slogger's
  loader already does.

Mapping from today's accessors:

| clogger accessor | Role key | Default when a file omits it |
|---|---|---|
| `surface_canvas` | `frame` | Blend, as today |
| `surface_pane` | `pane` | Palette background |
| `surface_raised` | `raised` (new) | `hover`, else blend |
| `surface_sunken` | `field` | Blend, as today |
| `row_stripe` | `stripe` (new) | Blend |
| `border_color` | `border` | Blend |
| `text_color` | `text` | Palette text |
| `muted_color` | `muted` | Blend, held at 3:1 |
| `very_muted_color` | `faint` (new) | Blend, held at 2:1 |
| `accent_color`, `focused_border_color` | `accent` | Palette primary |
| `accent_text_color` | derived | `accent` nudged to 4.5:1 on `pane` |
| `accent_tint` | `selection` | Blend of `pane` and `accent` |
| `success_color` | `good` | Palette success |
| `warning_color` | `warn` | Palette warning |
| `danger_color` | `bad` | Palette danger |
| `mult_color` | `mult` (new) | `warn`, held at 3:1 |
| DUPE, TX, VOID badges | `alert` (new) | `bad` |
| `new_spot_color` | `spot_new` (new) | `good`, held at 3:1 |
| `worked_spot_color` | `spot_worked` (new) | `faint` |
| `cursor_color` | `cursor` (new) | `accent` |
| SO2R active radio card | `active_radio`, `active_radio_text` | `selection`, `text` |

Roles clogger reads but does not use yet (phase 7): `bar`, `bar_text`,
`button`, `button_text`, `control`, `selection_text`, `callsign`,
`frequency`, `band`, `mode`.

Decide in phase 0 whether `callsign` and `frequency` should colour
data in clogger. slogger colours them; clogger's rules currently keep
table text plain. It is a small change if wanted, but it is a look
change, not a recolour.

**Fixed meanings.** The design doc says operators learn that red means
DUPE and yellow means MULT, and that these must not move. A theme file
can now set `mult` to anything. Keep the rule for shipped themes,
enforce it with a test (section 9), and let the user's own files do as
they like.

### 5.3 Deriving roles

- **iced built-ins and palette-only themes:** roles are computed with
  today's formulas from `style.rs`. Existing users see no change. A
  test pins this (section 9).
- **Designed themes and full theme files:** roles are taken as
  written. Nothing is nudged, matching slogger's behaviour, except
  that `Spec::warnings` reports unreadable pairs and the editor shows
  them.
- **Contrast-derived roles** (`accent_text_color`, `danger_text_color`)
  stay derived in every case. They exist to guarantee readable text,
  and a theme cannot sensibly override that.

### 5.4 Where roles live

iced's `Theme` carries only a palette and a name, and style closures
receive only `&Theme`. slogger solves this with a global registry of
hues keyed by theme name. Take the same approach.

One caution: slogger's lookup formats the theme's name to a `String`
and takes a lock on every call. clogger calls style functions far more
often, for example once or more per row across a log pane of up to 512
rows. Before copying the mechanism, measure with the existing perf
pane. If it shows up, cache the current theme's roles and compare by
the custom theme's `Arc` pointer, which needs no allocation.

Shadows (`shadow_rest`, `shadow_focus`) stay computed from whether the
theme is light or dark. They are not roles.

### 5.5 Theme sources

| Source | Count | Notes |
|---|---|---|
| iced built-ins | 22 | As today; roles blended |
| Designed families | 20 | Colours need a pass for clogger's surfaces (section 5.6) |
| Two-colour themes | 15 | Same pass |
| Bundled palettes | 59 | Should work as they are |
| Community palettes | 61 | Should work as they are; licence notice must ship |
| User palette files | — | `~/.config/clogger/themes/` |
| User full theme files | — | Same folder; created by the editor |

**Names are identity.** The saved theme is stored by name, so names
must be unique and stable. slogger's rule carries over: shipped themes
claim their names first, and a user file that collides is shown with
"(custom)" appended. `resolve_saved_theme` changes from searching
`Theme::ALL` to searching the full list; an unknown saved name still
falls back to the default.

**Default theme.** Stays `Theme::Dark` unless phase 0 picks another.

### 5.6 Fitting slogger's designed themes to clogger

A `Look` in slogger names three grounds: `chrome` (window frame),
`pane`, and `field` (tables and entry fields). clogger has four
levels: canvas, pane, raised, sunken. The mapping is `frame` → canvas,
`pane` → pane, `field` → sunken, with raised derived.

Expect problems that only show up when looking:

- Light themes with a dark frame may fight clogger's shadows.
- A family's "High" contrast level relies on heavy borders
  (`edge`), which clogger does not draw.
- Themes that put the accent in the title bar will look plainer in
  clogger, where chrome is neutral.

This is why the preview renderer comes early (phase 2): render every
designed theme in clogger, look, and adjust the mapping or drop
themes that do not survive it.

### 5.7 Theme files

Port slogger's loaders and the `Spec` reader and writer.

- **Folder:** `~/.config/clogger/themes/`, beside `gui-layout.json`.
- **Formats:** palette TOML, Omarchy `colors.toml` folders, Base16
  YAML, and full theme TOML.
- **Problems are reported, not swallowed.** slogger returns a list of
  notes for files or keys it could not use. Show them in the picker
  and log them.
- **Read at startup and when the picker opens,** not per frame.
- A bad theme file must never stop clogger from starting. The TUI's
  `theme_file` fails startup on error; do not copy that here.

### 5.8 Picker

About 180 themes will not work as one flat grid.

- Group by source with headings, as slogger does.
- Add a search box and a light/dark filter. slogger has neither, and
  at this count clogger will want them.
- Tiles already preview each theme in its own colours; keep that, and
  build tiles lazily or cache them so opening the picker stays fast.
- Add the entry points for the editor: "Edit a copy", and for the
  user's own themes "Edit" and "Delete".

### 5.9 Editor

slogger docks the editor at the right of the window. clogger has a
floating-pane workspace, so **make the editor an ordinary workspace
pane**. It can be moved off whatever the operator wants to watch, and
it needs no new layout code. A modal would not work: it would cover
the app being previewed.

- Port `editor.rs` and adapt its messages to clogger's `Message` enum
  and `update` in `main.rs`.
- The editor always works on a named copy. Shipped themes are never
  modified.
- While editing, the app is drawn in the theme under edit; the editor
  pane itself is drawn in a fixed, readable theme (slogger uses iced's
  `themer` widget for this).
- Cancel restores the previous theme. Save writes a full theme file
  and selects it.
- Group colour rows under clogger's role groups, including the contest
  roles from section 5.2.
- Show `Spec::warnings` (unreadable pairs) live.
- **Canvas caches.** The bandmap is drawn on a cached canvas. Every
  slider movement changes the theme, so confirm the cache is cleared
  on theme change, or the bandmap will lag behind the rest of the app.

### 5.10 Preview renderer

Port `preview.rs` as an ignored test in `logger-gui`.

- Add `iced_test` as a dev-dependency.
- Build the app from the existing demo session so panes have
  realistic content: spots on the bandmap, QSOs in the log, a dupe and
  a mult showing, an SO2R card active.
- Environment variables choose the output folder, the themes, and
  which state to draw.
- Output PNGs to `target/theme-previews/`.

This is also the tool for checking the port itself: render before and
after and compare.

### 5.11 Sharing code with slogger

The colour data, file parsers, role spec, colour maths and contrast
checks do not depend on either app. Two ways to bring them in:

| | Copy into clogger | Shared crate |
|---|---|---|
| Start-up cost | None | Refactor slogger to use it too |
| Drift | Certain: two copies of 120 palettes and a licence table | None |
| Theme files | Compatible only by discipline | Compatible by construction |
| Role lists | Free to differ | Core shared, per-app extensions |

**Recommendation: a shared crate for the data layer** (palettes,
parsers, colour maths, the licence table), in its own repository like
`dxfeed` and `qsolog`. Keep roles, the registry, the editor and the
renderer per app until clogger's role list has settled, then consider
moving the spec too.

If the crate has its own colour type and an optional `iced` feature,
the TUI could later build themes from the same palettes
(section 5.12).

If that is more than is wanted now, copy first and extract later. The
plan's phases work either way; only phase 1 differs.

**Decided 2026-12-15: shared crate.** It exists as `theme-data`, a
sibling checkout at `../theme-data`
(https://github.com/chadsbrown/theme-data), and slogger's `master`
uses it. What it holds:

- `Scheme` (twelve colours), `BUNDLED` and `COMMUNITY`, with
  `bundled()` and `community()` yielding them as schemes.
- `theme_files`, `parse_palette` and `parse_base16`. The readers take
  an `Accents`: the accent and status colours a file gets when it names
  none, which is where clogger passes its own.
- `mix`, `contrast`, `luminance`, `legible`, `ink_on`, `dark`, and the
  hex and HSL conversions.
- `THIRD_PARTY_NOTICE`, the licence table of section 6.

It has its own colour type; its `iced` feature adds conversions to
iced 0.14's, and the maths accept either. Without the feature it pulls
in no UI toolkit, so the TUI can use it (section 5.12).

### 5.12 The TUI

Out of scope, with one note. The TUI builds its themes from a small
palette (`from_palette` in `logger-tui/src/theme.rs`). The 120 bundled
and community palettes could feed that function and give the TUI the
same choice of themes for little work, if the shared crate exists.
Listed as phase 8.

The GUI saves its theme in `gui-layout.json`; the TUI reads `theme`
and `theme_file` from `config.toml`. Leave both as they are. Whether
the GUI should also honour `config.toml` is an open question.

## 6. Licences

- The community palettes come from individual repositories, almost all
  MIT, at least one CC-BY-4.0. slogger keeps the table in
  `docs/third-party-themes.md`. It must ship with clogger, and with
  any binary release.
- Check the origin and licence of the 59 bundled palettes before
  copying them; the slogger notice file covers only the community set.
- clogger already carries font licences under
  `logger-gui/assets/fonts/`, so there is a precedent for where
  notices go.

## 7. Other considerations

- **No visual change for existing users** unless they pick a new
  theme. This is a hard requirement of phases 1 to 3 and is tested.
- **Fonts.** slogger uses the system monospace font; clogger bundles
  Inter and JetBrains Mono. Nothing to port, and the renderer must
  load clogger's fonts or the previews will be wrong.
- **Remaining colour leaks.** The seven direct palette or literal
  references outside `style.rs` must go through roles, or those spots
  will ignore designed themes and theme files.
- **Badges and tones.** `widgets::Tone` reads palette pairs for badge
  fills and their text. Roles must supply both the fill and readable
  text on it; slogger's `ink_on` does this.
- **Error banner.** `error_banner_pair` uses the palette's strong
  danger pair. Give it a role or keep it derived from `bad`.
- **Theme count and quality.** Not all 180 themes will look good in
  clogger. Run the contrast tests over every shipped theme and either
  fix or drop the ones that fail; do not ship themes nobody has looked
  at.
- **Startup time.** Building 180 themes and registering their roles at
  startup is cheap, but reading a large themes folder is file I/O
  before first paint. Measure; load user files after first paint if
  needed.
- **Docs.** `docs/gui-visual-design.md` section 4 says all neutrals
  are blends of the theme's colours. That stops being true for
  designed themes and must be updated. `docs/configuration.md` needs a
  GUI themes section; today it documents only the TUI's.

## 8. Risks

| Risk | Mitigation |
|---|---|
| The role list is wrong and theme files written early break later | Version the full theme file format; treat unknown and missing keys gently |
| slogger's designed themes look poor in clogger's layout | Render early (phase 2); adjust or drop |
| Per-call registry lookups slow rendering | Measure with the perf pane; cache by pointer |
| The look question reopens the design rules mid-port | Decide in phase 0; keep phase 7 separate |
| Two copies of the theme data drift | Shared crate (section 5.11) |
| A theme file makes the app unreadable | `Spec::warnings`; the editor's own pane stays in a fixed theme; a bad file never blocks startup |
| Saved theme name stops resolving after a rename | Shipped names are stable; fall back to the default and say so |

## 9. Testing

- **No-change test for built-ins.** Before phase 3, record the output
  of every `style.rs` accessor for every iced built-in. After, assert
  the values are identical.
- **Contrast across every shipped theme.** Extend the existing test
  from the built-ins to the full list, and from two checks to every
  text-on-ground pair the GUI draws: text, muted and faint on pane,
  raised and field; accent and alert text on pane; mult and spot
  colours on the bandmap ground; badge text on each badge fill.
- **Fixed meanings.** For shipped themes, assert `alert` is closer to
  `bad` than to `warn` or `good`, and `mult` is not confusable with
  `alert`.
- **Loader tests.** Port slogger's: each file format, name collisions,
  bad files reported, a partial file filled with defaults.
- **Spec round trip.** Port slogger's: a copy of any theme looks the
  same and survives being written and read back.
- **Name stability.** A test listing shipped theme names, so a rename
  is a deliberate change.
- **Rendered previews.** Not a pass/fail test. Render every shipped
  theme once per phase and look at them.
- **Manual pass.** Change theme with every pane open, including the
  bandmap, modals, and an error banner showing.

## 10. Phases

Sizes are relative to each other, not calendar estimates.

| # | Phase | Size | Delivers |
|---|---|---|---|
| 0 | Decisions | Small | Answers to section 12; licence check on bundled palettes |
| 1 | Theme catalogue and palette files | Small | Scheme type, bundled and community tables, file loaders, grouped picker with search, saved-theme lookup, licence notice |
| 2 | Preview renderer | Small | PNG renders of any theme from the demo session; a baseline set of the current look |
| 3 | Roles | Medium | Role registry, `style.rs` reading roles, contest roles, remaining leaks closed, designed and two-colour themes fitted, contrast tests over every theme |
| 4 | Full theme files | Small to medium | `Spec` read and write for clogger's roles, warnings, format version |
| 5 | Editor | Medium | Editor pane, copy, save, delete, live preview, picker entry points |
| 6 | Docs | Small | Themes section in `configuration.md`, updated design doc, a short guide to writing a theme file |
| 7 | Look options (optional) | Medium | Bar fill, status style, border width, zebra, data colours; design doc rewritten |
| 8 | TUI palettes (optional) | Small | Bundled palettes offered as TUI themes |

**Useful stopping points**

- After phase 1: about 120 more themes and palette files. This is most
  of the visible benefit for the least work.
- After phase 3: slogger's designed themes, properly fitted.
- After phase 5: full parity with slogger, less the look.

**Ordering notes**

- The renderer comes second on purpose. Every later phase is easier to
  check with it, and it gives a before-and-after record.
- Phase 4 could be skipped if the editor is not wanted; without the
  editor, few people will write a 30-key file by hand.
- If the shared crate is chosen, phase 1 starts by extracting it from
  slogger, which adds a small amount of work in that repository.

## 11. Files affected

| Area | Change |
|---|---|
| `logger-gui/src/theme/` (new) | Scheme, roles, registry, catalogue, loaders, spec |
| `logger-gui/src/panes/style.rs` | Accessors read roles; blending formulas move to the derivation step |
| `logger-gui/src/panes/widgets.rs` | `Tone` reads roles |
| `logger-gui/src/panes/bandmap.rs`, `panes/scp.rs`, `main.rs` | Remove direct palette and literal colour use |
| `logger-gui/src/modals/theme.rs` | Grouped picker, search, editor entry points, loader notes |
| `logger-gui/src/panes/theme_editor.rs` (new) | Editor pane |
| `logger-gui/src/main.rs` | Theme list in state, editor messages, saved-theme lookup |
| `logger-gui/src/mdi/persistence.rs` | Comment and lookup only; the saved format does not change |
| `logger-gui/src/preview.rs` (new) | Renderer |
| `logger-gui/Cargo.toml` | `iced_test` dev-dependency; the shared crate if chosen |
| `docs/` | `third-party-themes.md`, `configuration.md`, `gui-visual-design.md` |
| slogger, if the shared crate is chosen | Use the crate for palettes and parsers |

## 12. Open questions

1. **Recolour only, or bring slogger's look too?** This plan
   recommends recolour only, with the look as optional phase 7.
2. ~~**Shared crate, or copy?**~~ Decided: a shared crate, `theme-data`
   (section 5.11).
3. **Should callsigns and frequencies get their own colours** in
   clogger, as they do in slogger?
4. **Which themes ship?** All 180, or a curated set with the rest
   available as files?
5. **Does the default theme change** from `Theme::Dark`?
6. **Should theme files be interchangeable with slogger's** in both
   directions, or is loading slogger's files in clogger enough?
7. **Is the editor wanted,** or are themes and files enough? It is the
   largest single piece after roles.
8. **Should the GUI honour `theme` in `config.toml`,** as the TUI does,
   or keep its choice only in `gui-layout.json`?
9. **Is the TUI to get the bundled palettes** (phase 8)?

## 13. Starting notes for the clogger work (written 2026-12-15)

Written at the end of the slogger session that extracted the crate,
for whoever picks this plan up in clogger. Nothing in clogger's code
has changed yet: phase 1 has not started.

### Progress

**2026-12-15, branch `gui-theme-system`: phases 1 to 6 done**, less the
items under "Left to do".

- `logger-gui/src/theme.rs`: the catalogue. Sources are the user's
  files, the designed families and two-colour themes, iced's
  built-ins, the collection and the community palettes.
- `theme/roles.rs`: `Roles`, 28 colours. `Roles::derive` holds the
  formulas `style.rs` used to; `style.rs` now only hands roles out. A
  theme finds its roles by `roles::of`, which derives them for a
  built-in and looks a custom theme's up by name. The last answer is
  cached and compared by pointer, as section 5.4 asks.
- `theme/spec.rs`: the full theme file, 18 keys. Fewer than section
  5.2 proposed: the text on a solid fill is always black or white by
  contrast, and `alert` and `active_radio` were not split out from
  `bad` and `selection`, since clogger draws them the same.
- `theme_editor.rs`: the editor, docked at the right as in slogger.
- `preview.rs`: `cargo test -p logger-gui render_theme_previews --
  --ignored`, with `CLOGGER_PREVIEW_THEMES` and `CLOGGER_PREVIEW_VIEWS`
  (`main`, `picker`, `editor`).
- `testdata/builtin-colours.txt` records every colour of every
  built-in theme from before roles existed; a test holds them there.
- Palettes whose yellow is all but their red get their orange, or
  clogger's yellow, as the MULT colour, so DUPE and MULT stay apart.
- `ensure_contrast` now tries the other of black and white when the
  first cannot reach the target (mid-grey panes).

**theme-data** (merged to its `master` as `c46e21f`, and clogger's
lock file points at it):

- `Look`, `LOOKS` and `DUOS` moved in as public data, copied from
  slogger. slogger still has its own copies and should switch to the
  crate's.
- `THIRD-PARTY-THEMES.md` gained a "Collection" section: the source
  and author of each of the 59 bundled palettes.

**Fonts dialog** (done after the above, same branch): `fonts.rs` and
`modals/fonts.rs`, after slogger's. `style::FONT_UI` and `FONT_MONO`
are now iced's generic sans-serif and monospace, which `fonts::apply`
points at the shipped or chosen family; no view changed. clogger keeps
its own font files (it uses Inter Medium and SemiBold, which
theme-data's `fonts` feature does not carry), so that feature stays
off. The choice is saved as `font_text` and `font_data` in
`gui-layout.json`. The status bar button is lettered "Aa" because the
Lucide subset has no glyph for it.

**Depth** (branch `theme-depth-prototype`, after the above). Most
palettes looked flat in clogger: surfaces a few percent apart, one
text colour for all data, the accent only ever a one-pixel line. Three
changes, tried as renders first and then built:

- Roles gained `bar`, `title`, `call`, `band`, `freq` and `mode`. The
  theme file gained `toolbar`, and `callsign`, `band`, `frequency` and
  `mode` (slogger's keys, which clogger used to carry unread).
- `roles::data_colors` picks the data hues: a palette's cyan, magenta,
  accent and orange first, then hues made to match the accent. Any
  within 28 degrees of DUPE, MULT, a new spot or one already chosen is
  passed over.
- Collection and community palettes use their own surface, line and
  dim-text shades (`theme::theme_of`), stepped back towards clogger's
  blends when text would not read on them.
- The focused pane's title bar is filled with the accent; the others
  are a band; the toolbar and status bar lean to the accent; the
  selection tint went from 10% to 22%.
- The built-in themes changed too, on purpose.
  `testdata/builtin-colours.txt` was recorded again and the test is now
  `built_in_themes_draw_as_recorded`.
- The preview renderer logs twelve demo QSOs so tables have rows.

**Structure** (branch `theme-structure`, after the above). slogger
looked better than clogger in every theme because its look has more
structure for the colours to hang on. Three pieces of that, tried as
renders and then built:

- Tables and the bandmap sit in wells (`widgets::well`) on the field
  colour. The `stripe` role is now a shade of the field, not the pane.
- Every title bar is filled. The `title` role is the accent softened
  55% towards the pane; the focused pane keeps the full accent.
- Every badge is solid.

**Lifted panes** (branch `theme-panes`). Panes take the palette's
surface shade and the wells keep its background, as slogger's do
(`roles::lift`). Built-in themes and palettes only; designed themes
and theme files name their own grounds.

Not done: brighter and larger text; solid buttons; a tiled layout.

**Left to do**

- slogger reads `toolbar` as a key it does not know and says so in a
  note, as it already does for clogger's other keys.
- Data colours are not drawn in the terminal UI.

- Nobody has clicked through the picker or the editor in a live
  window. They were checked by tests and by rendered images.
- Measure with the perf pane (section 5.4). Not done.
- Look at all 35 designed themes in clogger and adjust the mapping in
  `theme::look_theme`. Eight were looked at.
- `docs/gui-visual-design.md` section 4 still says every neutral is a
  blend.
- Phases 7 (look options) and 8 (TUI palettes), both optional.

### State of things

- `theme-data` is published and slogger's `master` depends on it. The
  extraction step in the phase 1 ordering note is done.
- The crate is the data layer only. Roles, the registry, designed
  themes, the spec, the editor, the picker and the preview renderer
  are still slogger's own, in `../slogger/app-ui/src/app/theme.rs`
  and `theme/`. Read them as the worked example; sections 5.2 to 5.10
  still describe what clogger needs of its own.

### Taking the dependency

slogger's workspace `Cargo.toml` has:

```toml
theme-data = { git = "https://github.com/chadsbrown/theme-data", features = ["iced", "fonts"] }
```

- `iced` adds conversions to and from iced 0.14's `Color`. The GUI
  wants it; the TUI must leave it off.
- `fonts` compiles in four font files (see below). Leave it off unless
  the fonts are wanted.
- For work on both at once, slogger keeps a commented-out
  `[patch."https://github.com/chadsbrown/theme-data"]` pointing at
  `../theme-data`. Do not commit it switched on: CI builds `--locked`
  from the git source.
- The crate uses `toml` 0.8, as clogger does.

### How slogger wired it in

- Its own `Scheme` holds iced colours and has
  `impl From<theme_data::Scheme>`. Palettes come from
  `theme_data::bundled()` and `community()` and are converted.
- **Accents.** A palette file that names no accent or status colours
  gets them from the `Accents` passed to the reader. slogger passes
  the accents of its own default theme (`accents_of` and `fallback`
  in `theme.rs`); clogger should pass its own, so such a file looks
  like clogger in clogger.
- The colour maths are generic over the colour type, so they are
  called with iced colours directly: `mix(a, b, 0.3)`, `ink_on(fill)`.
- The licence table is `theme_data::THIRD_PARTY_NOTICE`. Section 6's
  check is done in the crate: a test there fails if a community
  palette has no row in the notice.

### Fonts (not in this plan; ask before doing)

After the extraction the crate gained two bundled fonts, Inter and
JetBrains Mono (both OFL), and slogger gained a Fonts dialog offering
those or any installed family. Whether clogger gets the same has not
been decided. If it does, `../slogger/app-ui/src/app/fonts.rs` is
small and nearly copyable:

- `theme_data::fonts` has `SANS`, `MONO`, `BUNDLED` (the font bytes),
  `LICENCES`, `Families::from_faces` and `resolve`.
- No view changes. The fonts are loaded into iced's global font
  system, then its generic sans-serif and monospace families are
  repointed (`set_sans_serif_family`, `set_monospace_family`), so
  `Font::DEFAULT` and `Font::MONOSPACE` mean the chosen families.
- To redraw text already on screen, slogger then loads an empty font:
  that is the one thing that bumps the font system's version. fontdb
  logs a warning for it, so slogger's log filter is
  `info,fontdb=error`.
- `iced_test`'s simulator replaces the default font with Fira Sans,
  so a preview renderer must name the text font explicitly.
- Checked on Linux and Windows: a change of font shows at once.
- Applies to the GUI only. A terminal chooses the TUI's font.

### Small decisions made in slogger, for consistency

- The bottom bar has plain **Theme** and **Font** buttons, with no
  label beside them and no theme name on the bar.
- slogger's bottom bar was changed to match clogger's: flush along the
  foot of the window, a hairline above, no frame.

### Working practice

- Work that touches both clogger and slogger goes on a branch of the
  same name in each repository; merging is left to the user.
- The theme-data repository is public. Keep personal details out of
  it.

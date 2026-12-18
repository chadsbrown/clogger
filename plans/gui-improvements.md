# GUI improvements: findings from a review

Status: **suggestions, not decided**. Each item needs discussion before
any work starts. Written 2026-12-18 from a read of all of `logger-gui`
(app shell, pane manager, every pane, dialogs, key handling) and of
rendered images. Nothing here was measured or tried in a running
window unless it says so.

One finding from the same review is already fixed and is not listed:
the layout file was rewritten on every pointer movement (branch
`layout-save-on-change`).

Theme and colour work is tracked in `gui-theme-system.md`, not here.

## 1. Defects

### 1.1 Keys reach the logger while a dialog is open

`update` swallows only Esc when a dialog is up (`main.rs`, the
`Message::Domain` arm). Every other key goes on to the reducer.

- With Help, Fonts or the theme picker open, F1 sends the CQ macro.
- With Help or Fonts open, typed letters land in the call field
  behind the dialog. (The picker's search box captures letters, not
  function keys.)

Suggestion: while a dialog is open, pass nothing to the reducer.
To decide: whether Esc should still abort CW that is already being
sent when a dialog is open. It probably should.

### 1.2 The first-run layout does not fit the first-run window

`App::new` lays the default panes out for about 1500×960. The default
window is 1280×820. CondX, DX Feed, Performance and SCP start partly
or wholly off-screen.

Suggestion: a default layout made for the default window, with the
less-used panes (Performance, CondX, Macros) hidden to begin with.
Ties in with presets in section 2.

### 1.3 Entry field widths assume the bundled data font

`entry.rs` sizes each box at 9.6 px per character, which is JetBrains
Mono at 15 px. The Fonts dialog now lets any installed font be the
data font. A wider one overflows the boxes; a proportional one makes
the widths meaningless.

Options: measure the chosen font's advance; or offer only monospaced
families for the data font; or both.

### 1.4 The error banner holds one message and never clears

`error_banner` is a single `Option<String>`.

- A second error overwrites the first.
- "RIG1: connection lost" stays after the rig reconnects, until
  dismissed by hand.
- There is no time on it.

Suggestion: a short list of current problems, each keyed by its
source (RIG1, KEYER, SO2R, LOG, SCOREBOARD, RTC). A source's entry is
removed when that source recovers. Persist errors (LOG) stay until
dismissed.

## 2. Layout

The largest remaining difference from slogger, and not one colour can
close. Panes float freely, so they overlap and leave dead space.
There is no snapping, no tiling and no way to reset.

Options, smallest first:

1. **Reset layout** command.
2. **Snapping** when a pane is dragged or resized: to the workspace
   edges and to neighbouring panes' edges.
3. **Preset layouts**: single radio, SO2R, small screen. Chosen from a
   menu; the current layout can be saved as the operator's own.
4. **Tiling**, as slogger has. iced has `pane_grid`. This replaces the
   pane manager and the saved layout format.

Suggestion: 1 to 3. They keep free placement and make a tidy layout
the easy result. Tiling is a rewrite of `mdi/` and should be its own
decision.

Also: panes are found by their title string
(`workspace.id_by_title`), which already needed a migration when
"Bandmap" became "Bandmap R1". A stable key per pane kind would be
safer.

## 3. Entry and log

- **Entry fields are keyboard-only.** They are drawn text, not
  inputs. A field cannot be clicked to move to it, and a callsign
  cannot be pasted. Clicking a field to focus it is a small change.
  Paste needs a decision on what it does to the exchange fields.
- **The log is read-only.** No editing, voiding or searching from the
  GUI. `gui-log-edit-and-sent-exchange.md` covers editing; it is
  marked not ready, and its account of the pane is out of date (it
  says 12 QSOs and no exchange columns; the pane now shows 512 rows
  with received and sent exchange).
- **The log shows the last 512 QSOs only.** Earlier ones cannot be
  scrolled to.
- **Bands outside 160 to 10 m show as "?"** (`log.rs`, `band_label`).

## 4. Bandmap

- **Clicks snap to any spot within 5 kHz, whatever the zoom**
  (`SNAP_HZ`). Zoomed fully in on 20 m the visible span is about
  7 kHz, so an empty frequency can hardly be clicked. The snap
  distance should be in pixels.
- **Outside the six contest bands it shows 20 m** without saying so
  (`pick_band`). WARC bands, 6 m and 60 m at least should be drawn,
  or the pane should say the rig is out of band.
- **The top frequency label is clipped** under the title bar. Seen in
  every rendered image.
- **Spot labels are backed with the pane colour**, though the map now
  sits in a well. Minor.
- **The whole map is redrawn each frame.** `draw` builds a new
  `Frame` every time and uses no `canvas::Cache`. Worth measuring
  with the Performance pane before changing.
- **No information on hover**: spot age, spotter, exact frequency.

## 5. Discoverability

- **No tooltips anywhere.** The status bar has six icon-only buttons
  and the abbreviations KEY, DXF, SCRBD, RTC.
- **Connection state is colour alone**: green, red and grey dots. A
  shape or a letter as well would serve colour-blind operators.
- **The Macros pane leaves out F6, F10, F11 and Ctrl+Alt F6 to F12**,
  which exist in `Macros`. Nothing in it can be clicked to send.
- **Export asks for a typed path** and starts from the directory the
  program was run in. A file dialog (the `rfd` crate) would be safer.
- **Nothing is set from the GUI.** Macros, contest, category and
  hardware are config-file only. The Cabrillo error tells the
  operator to edit `config.toml`. A settings dialog is a large piece
  of work; a first step could be a read-only view of what is
  configured, with the file's path.
- **The window title is always "Clogger".** Callsign and contest
  would tell two instances apart.
- **Every badge is now solid**, so DUPE and MULT stand out by colour
  only. Noted in `docs/gui-visual-design.md`; to be watched in use.

## 6. Code health

- **`main.rs` is 1,550 lines.** The thirteen panes are wired by hand
  in four places (a field each, the default layout, the lookup with
  its fallback, `body_for`), and the default positions are written
  out twice. One table of pane kinds would replace all four.
- **The help list is kept by hand** against `keys.rs` and
  `keyboard_subscription`, and has drifted before. Both could be
  built from one table of bindings.
- **Stale comments** after the theme work: the title-bar comment in
  `mdi/workspace.rs` (`pane_view`) and the background comment in
  `bandmap.rs` describe the old look.

## 7. Suggested order

1. Section 1: small, and 1.1 is a hazard on the air.
2. Reset, snapping and presets (section 2, options 1 to 3).
3. Tooltips; bandmap snap distance and clipped label.
4. Log editing, once its own plan is finished.
5. The rest as wanted.

## 8. Open questions

- Snapping and presets, or tiling?
- Should the data font be limited to monospaced families?
- Should Esc abort CW while a dialog is open?
- Is a settings dialog wanted at all, or is the config file the
  intended way?
- Which bands beyond 160 to 10 m matter for the bandmap and the log?

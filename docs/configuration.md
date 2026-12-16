# Configuration Reference

clogger reads **two** TOML files at startup:

- **`config.toml`** — the *stable* config: station identity, hardware,
  scoreboard endpoints, UI preferences. Rarely changes between
  contests.
- **`contest.toml`** — the *per-contest* config: contest id, sent
  exchange, database path, CW macros, Cabrillo category. Switch files
  when you switch contests.

Both files are passed on the command line. The GUI and TUI front-ends
accept the same flags:

```
logger-gui --config /path/to/config.toml --contest /path/to/contest.toml
logger-tui --config /path/to/config.toml --contest /path/to/contest.toml
```

Copy `config.example.toml` and `contest.example.toml` as starting
points — they include commented-out examples of every section.

---

## `config.toml` reference

### Station identity

| Field | Type | Default | Notes |
|---|---|---|---|
| `my_call` | string | required | Your callsign |
| `my_zone` | int | 0 | CQ zone |
| `rst_sent` | string | `"599"` | Default RST to seed the entry field |
| `my_name` | string | — | Used by CWT, MST, NAQP, NS Sprint |

### Database lookups

| Field | Type | Default | Notes |
|---|---|---|---|
| `scp_file` | path | — | SCP (Super Check Partial) database for callsign suggestions |
| `cty_file` | path | — | cty.dat (Big CTY format) — DXCC entity resolver. Required if any `geo.*` rule is used in your dxfeed filter; also improves mult scoring accuracy |

### UI

| Field | Type | Default | Notes |
|---|---|---|---|
| `theme` | string | `"default"` | Built-in theme name. See [Themes](#themes) |
| `theme_file` | path | — | TOML overlay on top of base theme |
| `cursor_style` | enum | `blinking_block` | Options: `blinking_block`, `steady_block`, `blinking_underline`, `steady_underline`, `blinking_bar`, `steady_bar` |
| `bandmap` | enum | `dual` | `dual` (R1 + R2 stacked), `r1`, `r2` |
| `show_passband_qrm` | bool | false | Show `QRM` badge in Run mode when a bandmap spot is within the focused radio's receive passband |
| `bandmap_skip_worked` | bool | false | Ctrl-↑/↓ (and Ctrl-Alt-↑/↓ for R2) skip already-worked stations |
| `bandmap_high_at_top` | bool | false | Reverse bandmap orientation (highest freq at top); Ctrl-↑/↓ follow visual direction |
| `esm_enabled` | bool | true | Enter-sends-message flow (see [Operating](operating.md)) |
| `block_dupes` | bool | false | Refuse to log/send via Enter when the entry call is a known dupe on current band/mode |

### Rigs

Use `[[rig]]` array-of-tables for one or two rigs (SO2R).

```toml
[[rig]]
radio_id = 1          # 1 or 2
model = "ic7300"      # riglib model id
port = "/dev/ttyUSB0"
baud_rate = 115200
cw_speed = 28         # optional, used by `<`/`>` macros
transceive = false    # enable Auto-Information / broadcast events
```

`transceive = true` makes clogger stop polling freq/mode and consume
the rig's broadcast events instead — avoids bus collisions that cause
front-panel lag on half-duplex radios. On Icom you must also enable
CI-V Transceive in the radio menu; on Yaesu/Kenwood/Elecraft riglib
sends the AI-enable command itself.

### Keyer

```toml
[keyer]
port = "/dev/ttyUSB1"
speed_wpm = 28
contest_spacing = true    # tight inter-character timing
cw_echo = true            # show characters as they send
sidetone = true           # let WinKeyer drive its speaker
```

### SO2R switch (OTRSP)

```toml
[so2r]
port = "/dev/ttyUSB3"
default_rx_mode = "stereo"   # mono | stereo | reverse_stereo
```

SO2R affects RX audio routing; TX routing follows whichever radio
the keyer is sending to. Toggle mono/stereo at runtime with the
backtick key (`` ` ``). See [Operating — SO2R](operating.md#so2r).

### DX feed

```toml
[[dxfeed.sources]]
host = "dxc.nc0d.com"
port = 7300
callsign = "N9UNX"

[dxfeed]
filter_file = "/path/to/filter.json"

[dxfeed.skimmer_quality]
# busted-call / corroboration tuning
```

The `filter_file` is a JSON document; the `[dxfeed.skimmer_quality]`
block is a set of TOML overrides. See **[DX feed tuning](dxfeed-tuning.md)**
for the full reference. Most of the nuance (how busted detection
works, unknown-policy, geo filters needing cty.dat) is documented
there.

### Propagation panel (CondX)

```toml
[condx]
enabled = true
refresh_interval_secs = 3600    # default; minimum 60
```

Pulls solar/band-conditions data from hamqsl.com hourly. Off by
default — an offline contest station shouldn't make unexpected HTTP
requests. Panel renders at the top of the left column when enabled.

### Scoreboard posting

```toml
[scoreboard]
interval_secs = 120

[[scoreboard.endpoints]]
url = "https://scoreboard.example.com/post"
password = "secret"
```

`[[scoreboard.endpoints]]` can repeat for multi-posting. Requires
`[category]` in `contest.toml` to generate a valid XML payload. Spec:
[contestonlinescore.com](https://blog.contestonlinescore.com/online-scoring-xml-specification/).

### Cabrillo metadata

```toml
[cabrillo]
club = "Yankee Clipper Contest Club"
operators = ["N9UNX"]
name = "Chad"
address = ["123 Main St", "Anytown ST 12345"]
email = "n9unx@example.com"
soapbox = ["Great conditions!", "First SO2R attempt"]
```

Used by Cabrillo export (export modal) and the online scoreboard.

---

## `contest.toml` reference

### Core

| Field | Type | Notes |
|---|---|---|
| `contest` | string | Contest id — see [Contests](contests.md) |
| `my_xchg` | string | Generic sent-exchange. Meaning depends on contest: CWT → membership number, NAQP → state, state QP → county or state |
| `db_path` | path | SQLite log file. **Per-contest per-run.** Without this, every restart is a fresh log |
| `call_history_file` | path | `.ch` file for exchange pre-population |

`my_xchg` appears in macros as `{MYXCHG}` (and also `{MYLOC}` for
compatibility with specs that use the `my_loc` field name).

### `[station]` typed passthrough

For contests whose scoring spec requires typed config beyond the
basic name / zone / xchg set — primarily state QSO parties. Every
key is fed verbatim to the scoring engine.

Example — in-state Florida QSO Party entry from Alachua county:

```toml
[station]
my_is_fl = true
my_county = "ALC"
```

Example — out-of-state New Mexico QSO Party entry, low power:

```toml
[station]
my_is_nm = false
my_loc = "NC"
my_power_class = "LOW"
```

Supported value types: bool, integer, string. Arrays, floats, and
datetimes are rejected at load. Per-contest required fields are
listed in [Contests](contests.md).

### `[macros]` — CW macros

F-key overrides. If a key isn't listed, the contest's default (or an
empty string) is used.

```toml
[macros]
f1 = "CQ TEST {MYCALL}"
f2 = ">{RST_SENT} {MYZONE}<"    # wrap in < > to slow down for exchange
f3 = "TU {MYCALL}"
f5 = "{CALL}"
f7 = "?"
f8 = "NR {MYZONE} {MYZONE}"
f9 = "QRL?"
ctrl_alt_f1 = "QRL?"
# ... ctrl_alt_f1 through ctrl_alt_f12 available
```

Placeholders and speed markers are documented in [Operating — CW macros](operating.md#cw-macros).

### `[category]` — Cabrillo class

Required when a scoreboard endpoint is configured; also used in
Cabrillo export.

```toml
[category]
power = "HIGH"           # LOW | HIGH | QRP
assisted = "ASSISTED"    # NON-ASSISTED | ASSISTED
transmitter = "ONE"      # UNLIMITED | TWO | ONE
operator = "SINGLE-OP"   # SINGLE-OP | MULTI-OP | CHECKLOG
bands = "ALL"            # ALL | 160M | 80M | 40M | 20M | 15M | 10M | 6M | 2M
mode = "CW"              # MIXED | CW | SSB | RTTY | DIGI
overlay = "N/A"          # N/A | CLASSIC | ROOKIE | TB-WIRES | YOUTH | NOVICE-TECH | YL
```

---

## Themes

The terminal UI and the GUI choose their themes separately.

### Terminal UI

clogger ships 16 built-in themes — names you can drop into `theme`:
`default`, `dracula`, `one-dark-pro`, `nord`, `catppuccin-mocha`,
`catppuccin-latte`, `gruvbox-dark`, `gruvbox-light`, `tokyo-night`,
`solarized-dark`, `solarized-light`, `monokai-pro`, `rose-pine`,
`kanagawa`, `everforest`, `cyberpunk`.

A custom `theme_file` is a TOML with per-role hex colors. It overlays
on top of the named base theme, so you only set the roles you want to
change. See the theme loader source for the role list; common ones
are `background`, `entry_border_focused`, `field_label`, `field_valid`,
`field_invalid`, `bandmap_mult`, `status_callsign_badge`.

### GUI

The GUI does not read `theme` or `theme_file`. Pick a theme with the
palette button on the status bar; the choice is saved by name in
`gui-layout.json`. The picker groups themes by where they come from,
and has a search box and a dark/light filter.

To add your own, put palette files in a `themes` folder beside
`gui-layout.json` (`~/.config/clogger/themes/` on Linux). They are read
at startup and each time the picker opens, and appear under "Your
themes". Three layouts are understood:

- **A TOML palette**, `my-theme.toml`. `background` and `foreground`
  are required. `accent` (or `blue`), `green`, `yellow` and `red` are
  used when present; otherwise the default theme's are used. An
  optional `name` overrides the name taken from the file name.

  ```toml
  name = "Shack Red"
  background = "#201010"
  foreground = "#f0e0e0"
  accent = "#ff4040"
  ```

- **An Omarchy theme folder**, `my-theme/colors.toml`, in the same
  format.
- **A Base16 scheme**, `my-theme.yaml`.

clogger uses a palette's background, text, accent and status colours,
its own surface, line and dim-text shades where text still reads on
them, and its spare hues (cyan, magenta, orange) for callsigns, bands
and frequencies. A hue that could be taken for DUPE, a multiplier or a
new spot is passed over, and a theme with no spare hue gets ones made
to match its accent.

#### Editing a theme

The picker's **Edit a copy** button opens the theme editor on a copy of
the theme in use. It docks at the right of the window, and the rest of
clogger stays live beside it, drawn in the colours being edited. Each
colour has a hex box and a swatch that opens hue, saturation and
lightness sliders. "Hard to read" lists any pairing with too little
contrast. **Save** writes a full theme file to the themes folder;
**Cancel** goes back to the theme you had.

A theme saved this way can be changed in place (**Edit**) or removed
(**Delete**, pressed twice) from the picker. The shipped themes are
never changed.

A full theme file is TOML with one `key = "#rrggbb"` line per colour.
Only `field` and `text` are required; anything left out is blended.

| Key | What it colours |
|---|---|
| `frame` | The workspace behind the panes |
| `toolbar` | The toolbar and the status bar |
| `pane` | Panes and dialogs |
| `raised` | Metric tiles and secondary buttons |
| `field` | Entry fields |
| `stripe` | Alternate table rows |
| `border` | Borders and dividers |
| `text`, `muted`, `faint` | Text, labels, and text meant to recede |
| `accent` | The focused pane's title bar, focus borders, accent bars, primary buttons |
| `selection` | The tint behind the newest QSO and the active radio |
| `good`, `warn`, `bad` | Status colours; `bad` is also DUPE and TX |
| `mult` | Multipliers |
| `spot_new`, `spot_worked` | Bandmap spots |
| `cursor` | The rig cursor on the bandmap |
| `callsign`, `band`, `frequency`, `mode` | Each kind of data, wherever it is shown |

The format is shared with slogger: a theme file saved by slogger's
editor loads here, and one saved here loads there. Each program keeps
the other's keys it has no use for.

A file that cannot be used is skipped, and the picker lists it with
the reason. A bad theme file never stops clogger from starting. If a
file has the same name as a shipped theme it is shown with "(custom)"
after its name.

The "Collection" and "Omarchy community" themes are palettes from other
projects; see [third-party-themes.md](third-party-themes.md).

---

### Fonts (GUI)

clogger ships its own fonts, Inter for text and JetBrains Mono for
calls, frequencies and numbers. The **Aa** button on the status bar
opens the Fonts dialog, where either can be swapped for a font
installed on the machine. A choice applies at once and is kept in
`gui-layout.json` (`font_text`, `font_data`).

Only fixed-width fonts are offered for data. Panes are sized for the
shipped fonts, so another may leave a column a little wide or narrow.
A saved font that is not installed (the layout file moved to another
machine, say) falls back to the shipped one.

The terminal UI draws in whatever font the terminal uses.

## CLI overrides

Every path-valued TOML field has a matching CLI flag that wins at load
time. Handy for one-off swaps (e.g. trying a different SCP file) without
editing the config.

| Flag | Overrides |
|---|---|
| `--db PATH` | `contest.toml` `db_path` |
| `--call-history PATH` | `contest.toml` `call_history_file` |
| `--scp PATH` | `config.toml` `scp_file` |
| `--cty PATH` | `config.toml` `cty_file` |
| `--debug` | — (enables debug-level logging to `clogger.log`) |

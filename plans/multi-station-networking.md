# Plan: multi-station networking

Status: **proposal, not started.** Written 2026-11-28 from a read of
`logger-core`, `logger-runtime`, the GUI/TUI effect dispatch, and the
`qsolog` crate. Nothing here has been prototyped. Section 13 lists the
questions that need an answer before work begins, and section 3 marks
which facts were checked in code and which are assumptions.

## 1. Summary

The goal is for several clogger stations at one contest site to share one
log, so that dupes, multipliers, score and serial numbers are consistent
across all of them. This is what multi-single, multi-two and multi-multi
entries need.

There is a second reason, which applies to single-operator entries too:
**a live backup of the log.** A second computer that holds a complete,
current copy means a catastrophic failure of the main computer does not
lose the contest. Some operators run N1MM+ networked for this reason
alone. Section 9.10 covers it.

A third use, added 2026-11-29: **a separate analysis and strategy
program** for multi-op stations, which joins the network to watch the
log and station status live without logging anything itself. It is not
part of clogger, but it changes a few decisions here, mainly that the
protocol becomes an interface other programs rely on. Section 9.11
covers it.

The architecture does not block this. The log is already an append-only
journal of operations, dupe and mult checks are derived from the log
through traits, and the entry state machine is local to a station and
does not need to cross the network.

The recommended design is **replicated logs**: every station keeps a full
copy of the log and its own journal, and stations exchange journal
operations with each other. A station keeps logging when the network is
down and catches up when it returns. There is no server whose failure
stops the contest.

Three things need real design work, in this order of risk:

1. **Identity and merge rules in qsolog.** QSO ids and op sequence
   numbers are local counters today. They must become station-scoped,
   and concurrent edits need a rule that makes every station converge.
2. **Serial numbers.** A single shared sequence needs coordination, and
   clogger reserves a serial at the first keystroke, synchronously.
3. **The replication layer.** Transport, catch-up after a drop, and the
   testing needed to trust it.

Everything else (status display, exports, operating aids) is ordinary
feature work on top.

## 2. Goals and non-goals

### Scenarios to support

| Scenario | What it needs |
|---|---|
| Multi-single (run station plus mult station) | Shared log, shared serials, band-change tracking |
| Multi-two | Shared log, per-transmitter id in Cabrillo, band-change tracking per transmitter |
| Multi-multi (one station per band) | Shared log, serial policy per contest rules |
| Any of the above with SO2R at one position | Already works locally; `radio_id` must stay distinct from station id |
| A station drops off the network mid-contest | Keeps logging alone, merges on return |
| A computer dies and is replaced | New machine restores the log from peers |
| Single operator with a backup computer | A second machine mirrors the log and can take over (section 9.10) |
| Multi-op with an analysis and strategy program | A read-only observer receives the log and station status live (section 9.11) |

### Goals

- Every station shows the same dupes, mults and score within about a
  second of a QSO being logged anywhere.
- No QSO is ever lost or duplicated by the network, including across
  crashes and partitions.
- A station is fully usable with the network down.
- The operator can see, at a glance, whether the last QSO is safely on
  another computer.
- If the main computer dies, logging can resume on another machine in
  about the time it takes to move the cables.
- Single-station use is unchanged: no new required config, no
  performance cost, existing log files open without manual steps.

### Non-goals

- **Remote user interface.** A thin client that drives another
  station's reducer is a different project. `AppEvent`, `Effect` and
  `AppState` do not derive `Serialize` and do not need to.
- **Interoperating with N1MM+, DXLog or Win-Test networks.**
- **Sharing one radio between computers.**
- **Internet-scale operation with untrusted peers.** Remote stations
  can work by running the same protocol over a VPN (section 6.3).
- **Rule enforcement by software lockout.** See section 9.2.
- **The analysis and strategy program itself.** This plan covers what
  clogger and the protocol must provide for one (section 9.11), not
  the program.

## 3. Current architecture, as it bears on this

Verified in code unless marked otherwise.

### 3.1 What helps

- **The log is an operation journal.** `qsolog::op::Op` has three
  variants, `Insert`, `Patch` and `Void`, wrapped in `StoredOp { seq,
  ts_ms, op }` and persisted through the `OpSink` trait. The SQLite
  sink writes one row per op to an `events` table, JSON-encoded inside a
  `StoredOpEnvelope` that already carries a `format_version`.
- **The store can replay ops.** `QsoStore::apply_replayed_op` exists for
  journal replay at startup. Applying a remote op is the same shape.
- **Dupes and mults are derived.** The reducer takes `&dyn DupeChecker`
  and `&dyn MultChecker`, both implemented by `LogAdapter` over the
  scorer. Remote QSOs that land in the store are picked up with no
  reducer change.
- **The scorer can rebuild.** `ContestScorer` has `on_inserted`
  (incremental) and `rebuild(records)` (full replay).
- **Log changes are already published.** `LogAdapter` pushes a
  `LogSnapshot` on a `watch` channel after every mutation. The
  scoreboard and RTC adapters consume it; a network sender can too.
- **Persistence is off the event loop.** `persist_task` owns the SQLite
  sink and takes ops over a channel.
- **Adapters already feed the event loop through one channel.**
  Rig, keyer, dxfeed and persistence all send `AppEvent`s on `app_tx`.
  A network task fits the same pattern.
- **Records carry `radio_id` and `operator_id`.**
- **There is a scripted headless runner** (`logger-cli`) with golden
  tests, a base for deterministic multi-station tests.

### 3.2 What limits us

| Limit | Where | Consequence |
|---|---|---|
| `QsoId = u64`, allocated from a local `next_qso_id` | `qsolog/src/types.rs`, `core/store.rs` | Two stations both create QSO 57 |
| `OpSeq = u64`, one local sequence, primary key of `events` | `qsolog/src/persist/schema.sql` | No way to say "station 2's op 40" |
| "Insertion order is canonical and never reorders" | `core/store.rs` header | Stations receive QSOs in different orders, so their logs differ |
| One undo stack and one redo stack for the whole store | `core/store.rs` | Undo would hit another station's QSO |
| `Patch` carries a precomputed inverse (`prev`) | `op.rs` | Two stations editing one QSO have no defined outcome |
| `serial_counter` is local, claimed synchronously in the reducer | `logger-core/src/entry/esm.rs` `claim_serial` | A shared sequence needs a round trip the reducer cannot make |
| Serial restart value comes from `max_sent_serial() + 1` over the local log | `bootstrap.rs` | Wrong if the local log is behind |
| `active_operator` is hardcoded to `1`; `OperatorId` is a number | `bootstrap.rs`, `state.rs` | Multi-op needs real operators per QSO |
| Cabrillo QSO lines end in a hardcoded transmitter id `0` | `cabrillo_export.rs` `format_qso_line` | Multi-two and multi-single logs need the real one |
| Scoreboard and RTC adapters post from whichever process runs them | `bootstrap.rs` | Every station would post the same score |
| Persistence is asynchronous: an op is in memory before it is on disk | `persist_task.rs` | A peer could hold an op its originator lost in a crash |

### 3.3 Things not yet checked

- Whether the scorer's result depends on the order QSOs are applied in.
  The claimed total is probably order-independent for most contests,
  but per-band mult attribution and any time-based dupe rule may not be.
- How long `scorer.rebuild` takes on a 10,000 to 20,000 QSO log.
- Undo and redo exist on `LogAdapter`, but no call sites were found in
  the GUI, TUI or CLI. They appear to be unused today.
- Whether clogger uses qsolog's snapshot table in practice.
- Contest rules on serial sequences per category (section 7.1).

## 4. What is shared and what stays local

| Data | Shared? | How |
|---|---|---|
| QSO log (inserts, edits, voids) | Yes | Replicated journal ops, durable |
| Score, dupes, mults | Derived | Each station computes from its copy of the log |
| Serial numbers | Yes | Allocator (section 7) |
| Station status: band, frequency, mode, run or S&P, operator, call in progress | Yes | Ephemeral broadcast, not journaled |
| Messages between stations | Yes, later | Ephemeral broadcast |
| Entry fields, ESM state, focus, keyer, SO2R routing | No | Local to the station |
| Bandmap spots | No by default | Each station runs its own dxfeed (section 9.5) |
| Macros, theme, window layout | No | Local config |
| Contest, category, exchange, scorer inputs | Must match | Checked at connect time (section 6.4) |
| Scoreboard and RTC posting | One station only | Config, with a guard (section 9.4) |

## 5. Log replication design

### 5.1 Topology: replicated peers, not a server

Every station holds the full log and exchanges ops with the others.

- **Why not a central server.** A contest cannot stop because one
  computer or one cable failed. With a server, every station would need
  an offline mode and a reconciliation path anyway, which is the hard
  part of the peer design, so the server buys nothing.
- **Why not a shared database file.** SQLite over a network share is
  unreliable under concurrent writers and gives no offline operation.
- **Cost of the peer design.** Operations from different stations must
  give the same result in any arrival order. Sections 5.3 to 5.6 are
  the rules that make that true.

Connections need not be a full mesh. Any station can forward any other
station's ops, so a station that can reach one peer gets everything.

### 5.2 Station identity

Each station gets a **station id**, a small integer set in config
(`1..=65535`, `0` reserved for logs written before networking).

- It must be unique in the group. The connect handshake rejects a
  second machine claiming an id already in use (section 6.4).
- Each install also generates a random **instance id** once and stores
  it in the log's `meta` table. Station id says who you are in the
  contest; instance id tells "station 2 restarted" apart from "a second
  machine misconfigured as station 2".
- Station id is distinct from `radio_id`, which stays the local radio
  (1 or 2) for SO2R.

### 5.3 QSO identity

Keep `QsoId` as a `u64`, and compose it:

```
bits 63..48   station id   (16 bits)
bits 47..0    local counter (48 bits)
```

- No type changes ripple through clogger, and the `events.qso_id`
  column keeps its type.
- Existing logs need no rewrite: their small ids read as station `0`.
- The originating station of any QSO is recoverable from its id, which
  the Cabrillo transmitter column needs (section 9.3).

The alternative is a UUID or ULID. It removes the need for configured
station ids to be unique, but changes a type used throughout clogger and
the database schema, and station ids are needed for other reasons.

### 5.4 Operation identity and the journal

Each op gets an **origin**: `(station id, origin sequence)`, where the
origin sequence is that station's own gapless counter.

- `StoredOp` gains `origin` and a `stamp` (section 5.6). Bump
  `OP_FORMAT_VERSION` to 2; version 1 rows decode with origin
  `(0, seq)`.
- The `events` table keeps `seq` as a local arrival counter and gains
  `origin_station` and `origin_seq` columns with a unique index. The
  unique index makes applying an op twice a no-op, which the protocol
  relies on.
- A station's replication state is a **version vector**: for each
  station, the highest origin sequence applied with no gaps. It can be
  rebuilt from the journal at startup and cached in `meta`.
- Catch-up is then one question per station: "send me station S's ops
  after N".

### 5.5 Log order

Arrival order differs between stations, so it cannot be canonical.
Define the order as `(ts_ms, QsoId)` ascending.

- `QsoStore` inserts into sorted position instead of appending. In
  steady state a new QSO almost always sorts last, so this is cheap.
- `LogAdapter::records_cache` and the scorer both assume append today.
  When a remote QSO sorts before the current tail:
  - the cache inserts in place;
  - the scorer applies it incrementally at once, so dupes are right
    immediately, and a full `rebuild` in canonical order is scheduled
    shortly after (debounced, and always before an export).
- Whether that rebuild is needed at all depends on the order-sensitivity
  check in section 3.3. If the scorer is order-independent, drop it.
- The log pane's QSO numbering becomes position in canonical order, so
  it can shift by one when a late QSO arrives. That is expected.

### 5.6 Merge rules

Every station must reach the same state from the same set of ops in any
order.

- **Insert.** Ids are unique by construction, so inserts never
  conflict.
- **Edit and void.** Last writer wins, per QSO, decided by a stamp.
  - The stamp is `(hybrid logical clock, station id)`. The hybrid clock
    is wall time, bumped past any stamp already seen, so a station with
    a slow clock cannot have its edits silently lose forever.
  - A replicated edit carries the **full record after the edit**, not
    only the changed fields. A record takes the incoming version only
    if its stamp is higher.
  - This converges, and it is simple. Its cost: if two stations edit
    different fields of the same QSO at the same moment, one edit is
    lost, on every station alike. That is rare, and the loser can be
    shown a notice (section 8.3).
  - Per-field stamps would keep both edits. Hold that as an upgrade;
    it is more state for a case that should almost never happen.
- **Edit that arrives before its insert.** Possible when ops are
  forwarded by a third station. Park the edit and apply it when the
  insert arrives.
- **`Patch.prev`.** The stored inverse is only meaningful at the
  originating station. Receivers ignore it.
- **Nothing is ever deleted.** A removed QSO is a voided QSO, as today.

### 5.7 Undo and redo

- The undo stack holds only ops that originated at this station.
  Applying a remote op never touches it.
- Undo produces an ordinary new op (a void, or an edit back to the
  earlier values) with a fresh stamp, and it replicates like any other.
- If another station has edited the QSO since, undo should refuse and
  say why, not overwrite their edit.
- Undo and redo appear unused by the front ends today, so this mostly
  constrains future work such as the planned log-edit pane
  (`plans/gui-log-edit-and-sent-exchange.md`).

### 5.8 Durability rule

**A station only sends ops that are on its own disk.**

Persistence is asynchronous, so without this rule a station could send
an op, crash before writing it, restart, and reuse the same id and
origin sequence for a different QSO. Two different QSOs would then
share an identity.

- The persist task reports the highest durable sequence; the network
  sender follows that watermark, not the in-memory journal.
- Cost: a remote station sees a QSO one disk flush later. That is
  milliseconds.

### 5.9 Restore from peers

At connect, peers tell a station how far they have its own ops. If they
are ahead of its disk (replaced computer, restored backup, lost file),
the station pulls its own ops back and moves its counters past them
before logging anything new.

- This makes every station a live backup of every other.
- A station must not allocate new ids until it has either completed
  this check with one peer or the operator has confirmed it is starting
  alone. Otherwise a fresh machine reusing station id 2 collides with
  the old station 2's QSOs.

### 5.10 Snapshots

`StoreSnapshotV1` holds `next_qso_id` and `next_op_seq`. A version 2
adds the version vector and per-record stamps. If clogger does not use
snapshots in practice (section 3.3), defer this.

## 6. Network layer

### 6.1 Placement

A new crate, `logger-net`, depending on `qsolog` and `tokio`. It owns
connections and the protocol and knows nothing about the UI.
`logger-runtime` wires it in at bootstrap the way it wires the other
adapters. Keeping it separate lets the multi-station tests run without
a UI or hardware.

It is also the library a mirror (section 9.10) or an analysis program
(section 9.11) links against, so it must not depend on
`logger-runtime`, the rig or keyer adapters, or either front end. Its
public API and the wire format are interfaces other programs rely on,
and should be treated that way from the first version.

### 6.2 Transport

- TCP, one connection per pair of peers, length-prefixed frames.
- JSON payloads to start. qsolog already serializes ops as JSON, the
  message rate is a few per minute per station, and a readable wire
  format is worth more than compactness while this is being debugged.
- Application-level keepalive every few seconds, so a dead peer is
  noticed in seconds and not at the TCP timeout.
- Automatic reconnect with backoff.

### 6.3 Finding peers and trust

- **First version:** a static peer list in config (`host:port`).
- **Later:** discovery on the local network (mDNS or a UDP broadcast)
  so a station only needs the group name.
- **Trust:** a shared group secret, proved in the handshake, so a
  stray laptop on the club network cannot join by accident. This is
  protection against mistakes, not against an attacker.
- **Remote stations:** run the same protocol over WireGuard or a
  similar VPN. Do not build encryption into the protocol.
- Bind to a configured interface, not all interfaces, by default.

### 6.4 Handshake

On connect each side sends:

| Field | Purpose |
|---|---|
| Protocol version | Refuse or degrade on mismatch |
| clogger version | Shown in status; warn when stations differ |
| Group name and proof of the group secret | Keep unrelated stations apart |
| Role: station, mirror or observer | What the peer may do (section 9.11) |
| Capabilities | Optional message types the peer understands, so new ones can be added without a version bump |
| Station id, instance id, station name | Identity; detect duplicate station ids. An observer has no station id |
| Contest id and contest instance id | Refuse to merge different contests |
| Config fingerprint | Detect stations that would score differently |
| Version vector | Starts catch-up |
| Clock reading | Measure clock offset |

The **config fingerprint** is a hash over everything that changes
scoring or the sent exchange: callsign, category, zone and exchange,
the `[station]` scorer config, and hashes of the cty and call-history
files. A mismatch is a loud warning, not a refusal. Stations with
different cty files would show different mult counts while holding
identical logs, which is confusing to debug mid-contest.

A duplicate station id with a different instance id is a hard refusal
on the newer connection, with a clear message on both stations.

### 6.5 Messages

| Message | Durable? | Purpose |
|---|---|---|
| `Hello` | No | Handshake above |
| `Ops` | Yes | A batch of journal ops, in origin order per station |
| `Want` | No | "Send me station S's ops after N" |
| `Have` | No | Periodic version vector, so gaps are noticed without a reconnect |
| `Status` | No | Station status (section 8.1) |
| `SerialRequest` / `SerialGrant` / `SerialRelease` | No | Section 7 |
| `Chat` | No | Operator messages, later |
| `Advice` | No | Suggestions from an analysis program to one station or all, later (section 9.11) |
| `Ping` / `Pong` | No | Liveness and clock offset |

### 6.6 Catch-up

- On connect, each side compares version vectors and sends `Want` for
  whatever it lacks. The reply is `Ops` in batches.
- `Have` is exchanged every few seconds as well. This catches a gap
  left by any bug or dropped forward without waiting for a reconnect.
- A new station joining an hour into a contest pulls the whole log the
  same way. At contest sizes this is a few megabytes.
- Applying an op that is already present is a no-op (section 5.4), so
  the protocol never needs exactly-once delivery.

### 6.7 Integration with the event loop

- Remote ops go to `LogAdapter::apply_remote(ops)`, which updates the
  store, cache, scorer and contest-history index, queues the ops for
  the local journal, and publishes a `LogSnapshot`.
- `LogAdapter` is owned by the front end's session and mutated on the
  event loop. The network task therefore sends an `AppEvent` (for
  example `RemoteOps`) on `app_tx`, and the front end's dispatch
  applies it, the same way `LogInsert` effects are applied today in
  `logger-gui/src/bridge.rs` and `logger-tui/src/event_loop.rs`.
- After a remote op the reducer must recompute dupe and mult feedback
  for the call being entered and for the bandmap, since a partner may
  have just worked that station.
- Both front ends have their own effect dispatch. Move the shared part
  into `logger-runtime` first, so networking is implemented once.

### 6.8 Time

- QSO timestamps come from each station's own clock and go into the
  Cabrillo file, so clocks must be right regardless of networking.
- Measure offset against each peer with `Ping`/`Pong` and show a
  warning above about one second.
- Do not adjust timestamps automatically. Tell the operator.
- Merge decisions use the hybrid clock in section 5.6, so a skewed
  clock produces an odd log order, not lost edits.

## 7. Serial numbers

### 7.1 Policy depends on the contest and category

Some contests require one sequence for the whole entry; some allow or
require a separate sequence per band or per transmitter in multi-op
categories. **Check the current rules for each serial contest clogger
supports before choosing defaults.** The design supports three policies,
set per contest with a config override:

| Policy | Coordination needed |
|---|---|
| `shared` — one sequence for the entry | Yes, an allocator |
| `per_station` — each station has its own sequence | None |
| `per_band` — one sequence per band | Only if two stations can be on one band |

`per_station` and `per_band` (with one station per band) need no
network coordination at all: the local counter just becomes scoped.

### 7.2 Shared sequence

A gapless shared sequence cannot be produced without coordination, so
one station acts as **allocator**.

- The allocator is chosen by config, not elected. Automatic election
  can split under a partition and hand out the same numbers twice.
  Moving the role is a deliberate operator action.
- A station asks the allocator for the next serial and gets a grant.
  A wiped QSO releases its serial; the allocator reuses it only if it
  was the highest outstanding, matching today's F12 rollback rule
  (`docs/serial-numbers.md`).

**The reducer problem.** `claim_serial` assigns a serial synchronously
at the first keystroke in the call field (N1MM+ parity). A network
round trip cannot happen inside the reducer. Two ways out:

1. **Hold one serial in reserve (recommended).** Each station always
   holds one granted, unused serial. `claim_serial` takes it
   synchronously, exactly as now, and the station asks for a
   replacement in the background.
   - No change to reducer timing, ESM or macro expansion.
   - Cost: an idle station holds an old number. When it finally logs,
     its serial is lower than its neighbours' in time order. Serials
     out of time order are normal in networked multi-op logs, but
     confirm that sponsors of the supported contests accept it.
2. **Ask at claim time.** The reducer emits a request effect and the
   entry shows the serial as pending until the grant arrives.
   - Serials are handed out in time order.
   - Cost: every claim site and `{SERIAL}` macro expansion must handle
     "not granted yet", including holding CW that needs the number.
     This touches the most delicate part of the entry state machine.

**Allocator unreachable.** A station must still be able to log.

- It falls back to a reserved private range (for example, starting at
  station id × 10,000) and marks those QSOs.
- When the network returns, nothing is renumbered: the serial was
  already sent on the air and must be logged as sent.
- The status display shows "serials: offline range" so operators know.

**Startup.** The allocator's next serial is the highest sent serial in
the merged log plus one, also accounting for outstanding grants. It
must not hand out numbers until it has caught up with at least the
peers that are reachable.

**Duplicate serials.** If two QSOs end up with the same sent serial
(double allocator, bad fallback config), flag both in the log pane.
Detection is a simple scan of the merged log.

## 8. Station status and UI

### 8.1 Status broadcast

Each station sends, about once a second and on change:

- station id, name, operator callsign;
- per radio: frequency, mode, run or S&P, transmitting or not;
- the call currently in the entry field, if any;
- QSO count and recent rate for that station;
- roles it holds: serial allocator, scoreboard poster;
- its version vector summary and persistence health.

This is ephemeral. It is never journaled, and a station that stops
sending is shown as stale after a few seconds.

### 8.2 What the operator sees

- **Status bar:** a network indicator beside the existing rig, keyer
  and DX feed indicators: connected peer count, or a warning.
- **Network pane** (GUI and TUI): one row per station with band,
  frequency, mode, operator, rate, and sync state.
- **Partner in progress:** when the call being typed is in another
  station's entry field, or was logged by one seconds ago, say so.
  This prevents two stations working the same station on one band.
- **Bandmap:** mark partner stations' run frequencies so they are not
  mistaken for workable spots, and exclude them from the passband
  warning the way self-spots are excluded now.
- **Log pane:** a station column, and the operator.
- **Rate and score panes:** totals for the entry, with a per-station
  breakdown available.

### 8.3 Notices

- A peer's clock is off by more than the threshold.
- Config fingerprint mismatch, naming what differs.
- This station's edit lost to a concurrent edit elsewhere.
- Duplicate sent serial detected.
- This station is behind and still catching up, with a count. Dupe
  checks are incomplete until it finishes; make that visible.
- Two stations both configured as scoreboard poster or allocator.

## 9. Other considerations

### 9.1 Operators

- `active_operator` is hardcoded to `1` and `OperatorId` is numeric.
  Multi-op needs an operator callsign per QSO for ADIF and for
  per-operator statistics, and a quick operator-change command.
- A numeric id needs a table shared between stations to mean anything.
  Storing the operator callsign on the record avoids that. It is a
  qsolog record change, so do it in the same format bump as section
  5.4.
- The Cabrillo `OPERATORS` header can then be generated from the log,
  with the config list as an override.

### 9.2 Contest rule support

- **Band-change rules.** Multi-single and multi-two categories limit
  band changes per hour or impose a minimum time on a band, and the
  details differ by contest. With station status and the merged log,
  clogger can show a counter or timer per transmitter. This is
  display only, and needs per-contest rule data that does not exist
  yet (likely in `contest-engine` specs).
- **Run and mult roles.** In multi-single, the mult station may only
  work new multipliers in some contests. A warning when it logs a
  non-mult is cheap once roles are in station config.
- **One signal at a time.** Software cannot guarantee this over a
  network: by the time a "transmitting" status arrives, both stations
  may already be keyed. Show partner transmit state as information,
  and leave enforcement to a hardware interlock.

### 9.3 Exports

- **Cabrillo.** `format_qso_line` writes a fixed `0` in the
  transmitter column. Map station id to a transmitter id in config and
  write the real value where the contest's template has that column.
  `CATEGORY-TRANSMITTER` and `CATEGORY-OPERATOR` already come from
  config.
- **Order.** Export in canonical order (section 5.5), after a scorer
  rebuild, so every station produces a byte-identical file.
- **ADIF.** Add the operator, and optionally a station identifier.
- **Which station exports.** Any station that is caught up. The export
  dialog should refuse, or warn loudly, while the station is behind or
  a peer known to be alive is unreachable.

### 9.4 Scoreboard and real-time upload

`bootstrap` starts the scoreboard and RTC adapters wherever they are
configured, and both read the full log. In a network they would each
post the complete score from every station.

- Exactly one station posts. Make it an explicit role in config.
- Advertise the role in station status and warn when two stations
  hold it (section 8.3).
- The RTC adapter keeps a sidecar file of what it has uploaded. Moving
  the role mid-contest means the new poster starts with no sidecar;
  decide whether it re-uploads everything or resumes from a marker in
  the shared log.

### 9.5 Spots

- Each station can run its own dxfeed connection, which needs no new
  code. Cluster nodes usually want a distinct login per connection, so
  use SSID-style suffixes.
- A later option is one station relaying its spot stream to the
  others. That saves cluster connections and gives every station the
  same bandmap. It requires the spot events to be serializable and is
  not needed for a first version.
- Spots created by the stations themselves (a station found while
  searching and not worked) are worth sharing early, since the mult
  station finding things for the run station is the point of
  multi-single.

### 9.6 Configuration

A new optional `[network]` section in `config.toml`. Absent means
single-station behaviour, exactly as today.

```toml
[network]
group = "w1aw-cqww"          # stations with the same group join together
secret = "..."               # shared group secret
station_id = 2               # unique per station, 1..=65535
station_name = "20m"
listen = "192.168.1.12:7373"
peers = ["192.168.1.11:7373", "192.168.1.13:7373"]
serial_policy = "shared"     # shared | per_station | per_band
serial_allocator = false     # true on exactly one station
transmitter_id = 1           # Cabrillo transmitter column
```

Contest settings that must match across stations (contest, category,
exchange, station scorer config) stay in `contest.toml`. The simplest
way to keep them identical is to copy one file to every station; the
fingerprint check catches drift.

### 9.7 Migration and compatibility

- Existing log files must open unchanged. Old rows are station `0`,
  origin `(0, seq)`, stamp derived from `ts_ms`.
- The schema change adds columns and an index; do it in place at open,
  after copying the file to a backup alongside it.
- A log written by the new version will not open in an older clogger.
  Record the format version in `meta` and fail with a clear message.
- All stations in a group should run the same clogger version. The
  handshake's protocol version refuses incompatible peers; a differing
  clogger version with the same protocol version is a warning.

### 9.8 Performance

- Traffic is tiny: a few ops per minute per station, plus one small
  status message per station per second.
- The costs to measure are local: a scorer rebuild after an
  out-of-order insert, and inserting into the middle of
  `records_cache` (the append path was tuned to avoid deep clones;
  keep that property for the insert path).
- Joining late pulls the whole log. At 20,000 QSOs that is a few
  megabytes and should take seconds; apply in batches so the UI stays
  responsive, and rebuild the scorer once at the end, not per batch.

### 9.9 Failure modes

| Failure | Behaviour |
|---|---|
| Network drops | Each side keeps logging; ops queue; merge on reconnect |
| Station crashes | Peers continue; on restart it replays its journal and catches up |
| Station's disk is lost | Restore from peers (section 5.9) |
| Two machines with one station id | Second is refused at handshake |
| Clock badly wrong on one station | Warning; its QSOs sort oddly; no data loss |
| Allocator down | Others use fallback serial ranges (section 7.2) |
| Disk full on one station | Existing `PersistError` path; that station stops sending new ops because of the durability rule, and says so |
| Versions differ | Refused or warned at handshake |
| Same call logged on one band by two stations at once | Both QSOs stay in the log, the second is a dupe; the in-progress display (section 8.2) is there to prevent it |
| Stations started with the network down | They merge on connect; station-scoped ids make this safe |

### 9.10 Backup and failover

Backup is a use of this feature in its own right, including for a
single operator with one radio. The replicated design gives it without
extra machinery: every peer already holds the full log and journal
(section 5.1), and restore from peers already exists (section 5.9).
What it adds is a few requirements of its own.

**Mirror stations.** A backup computer does not log, has no radio, and
should not need a screen.

- Add a headless mirror mode: join the group, replicate, persist, and
  do nothing else. No rig, keyer, dxfeed or UI. `logger-cli` or a small
  dedicated binary on top of `logger-net` is the natural home, and
  keeping `logger-net` free of UI dependencies (section 6.1) is what
  makes this cheap. It should build and run on a small machine such as
  a Raspberry Pi.
- A mirror still gets a station id. It stays unused while the machine
  only mirrors, and it is what makes takeover safe (below).
- A mirror must never hold the serial allocator or scoreboard poster
  role, and is not a transmitter. It must not count toward anything in
  the category or the Cabrillo file.
- A mirror on another site, reached over a VPN (section 6.3), protects
  against losing the whole station (fire, theft, power). The protocol
  is the same; only latency differs.

**Knowing the backup is working.** A backup that silently stopped an
hour ago is worse than none, because the operator is relying on it.

- Each station learns from `Have` messages (section 6.5) how far every
  peer has its ops. Show this: a "backed up" indicator that is clear
  when at least one peer has everything this station has logged, and a
  warning with a count of unprotected QSOs when not.
- Warn when the only mirror has been unreachable for more than a short
  time, the same way a lost rig connection is shown.
- The mirror should report its own disk health in station status
  (section 8.1). A mirror with a full disk is not a backup.

**How much can be lost.** With the durability rule (section 5.8), a QSO
reaches a peer one local disk flush plus one network hop after it is
logged. If the main computer dies outright, the exposure is the QSOs
logged in that window, normally none and at worst the last one. State
this in the user docs so the guarantee is not oversold.

**Taking over.** When the main computer fails mid-contest:

- The replacement machine starts clogger normally against its mirrored
  log, with its own station id. Station-scoped ids (section 5.3) mean
  its new QSOs cannot collide with the dead machine's.
- It needs the same `contest.toml`, macros, and call-history, SCP and
  cty files as the main computer. These are not replicated. Either
  copy them at setup and rely on the config fingerprint (section 6.4)
  to catch drift, or replicate the contest config through the group as
  a later improvement.
- Serials continue from the highest sent serial in the mirrored log
  plus one (section 7.2). A serial the dead machine had reserved but
  not sent is simply skipped. For a single operator the replacement
  must be allowed to become the allocator by an explicit action.
- The scoreboard and RTC poster role moves with it (section 9.4).
- Dupes, mults, score, rate history and the contest-history autofill
  all rebuild from the log at startup, as they do today.
- Entry-field contents and the QSO in progress are lost. That is
  acceptable.
- If the dead machine later comes back, it must rejoin as its old
  station and catch up, not be wiped. Any QSOs it had on disk but had
  not sent are then recovered.

**Running both logs through one keyboard.** Some operators want the
backup to be a warm spare with the rig and keyer already cabled through
a switch. Nothing in this design prevents it, but it is hardware
planning, not software.

**If backup were the only goal.** A much smaller feature would do:
stream the journal to a second machine, or write an ADIF or Cabrillo
file to another disk every few minutes. That is worth considering as a
stopgap, since it could ship long before networking. It does not give
takeover with a live log, and the work is thrown away once phases 0 to
4 land.

### 9.11 Analysis and strategy clients

A multi-op station may want a separate program, on its own computer,
that watches the whole operation and helps with decisions: where the
rate is, which bands are under-worked, which multipliers are missing,
when to move a station. It joins the network as a peer. It is a
different program from clogger, and may be written and released
separately.

It is close to a mirror (section 9.10): it receives every op, never
logs a QSO, and has no radio. The differences are that it is not a
standby for takeover, it may not keep the log on disk, and it wants
more context about each QSO than a backup needs.

**What it gets from the design as it stands**

- The full log, live, including edits and voids, with catch-up after a
  disconnect (section 6.6).
- Station status about once a second (section 8.1): band, frequency,
  mode, run or S&P, operator, the call being worked.
- Score and multipliers, by running the same contest scorer from
  `logger-core` over its copy of the log.

**The observer role**

Add a third role beside station and mirror, declared in the handshake
(section 6.4).

- An observer has no station id. It is identified by instance id and
  name. This keeps station ids for machines that log or may take over,
  and means any number of observers can join without config changes on
  the stations.
- It never originates `Ops`. A station that receives `Ops` from an
  observer drops them and raises a notice.
- It cannot hold the serial allocator or scoreboard poster role, is
  not a transmitter, and does not appear in Cabrillo.
- It does not count toward the "backed up" indicator unless it says in
  the handshake that it persists the journal. A program that holds the
  log only in memory is not a backup.
- It needs the group secret like any other peer. Read-only still means
  it sees the whole log.
- It should cost the stations nothing: a slow or stalled observer must
  not delay op forwarding between stations. Give each peer its own
  bounded send queue, and drop and reconnect an observer that falls
  too far behind.
- Stations show connected observers in the network pane, so nobody is
  surprised by what is listening.

**The protocol becomes a public interface**

With only clogger on the wire, the format could change freely between
versions as long as all stations upgrade together. A second program
ends that.

- Write the wire format down (`docs/network-protocol.md`) as part of
  phase 3, not afterwards.
- Version it, and use the capabilities field in the handshake so new
  message types can be added without breaking an older observer.
- Unknown message types and unknown JSON fields must be ignored, not
  treated as errors, on both sides.
- JSON payloads (section 6.2) already suit this. A program in another
  language can implement the read side without the Rust crates,
  though it would then need its own scoring.
- Keep the scorer and contest definitions usable as a library with no
  dependency on the front ends. They already live in `logger-core`.

**Data worth recording per QSO**

Analysis after the fact is limited to what was written at the time.
A QSO draft today carries callsign, band, mode, frequency and the
exchange. Add, in phase 2 alongside station id and operator:

- run or S&P at the moment of logging;
- the local `radio_id`, so SO2R positions can be analysed per radio;
- for S&P QSOs, whether the call came from a bandmap spot or was
  typed, if that is cheap to capture.

These go in the op, so they replicate and persist like the rest of the
record. They are worth having for single-station post-contest analysis
too, and cannot be reconstructed later.

Status broadcasts are ephemeral by design (section 8.1). An analysis
program that wants a history of who was on which band, for how long,
records the broadcasts itself. If that history is wanted after a
restart of the program, or for band-change rule checks (section 9.2),
consider journaling band changes as their own durable event. That is
a decision for phase 8, not here.

**Talking back to the operators**

Read-only is enough for dashboards and for a strategist who walks over
and talks. If the program should reach operators directly ("move to
15m", "ZL4 is on 7012, pass to the mult station"), add an `Advice`
message (section 6.5).

- It is advisory and ephemeral: never journaled, never changes the
  log, and a station is free to ignore it.
- It carries a target (one station or all), a short text, and an
  optional structured payload such as a callsign and frequency, so the
  station can offer "tune radio to this" on a keypress.
- clogger shows it as a notice or in a small pane. Nothing in clogger
  acts on advice without the operator.
- An observer never writes log ops under any circumstances. Advice is
  the only thing it sends beyond handshake, `Want` and keepalive.

This is separate from `Chat`, which is operator to operator, though
the two could share a pane.

**A cheaper interim route**

A mirror writes an ordinary SQLite log. An analysis program could open
that file read-only and poll it, with no protocol work at all. It gets
the log a moment late and gets no station status. That is enough to
start building the analysis side before the observer role exists.

## 10. Testing

Most of the risk is here, so most of the effort should be too.

- **qsolog property tests.** Generate random ops from several
  stations, deliver them to several stores in different random orders
  with duplicates, and assert the stores end up identical. This is the
  single most valuable test, and qsolog already has property tests to
  build on.
- **Simulated network.** A test harness with several `LogAdapter`s
  joined by an in-memory transport that can delay, drop, reorder and
  partition. Assert that after the network heals and traffic stops,
  every station has the same records, the same order and the same
  score.
- **Crash injection.** Kill a station between "applied in memory" and
  "written to disk", restart it, and check it never reuses an id.
- **Failover drill.** Kill the logging station mid-run, start a second
  one from the mirror's log, keep logging, then bring the first back.
  Assert nothing is lost or duplicated and serials do not repeat.
- **Scripted multi-station runs.** Extend the `logger-cli` script
  format to drive several stations, with golden output.
- **Serial tests.** Concurrent claims, wipe and release, allocator
  loss and return, fallback ranges, restart with outstanding grants.
- **Migration tests.** Open real logs from earlier contests, check the
  score is unchanged, and check a second open is a no-op.
- **Soak test.** Several real processes on one machine over loopback,
  logging from scripts for hours, with connections killed at random.
- **On-air trial.** A low-stakes multi-op event before any contest
  that matters, with every station also exporting its own log at the
  end to compare.

## 11. Phases

Sizes are relative to each other, not calendar estimates.

| # | Phase | Size | Delivers |
|---|---|---|---|
| 0 | Decisions and measurements | Small | Answers to section 13; scorer order-sensitivity and rebuild timing; serial rules per contest |
| 1 | qsolog: identity and merge | Medium | Station-scoped ids, op origin, stamps, canonical order, remote apply, migration, property tests |
| 2 | clogger log layer | Medium | `LogAdapter::apply_remote`, sorted cache, scorer reconcile, durability watermark, shared effect dispatch, station id, operator, run or S&P and radio id on records |
| 3 | `logger-net` | Large | Transport, handshake with roles and capabilities, catch-up, restore from peers, simulated-network tests, written protocol reference |
| 4 | Minimal UI, mirror mode and observer role | Small | Status bar indicator, "backed up" indicator, network pane, catch-up and mismatch notices, headless mirror, read-only observers |
| 5 | Serial numbers | Medium | Policies, allocator, reserve-one scheme, fallback, duplicate detection |
| 6 | Exports and posting roles | Small | Cabrillo transmitter id, operators, export guards, single poster |
| 7 | Operating aids | Medium | Partner in progress, bandmap markers, shared self-spots, chat, advice from an analysis program, operator change |
| 8 | Rule aids | Medium | Band-change timers, role warnings; needs rule data per contest |
| 9 | Hardening | Medium | Discovery, soak tests, docs, on-air trial |

**First usable milestone:** phases 0 to 4. That is a shared log with
correct dupes, mults and score for contests that do not use serials,
or that allow per-station sequences.

The same milestone delivers the backup use case in full for a single
operator: a mirror, the "backed up" indicator, and takeover. Takeover
needs no serial allocator when only one station logs at a time, because
the replacement derives its next serial from the mirrored log. So
backup is the cheapest real use of this work and a good first target:
it exercises replication, catch-up and restore in actual contests with
one logging station, before any multi-op entry depends on them.

**Ordering notes**

- Phase 1 can ship by itself. With one station it changes nothing
  visible, and it carries the migration, so it is worth landing and
  using in a contest before any networking exists.
- Phase 5 is independent of phases 3 and 4 except for the transport,
  and can be developed against the simulated network.
- A read-only analysis program (section 9.11) can connect once phase 4
  lands. Only the `Advice` message waits for phase 7. The extra
  per-QSO fields belong in phase 2 even if no analysis program exists
  yet, because they cannot be added to QSOs already logged.
- Phases 7 and 8 are optional for a working multi-op entry and can be
  ordered by what the next planned contest needs.

## 12. Files and crates affected

| Area | Change |
|---|---|
| `qsolog/src/types.rs`, `op.rs`, `qso.rs` | Station-scoped ids, op origin and stamp, operator callsign, format version 2 |
| `qsolog/src/core/store.rs` | Sorted order, remote apply, merge rules, station-local undo |
| `qsolog/src/persist/schema.sql`, `sqlite.rs` | Origin columns, unique index, `meta` entries, in-place migration |
| `logger-net/` (new) | Protocol, peers, catch-up, serial allocator, status |
| `logger-runtime/src/log_adapter.rs` | `apply_remote`, sorted cache, reconcile, durable watermark |
| `logger-runtime/src/persist_task.rs` | Report durable sequence |
| `logger-runtime/src/bootstrap.rs` | Wire the network task; serial start from merged log; poster role |
| `logger-runtime/src/config.rs` | `[network]` section |
| `logger-runtime/src/cabrillo_export.rs`, `adif_export.rs` | Transmitter id, operator, canonical order |
| `logger-core/src/events.rs`, `state.rs`, `reducer.rs` | Remote-op and status events, partner state, operator change |
| `logger-core/src/entry/esm.rs` | Serial claim against a reserve |
| `logger-gui`, `logger-tui` | Network pane, indicators, notices; shared dispatch |
| `logger-cli` | Multi-station scripts |
| `docs/network-protocol.md` (new) | Wire format reference for other programs |
| `docs/` | Networking guide; updates to `serial-numbers.md` and `configuration.md` |

## 13. Open questions

Answers to these change the design, so settle them in phase 0.

1. **Which categories first?** Multi-single and multi-two need
   transmitter ids and band-change aids; multi-multi mostly does not.
2. **Local network only, or remote stations too?** Remote adds latency
   to shared serials and makes the allocator's reachability matter
   more.
3. **Which serial contests will be run multi-op,** and what do their
   rules say about sequences per category? This decides whether the
   allocator (the fiddliest part of phase 5) is needed soon or at all.
4. **Is an out-of-time-order serial acceptable** (reserve-one scheme),
   or must serials follow time order (ask-at-claim scheme)?
5. **Does the scorer depend on QSO order?** Decides whether the
   reconcile rebuild in section 5.5 is needed.
6. **Composed `u64` ids or UUIDs?** This plan recommends composed ids.
7. **Per-QSO or per-field last-writer-wins for edits?** This plan
   recommends per-QSO first.
8. **Operator as a callsign on the record,** or keep a numeric id with
   a shared table?
9. **Should qsolog own the replication rules,** as assumed here, or
   stay single-writer with the merge logic living in clogger? Other
   users of qsolog are affected by the first choice.
10. **How much of the TUI gets this?** The GUI is the likely multi-op
    front end; the TUI could get the indicator and notices only.
11. **Is backup wanted sooner than multi-op?** If so, target the first
    milestone at a single logging station plus a mirror, and decide
    whether the stopgap in section 9.10 is worth building meanwhile.
12. **Should contest config be replicated** so a takeover machine needs
    no manual file copying, or is copying files at setup acceptable?
13. **Is the analysis program read-only, or does it send advice to
    operators?** Read-only needs only the observer role. Advice adds a
    message type and UI in clogger (section 9.11).
14. **Will the analysis program be written in Rust** and link
    `logger-net` and `logger-core`, or in something else? The second
    makes the written protocol reference the real interface and means
    scoring must be reimplemented or exposed some other way.
15. **Which extra per-QSO fields are wanted for analysis?** Run or S&P
    and radio id are proposed. Anything else must be decided before
    phase 2, since it cannot be backfilled.

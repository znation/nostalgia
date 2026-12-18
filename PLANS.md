# Plans

Planned features, written by the plan loop and implemented by the feature loop.
Each plan: goal, approach, files touched, acceptance criteria. Move finished plans to Done.

> **Steward drift note (2026-10-06; condensed 2026-10-23 by the steward role).** This note
> tracked the initial prompt's two commitments — a "very close if not pixel-perfect" classic
> Winamp UI and Apple Music as the library — while the build caught up. Both are now reflected
> in the shipped app and the usage reference: the Winamp chrome (base-skin palette,
> bevel layer, custom title bar, title bands, Now Playing LCD, browse selection and row
> styling, compact and mini transport strips) and the Apple Music library (REST browse and
> search behind the `AppleMusicService` seam with the sample library as fallback, and preview
> playback through the audio seam). The per-landing detail this note once carried is retired
> here; `PLANS-DONE.md` holds the individual entries, and no current brief-vs-build drift is
> known. Standing lesson: the chrome arrived piecemeal, so later changes should reuse the
> existing vocabulary — `bevel::lcd_well`, `bevel::raised_panel`, and the shared style
> helpers — rather than inventing new chrome. The README's detailed Usage reference moved to
> `docs/usage.md` on 2026-10-26, so plans that change usage prose edit that file, not the README.
> Record any new drift here rather than appending another note.

## Planned

### Add a `--set-key <action>=<keysym>` remote command that binds one keyboard override (planned 2026-12-17 by the plan role)

**Goal.** The saved-keymap-override family is missing its write half:
`--print-keys` shows overrides and `--reset-keys` drops them all, but no
remote command sets one — the only write path is the Preferences key panel's
`preferences_key_binding_submitted` (`src/ui/handlers/preferences/keys.rs`),
which needs a window. A user scripting the remote surface must hand-edit the
settings file's `key-<action>=` rows instead.

**Approach.** Mirror the established valued-command shape (`set_note_action`
in `src/cli/parse.rs`, `Command::SetNote`) and the `--delete-preset` /
`--eq-preset` pre-socket refusal seams in `src/main.rs`:

- `src/cli/parse.rs`: a `--set-key` flag carrying one value through the same
  shared free-text rule as `set_note_action` (trimmed; a missing, blank,
  control-character-bearing, or followed-by-extra-argument value is a named
  argument error), producing `CliAction::Remote(Command::SetKey(String))`. The
  value is `<action>=<keysym>`, the settings-file row shape.
- Client-side refusal before the socket is contacted, in the
  `CliAction::Remote` arm of `src/main.rs`: refuse (via the arm's existing
  `refuse`) when the value carries no `=` or either side of its first `=` is
  blank; when the action is not one of `settings::keymap::ACTIONS` (a static
  table — build the refusal with `cli::errors::unknown_name_text`, feeding it
  the action names as candidates so the nearest name rides the
  `suggestion_suffix`); when the keysym side fails `KeyChord::parse`
  (`src/settings/keymap/mod.rs`); and — only when
  `FileStore::load_from_environment()` returns `Some` — when that chord is
  already claimed by another action's saved override, checked through
  `settings.keymap().overrides()`, the same accessor
  `cli::saved_key_overrides_text` renders from. When no settings file loads,
  no new refusal is promised and the command rides the wire exactly as before
  (the load-at-error seam the `--eq-preset` refusal uses).
- Wire: `Command::SetKey(String)` in `src/ipc/protocol/mod.rs`; a parse arm and
  a valued-command table entry (`("set-key", "action=keysym", …)`) in
  `src/ipc/protocol/parse.rs`; `Self::SetKey(value) => format!("set-key
  {value}")` in `src/ipc/protocol/line.rs`; and
  `Command::SetKey(text) => Message::SetKeyRemote(text)` in
  `src/ipc/protocol/dispatch.rs`.
- Handler: `set_key_remote` in `src/ui/handlers/preferences/keys.rs`, shaped
  like `reset_keys_remote` — no panel guard, no panel-state writes. Split the
  value on its first `=`, trim both sides, and call
  `player.keymap.set(action, keysym)`. On `Ok`, the running window picks the
  binding up at once (the shortcut mapper reads `WinampPlayer::keymap`) and
  the override reaches the settings snapshot at the next save that persists
  it — the same write that carries `--reset-keys`' emptiness. On
  `Err(KeyBindingProblem)`, print one stderr line naming the action and the
  problem (unknown action, malformed keysym, or already claimed, mirroring
  the loader's `key-<action>=` row reports) and leave the map untouched.
- Vocabulary and docs: an entry in `src/cli/inventory.rs` (the flag names the
  `set-key` wire command), `HELP_TEXT` in `src/cli/help.rs`, README.md, and
  docs/usage.md — the flag reference plus the Remote control section, joining
  the valued-command list beside `--set-note`, not the no-argument refusal
  list — and the `## Configurable keymap` section of docs/invariants.md.
- Rebase note: the two in-flight device entries and the pending
  `--print-title-format`/`--print-skin` plan edit the same
  `src/cli/{mod,parse,inventory,help}.rs`, `src/main.rs`, README.md, and
  docs/usage.md — resolve merge friction by symbol anchors, not line numbers.

**Files touched.** `src/cli/{parse,errors,inventory,help}.rs`, `src/main.rs`,
`src/ipc/protocol/{mod,parse,line,dispatch}.rs`, `src/ui/{message,mod}.rs`,
`src/ui/handlers/preferences/keys.rs`, README.md, docs/usage.md,
docs/invariants.md, and the matching tests.

**Acceptance criteria.**

- Against a running instance, `nostalgia --set-key next=j` binds `next` to
  `j` in the running window immediately: a later `j` press runs the `next`
  action. A subsequent settings save persists a `key-next=j` row, and the
  next launch binds `next` to `j`; `--print-keys` then shows `next j`.
- A mistyped or malformed value is refused by the client before the socket is
  resolved, with the shared refusal shape and its non-zero exit: a missing,
  blank, control-character-bearing, or extra-argument value; a value with no
  `=` or a blank side around it; an action outside `ACTIONS`, whose refusal
  names the nearest accepted action when one is within the suggestion
  distance; a keysym `KeyChord::parse` rejects.
- A chord another saved override already claims is refused before the socket
  only when the settings file loads and proves the claim; with no readable
  settings file the command rides the wire unchanged, and the running
  instance's handler answers with its one stderr refusal line and leaves the
  map untouched.
- The wire round-trips: the socket parser accepts `set-key next=j` as one
  command carrying `next=j`, the formatter emits it back byte-identically, and
  dispatch produces the remote message the handler consumes.
- The server-side handler mirrors the panel validator: an unknown action, a
  malformed keysym, or a claimed chord leaves `player.keymap` unchanged and
  prints one stderr line naming the problem; a valid set changes nothing else
  — no panel state, no other setting, no playback touched.
- A literal-pin test pins the action names `settings::keymap::ACTIONS`
  accepts, so the vocabulary this flag exposes and suggests from cannot drift
  silently.
- HELP_TEXT, README.md, and docs/usage.md name `--set-key` and its value
  shape, and the `src/repo_hygiene/cli_docs.rs` scans pass; the
  `docs/invariants.md` `## Configurable keymap` section names the remote
  command and its refusal behavior.
- `cargo build --locked` exits 0.

## Done

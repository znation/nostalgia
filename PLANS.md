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

_None yet._

### Add a `--reset-keys` remote command that drops every saved keymap override (planned 2026-12-17 by the plan role)

**Goal.** The Preferences key row's `Reset all` button (`Message::PreferencesKeymapReset` →
`preferences_keymap_reset`, `src/ui/handlers/preferences/keys.rs`) empties the saved overrides
through `Keymap::clear_overrides` (`src/settings/keymap/mod.rs`), but it is a no-op while the
panel is closed and there is no command-line form. A user who moved several chords and wants the
classic table back — or a script repairing a hand-edited `key-<action>=` block — has to open the
panel first. Add the remote command `--reset-keys` (wire word `reset-keys`) that runs the same
empty step on the running player with no panel involved and answers the standard ok reply. The
verb "reset" matches the `Reset all` button and the restore-the-classic-table semantics; the
`clear-*` family empties saved collections, and an emptied keymap is a restore, not a
collection-empty.

**Approach.** Follow the established no-argument remote-command plumbing exactly, the shape
`--clear-bookmarks` already has:
- `Command::ResetKeys` with its doc comment in `src/ipc/protocol/mod.rs` beside
  `Command::ClearBookmarks`; the wire word `"reset-keys"` in `src/ipc/protocol/line.rs` and the
  parse arm in `src/ipc/protocol/parse.rs`; dispatch to the new message in
  `src/ipc/protocol/dispatch.rs` beside the `ClearBookmarks` arm.
- `Message::ResetKeysRemote` in `src/ui/message.rs` beside `Message::ClearBookmarksRemote`; the
  arm in `src/ui/mod.rs` beside the `Message::ClearBookmarksRemote` arm calls a new handler
  `reset_keys_remote` in `src/ui/handlers/preferences/keys.rs` whose body is one line:
  `player.keymap.clear_overrides();` — the same step the panel's `Reset all` runs, but with no
  `preferences_open` guard and no panel-state writes: unlike the panel handler it leaves the key
  row's box text and note alone, because a remote press must not read or touch the panel (the
  `clear_bookmarks_remote` rule).
- Persistence needs no new code: every message passes the shared save point
  `persist_settings_if_changed` (`src/ui/mod.rs`), whose snapshot carries
  `snapshot.set_keymap(self.keymap.clone())` (`src/ui/player/persist.rs`), so the emptied map
  drops the `key-<action>=` lines at the next save; the running window follows because the
  `KeyboardListener` subscription's identity includes the keymap, so a changed table is a new
  subscription (`docs/invariants.md` `## Configurable keymap`).
- `"--reset-keys" => CliAction::Remote(Command::ResetKeys)` in `src/cli/parse.rs`, in the
  no-argument family: a trailing argument refuses in the same usage-error style as
  `--reload-library`'s.
- One HELP_TEXT line in `src/cli/help.rs` in the Remote control section; the flag lists in
  `README.md`; `docs/usage.md` (the remote-command enumeration and the no-argument refusal list
  that names `reload-library` and friends).

**Acceptance criteria.**
1. Given a running player whose keymap holds overrides (e.g. `next` moved to `j`), running
   `--reset-keys` (or sending `reset-keys` over the socket) answers the same ok reply the other
   action commands give, and the player's keymap then holds no overrides:
   `binding_text("next")` reads `b (default)`. Pinned by a test in
   `src/ui/tests/preferences_key_tests.rs` mirroring the existing panel-reset test, run with the
   panel closed — the panel handler is a no-op there, this one is not.
2. The emptied map reaches the settings snapshot: the last snapshot the shared save point writes
   holds no keymap overrides, so the settings file's `key-<action>=` lines drop at the next save
   (the assertion the existing panel-reset test already makes about its snapshot).
3. With an open Preferences panel the command leaves the panel open and the key row's box text
   and note untouched, and the row's `Current:` line re-renders from the restored map on the
   next draw (it is built from `player.keymap.binding_text` each frame, `src/ui/screen/overlay.rs`).
   Pinned by driving the remote message with the panel open and asserting the panel state is
   unchanged.
4. With no overrides saved the command still answers ok and writes nothing: the snapshot
   comparison inside `persist_settings_if_changed` sees a match and returns without a save.
5. The wire protocol accepts the literal `reset-keys` and the line writer emits it;
   `Command::ResetKeys` ↔ `Message::ResetKeysRemote` is pinned in
   `src/ipc/tests/command_mapping.rs` beside the `ClearBookmarks` rows.
6. `nostalgia --reset-keys extra` refuses with the same extra-argument usage-error style the
   other no-argument remote commands have, exiting 2 without contacting the player (a parse test
   in `src/cli/tests`).
7. The command changes nothing else: playback, volume, balance, equalizer, selection, the
   showing list, panels, sign-in state, saved lists, notes, and bookmarks are untouched.
8. `--reset-keys` appears in HELP_TEXT, `README.md`, and `docs/usage.md` (the repo_hygiene
   `cli_docs` scans pass), `reset-keys` joins the usage.md no-argument refusal list, and
   `the_parser_and_wire_protocol_name_the_same_commands` passes with `reset-keys` as a wire
   command — it is not in the `local_only` list in `src/cli/inventory.rs`.
9. The `## Configurable keymap` section of `docs/invariants.md` names the remote reset among the
   ways the override map is emptied, with its test pinned.

**Dedupe and scope.** Independent of the waiting entries: `--print-preset` is a local flag that
never contacts a socket, the unmerged `--sign-out` plan is a session command, and `--clear-cache`
(in flight) is a browse-cache command; the only shared files are the protocol enum and the doc
lists, where each edit is an additive line beside existing ones. Out of scope: per-action remote
reset (a `--default-key <action>` family — the panel's `Default` button stays panel-only),
changing the panel handler's guard, and any settings-format change.

**Size.** Roughly 120–180 lines including tests: one enum variant and its doc, three protocol
edits, one message and one arm, one small handler function, one CLI parse arm, one HELP_TEXT
line, three documentation edits, and three or four pinned tests. Every anchor is named above; no
design question is left open for the implementer.

## Done

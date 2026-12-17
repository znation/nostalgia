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

### Add a `--clear-cache` remote command that empties the offline browse cache (planned 2026-12-17 by the plan role)

**Goal.** The browse cache (`browse-cache.json` beside the settings file) is emptied today only
when a browser sign-in flow starts or the Preferences panel signs out — both call
`player.browse_cache.clear()` (`src/ui/handlers/browse/sign_in.rs`,
`src/ui/handlers/preferences/sign_out.rs`). A user who wants to drop stale cached rows without
signing out — after fixing the network, or when `cached library — not refreshed` rows are in the
way — has no command for it. Add the remote command `--clear-cache` (wire word `clear-cache`)
that runs the same queued clear on the running player and answers the standard ok reply.

**Approach.** Follow the established no-argument remote-command plumbing exactly, the shape
`--reload-library` already has:
- `Command::ClearCache` with its doc comment in `src/ipc/protocol/mod.rs`; the wire word
  `"clear-cache"` in `src/ipc/protocol/line.rs` and the parse arm in
  `src/ipc/protocol/parse.rs`; dispatch to the new message in `src/ipc/protocol/dispatch.rs`
  beside the `ReloadLibrary` arm.
- `Message::ClearCache` in `src/ui/message.rs`; the arm in `src/ui/mod.rs` beside the
  `Message::ReloadLibrary` arm calls a new handler `src/ui/handlers/browse/clear_cache.rs`
  whose body is one line: `player.browse_cache.clear();` — the queued clear in
  `src/settings/cache/clear.rs` that drops the in-memory snapshot, queues the empty-file
  publish behind the writes already queued, and gates cached reads until it finishes (the same
  path sign-in and sign-out use, including its no-op when no settings path resolves).
- `"--clear-cache" => CliAction::Remote(Command::ClearCache)` in `src/cli/parse.rs`, in the
  no-argument family: a trailing argument refuses in the same usage-error style as
  `--reload-library`'s.
- One HELP_TEXT line in `src/cli/help.rs` in the Remote control section; the flag lists in
  `README.md`; `docs/usage.md` (the remote-command enumeration, the offline-cache section that
  describes what empties the cache, and the no-argument refusal list).

**Acceptance criteria.**
1. Given a running player whose cache holds rows for a level, sending `clear-cache` over the
   socket (or running `--clear-cache`) answers the same ok reply the other action commands
   give; the cache file beside the settings file becomes the empty cache document; and the next
   failed fetch of that level shows the plain failure report — no served rows and no
   `cached library — not refreshed` note. Pinned by a test in
   `src/ui/tests/browse_cache_tests.rs` driving the handler: after it runs, a cached read of
   the cleared level serves nothing and the file holds no rows.
2. With no settings path resolved (nothing is cached), the command still answers ok and
   changes nothing (`BrowseCache::clear` returns early on a `None` path).
3. The wire protocol accepts the literal `clear-cache` and the line writer emits it;
   `Command::ClearCache` ↔ `Message::ClearCache` is pinned in
   `src/ipc/tests/command_mapping.rs` beside the `ReloadLibrary` rows.
4. `nostalgia --clear-cache extra` refuses with the same extra-argument usage-error style the
   other no-argument remote commands have (a parse test in `src/cli/tests`).
5. The command changes nothing else: playback, volume, balance, equalizer, selection, the
   showing list, panels, sign-in state, saved lists, and notes are untouched, and the rows
   currently on screen stay until the next fetch replaces them.
6. `--clear-cache` appears in HELP_TEXT, `README.md`, and `docs/usage.md` (the repo_hygiene
   `cli_docs` scans pass), and `the_parser_and_wire_protocol_name_the_same_commands` passes
   with `clear-cache` as a wire command — it is not in the `local_only` list.
7. The `## Offline browse cache` section of `docs/invariants.md` names the remote clear among
   the triggers that empty the cache, with its test pinned.

**Dedupe and scope.** Independent of the waiting `--print-list`, `--print-keys`, and
`--print-preset` entries: those are local diagnostic flags that never contact a socket, this is
a remote command, and their edits land in different places of the shared files. Out of scope:
a UI button (the Preferences `Sign out` row already clears the cache, and adding a second
control is a taste call), per-level cache clearing, removing the cache file (the empty-file
publish is deliberate so another running player cannot republish stale rows), and any change to
the sign-in or sign-out handlers.

**Size.** Roughly 150–200 lines including tests: one enum variant and its doc, three protocol
edits, one message and one arm, one small handler file, one CLI parse arm, one HELP_TEXT line,
three documentation edits, and four or five pinned tests. Every anchor is named above; no
design question is left open for the implementer.

### Add a `--sign-out` remote command that clears the stored Apple Music session (planned 2026-12-17 by the plan role)

**Goal.** The remote-command surface has a form for every Preferences operation —
`--set-title-format`, `--set-output-device`, `--set-skin`, the EQ flags — but none for the
account operation: signing out exists only through the Preferences panel's `Sign out` row
(`sign_out` in `src/ui/handlers/preferences/sign_out.rs`, gated on `preferences_open`). Add
the remote command `--sign-out` (wire word `sign-out`) that performs the same sign-out
effect from the command line, so a script or headless session can drop the stored MusicKit
session, the saved-playlist remote ids, and the account-bound browse cache without opening
a panel.

**Approach.** Follow the landed remote-command plumbing exactly — the same shape the waiting
`--clear-cache` entry uses: a `Command::SignOut` variant and its doc in
`src/ipc/protocol/mod.rs`; the no-argument arm `"sign-out" => Command::SignOut` in
`src/ipc/protocol/parse.rs` beside `"clear-note"`; the line-writer arm
`Self::SignOut => "sign-out".to_string()` in `src/ipc/protocol/line.rs`; the dispatch arm
`Self::SignOut => Message::SignOutRemote` in `src/ipc/protocol/dispatch.rs`; a new
`Message::SignOutRemote` variant and its doc in `src/ui/message.rs` beside `SignOut`, with
its arm in `src/ui/mod.rs` beside `Message::SignOut`; and
`"--sign-out" => CliAction::Remote(Command::SignOut)` in `src/cli/parse.rs`.

In `src/ui/handlers/preferences/sign_out.rs`, extract the effect the row press performs —
`apple_music_service.sign_out()`, `saved_playlist_remotes.clear()`, `browse_cache.clear()`,
the `signed_out` latch, `sign_out_saved = false`, `PREFERENCES_SIGNED_OUT_NOTE`, and
`reload_library` — into a shared function both paths call. The UI row handler keeps its
current guard (`preferences_open` and no `sign_in_pending`) unchanged, so the landed
behavior and its tests do not move. The new remote handler applies the effect only when a
session is stored (`player.apple_music_service.session().is_some()`) and no sign-in flow is
pending (`!player.sign_in_pending`). With no stored session, or a sign-in pending, the
command changes nothing and still answers the standard ok reply — the same no-op-success
shape as `--clear-note` with no target, and the same rule the `## Sign out` invariants state
for a press while the panel is closed or a sign-in is pending ("changes no session and no
latch"). Actions have no server-side refusal reply (the client exits 1 only when no player
answers), so no-op-with-ok is the only consistent contract; the usage.md entry states both
no-op cases.

**Files touched.** `src/ipc/protocol/mod.rs`, `src/ipc/protocol/parse.rs`,
`src/ipc/protocol/line.rs`, `src/ipc/protocol/dispatch.rs`, `src/ui/message.rs`,
`src/ui/mod.rs`, `src/ui/handlers/preferences/sign_out.rs`, `src/cli/parse.rs`,
`src/cli/help.rs`, `README.md`, `docs/usage.md`, `docs/invariants.md`, and the test files
named in the criteria.

**Acceptance criteria.**

1. Given a running player with a stored MusicKit session and no sign-in pending,
   `nostalgia --sign-out` exits 0 with the same ok reply the other action commands answer;
   the player clears the session (the browse refetches from the sample library, replacing the
   signed-in rows), empties `saved_playlist_remotes` and the offline browse cache, and sets
   the `signed_out` latch that drives the `Sign in again` row swap — and the settings file no
   longer carries a `music_kit_user_token=` line, the persist path's signed-out flush
   (`src/ui/player/persist.rs`) covering the remote press exactly as it covers the row press.
2. Given no stored session — never signed in, or already signed out — `--sign-out` exits 0
   and changes nothing: no latch, no note, no reload, and the rows on screen stay until the
   next fetch replaces them.
3. Given a sign-in flow pending, `--sign-out` exits 0 and changes neither the session nor the
   latch; the pending flow completes and stores its session as today.
4. The wire protocol accepts the literal `sign-out` and the line writer emits it:
   `every_command_parses_back_from_its_wire_line` and `each_command_maps_to_its_player_message`
   in `src/ipc/tests/command_mapping.rs` extended to cover it (the round-trip pins the literal
   word, the mapping pins `Command::SignOut` to `Message::SignOutRemote`), and
   `the_parser_and_wire_protocol_name_the_same_commands` in `src/cli/inventory.rs` passes
   with `sign-out` as a wire command — it is not in the `local_only` list.
5. `--sign-out extra` refuses with the same extra-argument usage-error style the other
   no-argument remote commands use, exiting 2 before the socket is contacted (a test in the
   `src/cli/tests/extra_arguments.rs` family).
6. The command changes nothing else: playback, volume, balance, equalizer, selection, the
   showing list, panels, saved lists, and notes are untouched, and a Preferences panel left
   open stays open. A handler test in `src/ui/tests/preferences_sign_out_tests.rs` pins the
   remote effect and both no-op cases with the panel closed — the case the UI row cannot
   express.
7. `--sign-out` appears in HELP_TEXT, `README.md`, and `docs/usage.md` (the repo_hygiene
   `cli_docs` scans pass); usage.md adds `sign-out` to the no-argument refusal list and
   documents the two no-op cases; the `## Sign out` section of `docs/invariants.md` names the
   remote trigger among the sites that clear the session, with its test pinned.

**Dedupe and scope.** Independent of the waiting `--print-keys`, `--print-preset`, and
`--clear-cache` entries: it adds a different command, message, and handler file, and depends
on none of them landing. Out of scope: a remote `--sign-in` (sign-in needs the browser flow
and the launch-time developer token — it has no socket form), any change to the
`Sign in again`/`Sign in` rows or the retained-token logic, a new UI control (the row exists),
and any new reply channel for action refusals.

**Size.** Roughly 150–200 lines including tests: one enum variant and its doc, three protocol
edits, one message and one arm, one extracted effect plus one remote handler function, one
CLI parse arm, one HELP_TEXT line, three documentation edits, and five or six pinned tests.
Every anchor is named above; no design question is left open for the implementer.

## Done

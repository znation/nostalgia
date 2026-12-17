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

## Done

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
> here; `PLANS-DONE.md` holds the individual entries. One known verification gap, recorded
> 2026-12-19 by the steward role: every image under `winamp-screenshots/` and
> `docs/screenshots/` is an unmaterialized Git LFS pointer on this host (130-byte stubs, added
> as pointers in 3b9c8e49; no LFS object cache; git-lfs not installed), so the pixel-match
> principle's reference comparison cannot run here — the chrome entries in BUGS.md awaiting the
> user's materialize-or-name-the-target routing stay blocked on it, and do not re-file that
> blockage as a new bug. Beyond that, no current brief-vs-build drift is known. Standing
> lesson: the chrome arrived piecemeal, so later changes should reuse the
> existing vocabulary — `bevel::lcd_well`, `bevel::raised_panel`, and the shared style
> helpers — rather than inventing new chrome. The README's detailed Usage reference moved to
> `docs/usage.md` on 2026-10-26, so plans that change usage prose edit that file, not the README.
> Record any new drift here rather than appending another note.

## Planned

_None yet._

### Make `--now-playing` report the two runtime-only armed states: append ` | stop after current` while the one-shot Stop-after-current arm is set and ` | next: <artist - title>` while a Play-next row is queued and still live, so the one read-only query answers everything a remote command can arm that settings does not persist (planned 2026-12-19 by the plan role)

**Goal.** `--stop-after-current` and `--play-next` arm two player states that settings does not
persist — `WinampPlayer::stop_after_current` (a one-shot arm that disarms when the track ends) and
`WinampPlayer::play_next` (the one-row queue the browse context menu's `Play next` and the remote
`--play-next` fill). Both are visible in the UI (the OPTIONS menu's `Stop after current: On/Off`
label; the row's `Next` marker and the menu's `Cancel play next`), but the one read-only query —
`--now-playing`, whose line today is `<state>: <label> <time>` or `nostalgia: nothing playing` —
reports neither, so a script that arms either state cannot confirm the arm took. The other
remotely-armable states are persisted, and the `--print-*` family reads the settings file, not live
state — so `--now-playing` is the only place these two can be read back. (The browse search query
is a third runtime-only remote-armed value, but it is browse state rather than player state, so it
stays out of this entry.)

**Approach.** Extend the reply line in `now_playing_reply` in
`src/ui/handlers/now_playing.rs` — the pure function `remote_now_playing` already formats through —
with two optional suffixes, fixed order, `stop after current` first:

1. When `player.stop_after_current` is true, append ` | stop after current`.
2. When a Play-next row is queued and still live, append ` | next: <title>`. Liveness is the one
   existing definition: `handlers::browse::context::queued_row(player)` (the same gate the row's
   `Next` marker and the `Cancel play next` label read) returns the queued row's index in
   `showing_song_list(player)` under `player.current_view`, or `None` when the queue is absent or
   stale (view, epoch, index, or song id mismatch) — a stale queue appends nothing, exactly like
   the marker it shares its definition with. The title is that row's `Song::display_title`
   (the artist-and-title rendering the lists sort by), escaped through
   `report_text::escape_terminal_text` like the current label, so a crafted title cannot drive
   the terminal.

The `nostalgia: nothing playing` line never carries a suffix. The query stays read-only: the
handler publishes no change, touches no epoch, and schedules no work, exactly as its doc comment
pins. No new flag, no new wire command, no new message, and no player.rs change — the two fields
and `queued_row` are already `pub(in crate::ui)` and the handler lives in `crate::ui`.

**Files touched.** `src/ui/handlers/now_playing.rs` (the suffix logic in `now_playing_reply` and
the handler's doc comment), `src/ui/tests/remote_now_playing_tests.rs` (the new pins beside the
eight existing `query_line` tests), `docs/usage.md` (the `--now-playing` paragraph's line-format
sentence), `docs/invariants.md` (the `## Command line` section's read-only-query paragraph, plus
the new tests under Pinned-by).

**Acceptance criteria.**

1. Given a running player with a track loaded and Stop after current armed (via `--stop-after-current`,
   the OPTIONS row, or Ctrl+V), `nostalgia --now-playing` exits 0 and its line ends with
   ` | stop after current`; with the arm disarmed the line is byte-identical to today's format —
   the eight existing tests in `remote_now_playing_tests.rs` pass unmodified.
2. Given a Play-next row queued and still live (`--play-next` or the context menu's `Play next`),
   the line ends with ` | next: <artist - title>` holding the queued row's display title; a queued
   title carrying a control character prints that character debug-escaped, and a queue the showing
   list no longer answers (view, epoch, index, or id mismatch) appends nothing.
3. With both states armed the line carries both suffixes in the fixed order (`stop after current`
   then `next:`); the `nostalgia: nothing playing` line never carries a suffix even with a queue
   pending; and repeated queries leave playback, selection, panels, and settings identical (the
   existing `a_query_leaves_playback_and_view_state_untouched` pin passes unmodified).
4. The wire protocol is unchanged — `Command::NowPlaying` stays the one read-only query, no new
   variant or message exists, and the query-path pins in `src/ipc/tests/query.rs` pass unmodified.
5. `docs/usage.md`'s `--now-playing` paragraph states both suffixes and the stale-queue and
   nothing-playing rules; `docs/invariants.md`'s read-only-query paragraph records the guarantee and
   lists the new tests under Pinned-by; the handler's doc comment matches; `make check` passes.

**Dedupe and scope.** Checked `## Planned` at planning time (the sole waiting entry extends
`--clear-cache` across the artwork caches — no query-line overlap), the pending-plans block (same
entry), `PLANS-DONE.md` (grep: the two `--now-playing` entries then in flight changed the track
naming — the stream-URL naming and the `--print-last-play-url` split, which pinned `--now-playing`
unchanged — and added no suffix), `BUGS.md` (no query-line entry), and `docs/usage.md`/`README.md`
(their generic "current track and transport state" sentences stay true under the extension, so
neither needs an edit; `src/cli/help.rs`'s one-line description likewise). Out of scope: a new flag
or wire command, persisting `stop_after_current`, growing the queue past one row, any UI change to
the OPTIONS label or the `Next` marker, and a `--print-*` flag (these states are runtime-only, so
the settings-reading print family cannot report them).

**Size.** Roughly 100-150 lines including tests: two suffix clauses in one pure function, the
`queued_row` reuse, four to five pinned tests, and two documentation surfaces. Every anchor is
named above and the suffix format is fixed, so no design question is left open for the implementer.

## Done

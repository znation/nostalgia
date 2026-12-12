# Bugs

Known bugs, found by any loop or the review gate. Each bug: symptom, how to
reproduce, suspected cause. Move fixed bugs to Fixed.

Each fix records its **Validation gap** in its Fixed entry. When that gap is
`unclear-invariant`, the reconstructed guarantee belongs in `docs/invariants.md`
(see its "How to use" note) as a named section with its enforcing code and tests,
not only in the Fixed entry.

## Open

The reference-comparison pass of 2026-10-29 captured the running app under
X11/Xwayland at 1:1 scale (`WINIT_X11_SCALE_FACTOR=1`, so the default 1024×768
window's pixels are logical pixels) and sampled it against the ground-truth
captures in `winamp-screenshots/`. Its entries name the app pixel, the reference
file and pixel, and the measured values on both sides; reference sample coordinates
in `winamp-screenshots/winamp-2.x-stack.png` are relative to that file: its main
window occupies y 0..115, the equalizer y 116..231, and the playlist y 232..347.
All eight entries from that pass are in Fixed, so this preamble describes no entry
now open here.

### the stage self-check finding "the change's own RISK or VERIFIED declares it "incomplete": make the failing tests pass, or revert the change, before i…" was not closed by the fix-up turn and re-fires each run (filed by tumwater 2026-12-11)

**Progress 2026-12-11 by director:** explained and reproduced outside this repository, and no change in the nostalgia tree can clear it. The detector is tumwater's `declaredRedPhrase` in `src/stage/stage-declared-red.ts`; its `DECLARING_FORM` regex matches a bare `\bincomplete\b` (case-insensitively, alongside `\bnot complete\b`, `\bnot suite-green\b`, and the red-suite forms). `test/stage-declared-red.test.ts` covers the true declarations but has no case for "incomplete" used descriptively, so the false positive is unpinned.

The re-fire is structural, not chance: `applyStageFixUp` in `src/run/run-stage.ts` folds the fix-up's RISK/VERIFIED into the change's body through `appendSelfCheckNotes` (`src/run/commit-message.ts`), then re-runs `declaredRedPhrase` over that merged body; a surviving phrase resets the worktree to main and files the finding. The finding text handed to the fix-up itself quotes `"incomplete"`, so a fix-up that answers by quoting the finding — as clean run 111 did — puts the word back on the line that is re-scanned. Running `DECLARING_FORM` over both reported lines (the VERIFIED "…incomplete lists" line and the fix-up RISK that quotes it) matched `"incomplete"` on each. The entry's recorded **Cause** describes how an unclosed finding gets filed, not why this one re-fires; the cause is the bare-word match above.

**Needs review 2026-12-11 by director: this is a defect in tumwater's pre-queue self-check (`DECLARING_FORM` in src/stage/stage-declared-red.ts matching bare "incomplete"), not in this repository — decide whether tumwater should narrow it to a declaring form (e.g. "still incomplete", "is incomplete", "incomplete:") and test a descriptive use as not firing, and whether the fix-up's reply should be scanned apart from the authored RISK/VERIFIED line.**

**Director handoff 2026-12-11**

- **Symptom:** the pre-queue self-check raised this finding on the run's change; the one-turn fix-up could not close it and reverted the whole change instead, so the run ended `no_change` (`selfCheckReverted`) and the finding lived only in the run's warning event.
- **Finding:** `the change's own RISK or VERIFIED declares it "incomplete": make the failing tests pass, or revert the change, before it is queued`
- **Reproduce:** author a change that trips a pre-queue self-check finding the fix-up resolves by reverting the whole change (clean tree); the run ends `no_change` with only the self-check warning carrying the finding.
- **Cause:** a finding the fix-up could not close was never filed to BUGS.md, so the same finding re-burned the same authoring each run instead of becoming bugfix work.
- **Fix sketch:** fix the finding's cause — the file and line it names, or the check that raised it — and move this entry to Fixed with a Fix paragraph showing the finding gone.


### A Stop, Pause, or volume change is not handled while a preload download is in flight (found by the robustness role 2026-12-12)

**Symptom.** After a play commits, the UI preloads the likely successor with
`Command::Preload`. `serve_commands_with` runs that download inside the worker's own command
loop, so every command that arrives while it runs waits in the channel: the worker drains and
acts on them only after `fetch` returns. A stalled CDN holds the download for
`preview::PREVIEW_TIMEOUT` (30 s). In that window the UI has already applied a Stop (the shared
transport state reads stopped) but the current preview keeps sounding at its present gain;
Pause, a volume or balance change, a seek, and an output-device switch are delayed the same
way. The `SetDevice` arm's restart through `handle_play` and a `Play`'s own download have the
same shape; the preload is the clearest fault because its work is speculative. The existing
post-download supersession keeps state consistent — a queued `Play` or `Stop` drops the
preview that was just downloaded — but it cannot make that command take effect any earlier.

**Reproduce.** In `src/audio/tests/worker.rs`, run `serve_commands` on a worker thread with a
fetch fake that, for the successor URL, signals when it is entered and then blocks on a
channel. Send `Play("A")` and let it install, send `Preload("B")`, wait for the entered
signal, send `Stop`, then poll for a few hundred milliseconds for the recording player's
`stop` call (or for a `Finished` query to answer). It does not happen until the fake is
released; a worker that serves commands while the download runs would handle the Stop
immediately.

**Cause.** In `src/audio/player/worker.rs`, the `Command::Preload` arm calls `fetch(&url)`
synchronously and only afterwards calls `drain_pending` and checks
`supersedes_selection`; the loop cannot observe the receiver while `fetch` runs. The worker
doc records the tradeoff ("The download runs here, so commands issued while it runs wait in
the channel"), but up to 30 s of delayed silence on a Stop is not an acceptable failure path.

**Fix sketch.** Take preview fetches off the command loop: a named helper thread fetches into
a one-slot result bound to a preload generation and enqueues a wake command; the worker
installs or discards that result on wake while still serving Stop/Pause/volume. The same seam
should cover the `SetDevice` restart and the Play download, which share the root cause. A
narrow first step that shrinks but does not close the window: drain queued commands before
starting a preload fetch and skip the fetch when a queued Stop or Play already supersedes it.


### A re-sign-in leaves the previous account's Albums, Songs, or search rows on screen (found by the security role 2026-12-12)

**Symptom.** When a browser sign-in replaces the stored `MusicKit` session with a different
account's, a child browse level or search result list that was already loaded keeps showing the
previous account's rows. The Artists list and the showing root flat list are refetched, but
`CurrentView::Songs` and `CurrentView::Albums` (and any active search, which also lives in the
shared songs buffer) are not, so the user signed in as B sees and can play, save, or append A's
songs until they navigate Back and reopen the level.

**Reproduce.** Load a non-empty Songs (or Albums) view under account A, then drive the panel's
flow as the browse-cache tests do: `Message::SignInAgain`, store account B's session with
`AppleMusicService::seed_session`, then `Message::SignInAgainFinished(Ok(()))`. Before the fix
`player.current_view` is still `CurrentView::Songs`, `player.songs.items` still holds A's rows,
and no songs fetch is issued; `session_ready_refetches_only_the_flat_list_showing`
(`src/ui/tests/library_view_tests.rs`) pins that a child stays as it was. The search variant is
the same with `search_active` set: the success arm's `flat` match is skipped for an active
search, so its result rows also survive.

**Cause.** `handlers::browse::sign_in::sign_in_again` clears the offline `browse_cache` and the
remote-playlist map before the flow, and reply binding drops any fetch that lands after the
session changes, but neither touches rows already stored in the `BrowseList` buffers.
`sign_in_again_finished(Ok)` then calls `handlers::browse::lists::session_ready`, whose `flat`
match refetches only the root flat views (and only when no search is active);
`CurrentView::Songs` and `CurrentView::Albums` fall through to `Task::none()`. Those buffers are
rendered directly by the browse view under the unchanged view, so they are a cross-account
information sink until the user leaves the level.

**Fix sketch.** On a successful session change, either reset a showing child/search to Artists
after clearing the shared `songs`/`albums` buffers, or reissue the child's origin fetch (Album,
Artist, All Albums, Recently Added, playlist, group, or search) against the new session. The
first is small but changes navigation after re-authentication; the second preserves the user's
place but must handle an origin row the new library no longer holds. Either way the fix needs a
test that starts with a loaded child/search under A, completes a sign-in to B, and proves A's
rows are neither shown nor reachable from the showing level. `docs/invariants.md`'s Settings
persistence / Browse reply freshness sections and `docs/usage.md`'s sign-in description should be
updated with the chosen behavior.


## Fixed

### A play committed while the boot's signed-out Recently Played restore was in flight was saved as the list's oldest (found in the latent-bug hunt) — fixed 2026-12-11 by the bugfix role

**Symptom.** With a saved signed-out `recently_played=` list, a song played while the boot's
resolve was still running landed at the list's *oldest* end instead of its newest whenever the
snapshot did not name that song's id, so the next save wrote the run's newest play as the
oldest — the persisted list came back inverted at that position.

**Reproduce.** Open Recently Played so the showing list names `song-3`, record a play of it
(`Message::TrackPlayed`, committed), then deliver `Message::RecentlyPlayedResolved` with the
seeded `song-2`/`song-1` rows answered: `played_songs.newest_first_ids()` reads
`["song-2", "song-1", "song-3"]` before the fix (see
`recently_played_resolved_keeps_a_play_committed_mid_restore_newest`,
`src/ui/tests/recently_played_tests.rs`).

**Cause.** `handlers::playback::recently_played_resolved` restored the snapshot with
`PlayedSongs::restore`, which only records the answered snapshot rows; a mid-restore play is
re-recorded newest by the walk only when the snapshot names its id, so a play the snapshot does
not name stayed beneath every restored row.

**Fix.** The handler snapshots the rows standing at reply time (the plays committed since the
boot — the resolve is the only non-live writer of the rows), restores the walk's answer, then
re-records the snapshot oldest first through the same `record`, so the mid-flight plays dedupe
onto their newest positions above the restored rows and the history cap applies throughout.
`docs/invariants.md`'s Signed-out Recently Played guarantee, Enforced by, and Pinned by name
the behavior and its test.

**Validation gap:** none — the new handler test reproduced the wrong newest-first order before
the fix and passes after it.

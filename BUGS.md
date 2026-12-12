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

### A re-sign-in success test expects a during-flow remote playlist id to survive while the security test requires the same id dropped (found by the improve role 2026-12-12)

**Symptom.** `cargo test --locked` fails in
`ui::tests::sign_in_tests::a_successful_re_sign_in_drops_the_snapshot_and_keeps_the_flow_save`:
after `Message::SignInAgainFinished(Ok(()))` it expects
`saved_playlist_remotes["Morning Drive"] == Some("playlist-9")`, but the map is empty. The
security regression test
`ui::tests::saved_list_remote_copy_tests::a_save_reply_landing_during_the_sign_in_flow_cannot_leave_the_old_remote_id`
requires that same during-flow id to be dropped, and passes. Both cannot pass.

**Reproduce.** `cargo test --locked -- a_successful_re_sign_in_drops_the_snapshot_and_keeps_the_flow_save`
(fails) and `cargo test --locked -- a_save_reply_landing_during_the_sign_in_flow_cannot_leave_the_old_remote_id`
(passes) on main's tip; the same failure reproduces with this run's code files reverted to `HEAD`.

**Suspected cause.** The security fix in `6a8f1f1d` made
`handlers::browse::sign_in::sign_in_again_finished`'s success arm clear
`saved_playlist_remotes` again, because a save reply landing while the old session is still
stored records the previous account's playlist id. The later robustness test in `6343532a` was
written to the opposite contract (the during-flow id survives). Its insertion also happens
before `seed_session`, so the id it expects to keep names the old account, not the new one.
The test expectation (or, if new-account ids recorded after `seed_session` must survive, the
handler's clear behind a session generation) is the place to fix this; the security behavior
currently wins in code and in the other test.

### A successful re-sign-in clears a mid-flow save's remote playlist id while a coverage test still requires it kept (found by the plan role 2026-12-12)

**Symptom.** `make check` is red on main: `ui::tests::sign_in_tests::a_successful_re_sign_in_drops_the_snapshot_and_keeps_the_flow_save`
panics at `src/ui/tests/sign_in_tests.rs:352` with `left: None, right: Some("playlist-9")`,
"the success must not restore the snapshot's older id over the flow's save"; it is the only
failing test in that run.

**Reproduce.** `cargo test --bin nostalgia a_successful_re_sign_in_drops_the_snapshot_and_keeps_the_flow_save`
fails on every run (three of three). The test sends `SignInAgain`, inserts
`saved_playlist_remotes["Morning Drive"] = "playlist-9"` before `seed_session`, then sends
`SignInAgainFinished(Ok(()))` and expects the id to still be there.

**Cause.** Two merged changes pin opposite behavior for the same success arm.
`2dbf6265f` (coverage) added that test and its pin; it models the id as a save made during the
flow that the new session should keep. `6a8f1f1dc` (security) then made the `Ok` arm of
`sign_in_again_finished` in `src/ui/handlers/browse/sign_in.rs` call
`saved_playlist_remotes.clear()`, because a reply that lands while the flow waits runs under the
previous session and its id names the previous account's playlist; its regression test is
`a_save_reply_landing_during_the_sign_in_flow_cannot_leave_the_old_remote_id` in
`src/ui/tests/saved_list_remote_copy_tests.rs`, and `docs/invariants.md` (the `## Saved playlists`
success paragraph) now states that a success clears the map again. Each branch passed `make check`
under the main that predated the other, so the merge left both tests in place and the suite red.

**Suggested fix.** Keep the security behavior and correct the stale test: rename
`a_successful_re_sign_in_drops_the_snapshot_and_keeps_the_flow_save` (and its pin in
`docs/invariants.md`) to the behavior main now promises — a success drops the snapshot *and* clears
a mid-flow save's id — and assert `saved_playlist_remotes` is empty plus the save point persists no
id, mirroring `a_save_reply_landing_during_the_sign_in_flow_cannot_leave_the_old_remote_id`. Do not
weaken `sign_in_again_finished`'s clear: the id was recorded under the previous account, so
keeping it would let an append, rename, or delete target that account's playlist. If the intended
behavior is instead to keep ids a save records after the new session is stored, that needs a
session-tagged record (epoch), not a blanket keep — a product call for the user, not a guess.

### `ui::tests::sign_in_tests::a_successful_re_sign_in_drops_the_snapshot_and_keeps_the_flow_save` fails on main, so `make check` exits 2 (found by the feature role 2026-12-12)

**Symptom.** On the current main tip, `make check` ends with
`test result: FAILED. 3303 passed; 1 failed` and the failure
`ui::tests::sign_in_tests::a_successful_re_sign_in_drops_the_snapshot_and_keeps_the_flow_save`
panics at `src/ui/tests/sign_in_tests.rs:352`: the success branch leaves
`saved_playlist_remotes["Morning Drive"]` as `None`, but the test expects
`Some("playlist-9")` — the id recorded by a save that landed during the re-sign-in flow.

**Reproduce.** `cargo test --locked -- a_successful_re_sign_in_drops_the_snapshot_and_keeps_the_flow_save`
fails deterministically; it is unrelated to any audio test change (the feature run moved
`src/audio/tests/worker.rs` preload tests only).

**Suspected cause.** `6a8f1f1d` (security) added `player.saved_playlist_remotes.clear()` to the
`Ok(())` arm of `sign_in_again_finished` in `src/ui/handlers/browse/sign_in.rs`, to drop ids a
during-flow save recorded under the previous account. That clear also drops the id the
`2dbf6265` (coverage) test pins as the new account's during-flow save, so the two merged
tests/guarantees disagree. Fix by deciding which id ownership the success arm keeps (or by
changing the pin and its `docs/invariants.md` guarantee to match the security behavior).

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

### The sign-in success re-clear drops a remote playlist id a save recorded during the flow, and its test pins the opposite (found by the dedupe role 2026-12-12)

**Symptom.** `make check` fails at `src/ui/tests/sign_in_tests.rs:352`:
`a_successful_re_sign_in_drops_the_snapshot_and_keeps_the_flow_save` expects
`saved_playlist_remotes["Morning Drive"]` to be `Some("playlist-9")` after a
successful re-sign-in, but the handler leaves it `None`.

**Reproduce.** `make test-one TEST=a_successful_re_sign_in_drops_the_snapshot_and_keeps_the_flow_save`
fails on main's tip (the test is unchanged by this run's dedupe edits).

**Cause.** Two merged commits disagree about a mid-flow save. `2dbf6265` added
the test: the success arm drops `saved_playlist_remotes_before_sign_in` and the
snapshot restore, while an id a save wrote during the flow survives. `6a8f1f1d`
then added `player.saved_playlist_remotes.clear()` to the `Ok` arm of
`sign_in_again_finished` (`src/ui/handlers/browse/sign_in.rs`) to drop ids the
previous account's session recorded while the flow waited — which also drops
the flow's save the test expects. Decide which behavior is intended; if the
security clear is, update the test's expectation and comment to match. Update
`docs/invariants.md` if its sign-in section pins either contract.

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

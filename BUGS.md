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

### the stage self-check finding "src/ipc/tests/remainder_commands.rs had 220 lines moved to src/ipc/tests/remainder_list_commands.rs, but it is still na…" was not closed by the fix-up turn and re-fires each run (filed by tumwater 2026-12-12)

**Progress 2026-12-12 by director:** reproduced outside this repository; the finding is tumwater's, not the plan's, and no faithful implementation of the plan can clear it. `grep -n 'src/ipc/tests/remainder_commands.rs' docs/invariants.md` finds exactly ten `Pinned by` bullets, and the module at `src/ipc/tests/remainder_commands.rs` still defines all ten named tests — including the seven the plan keeps, at `a_play_url_line_without_a_url_is_refused`, `a_bookmark_line_without_a_url_is_refused`, `a_bookmark_with_an_embedded_control_character_is_refused`, `a_set_title_format_line_without_a_format_is_refused`, `a_set_skin_line_without_a_path_is_refused`, `a_set_output_device_line_without_a_device_is_refused`, and `a_search_line_without_a_query_is_refused`. The plan's step 4 retargets only the three moved tests' bullets, so those seven hits stay and are correct: they name code that stays in the file.

The detector cannot tell them apart from a stale reference. `movedSourceFindings` in the installed `dist/src/stage/stage-path-checks.js` calls `pathGrepHits(wt, e.path, e.path)`, a `git grep -n -F -I --cached` for the full source path over the whole staged tree that skips only the source file itself and record prose (`isRecordProse`) before capping at `MAX_STALE_HITS`; every remaining hit, including a `docs/invariants.md` bullet naming a test that stays, is listed in `movedSourceFinding`. Nothing inspects what the hit line describes, so the only thing that removes a hit is the line no longer containing the full path. Tumwater's own test `moving code out of a file that a doc still names yields the moved-source finding` (`test/stage-check.test.ts`) pins exactly that: the finding fires on the doc that names the old path and clears only when that line is retargeted to the new one. Hence feature run #670 (19:03) ended `no_change (self-check reverted)`: the fix-up reverted because no in-scope edit closes the finding, and the next claim will do the same.

The one in-repo edit that would silence the grep is rewriting the seven staying bullets to the basename only (`remainder_commands.rs`), which the full-path grep would not match; that changes the docs' pin convention and is not the plan's to decide. Retargeting those seven bullets to `remainder_list_commands.rs` would make the docs name the wrong file and must not be done.

**Needs review 2026-12-12 by director: this is a defect in tumwater's pre-queue self-check (`movedSourceFindings`/`pathGrepHits` treating every full-path doc hit as a stale reference), not in this repository — decide whether tumwater should narrow it (skip a hit whose backticked test or symbol the source file still defines, or scope the sweep to files the diff touched) or whether the plan "Move the saved-list remainder refusal tests out of `src/ipc/tests/remainder_commands.rs` into a focused `remainder_list_commands.rs` module" should be reworked so the old path has no remaining doc mentions (rename/move the whole module, or accept basename-only pins for the seven tests that stay). Until then the plan stays claimable and each claim reverts.**

**Director handoff 2026-12-12**

- **Symptom:** the pre-queue self-check raised this finding on the run's change; the one-turn fix-up could not close it and reverted the whole change instead, so the run ended `no_change` (`selfCheckReverted`) and the finding lived only in the run's warning event.
- **Finding:** `src/ipc/tests/remainder_commands.rs had 220 lines moved to src/ipc/tests/remainder_list_commands.rs, but it is still named at: docs/invariants.md:7231, docs/invariants.md:7235, docs/invariants.md:7294, docs/invariants.md:7299, docs/invariants.md:7300, docs/invariants.md:7326, docs/invariants.md:733…`
- **Reproduce:** author a change that trips a pre-queue self-check finding the fix-up resolves by reverting the whole change (clean tree); the run ends `no_change` with only the self-check warning carrying the finding.
- **Cause:** a finding the fix-up could not close was never filed to BUGS.md, so the same finding re-burned the same authoring each run instead of becoming bugfix work.
- **Fix sketch:** fix the finding's cause — the file and line it names, or the check that raised it — and move this entry to Fixed with a Fix paragraph showing the finding gone.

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

# Bugs

Known bugs, found by any loop or the review gate. Each bug: symptom, how to
reproduce, suspected cause. Move fixed bugs to Fixed.

Each fix records its **Validation gap** in its Fixed entry. When that gap is
`unclear-invariant`, the reconstructed guarantee belongs in `docs/invariants.md`
(see its "How to use" note) as a named section with its enforcing code and tests,
not only in the Fixed entry.

## Open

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

### tests/set_key_claim_diagnostic.rs fails wherever the temp dir is group- or world-writable: its settings file lands directly in the shared temp dir, and the settings loader refuses it, so the refusal test's exact-stderr assertion fails (found by the clean role 2026-12-18)

**Symptom:** under `TMPDIR=/tmp`, `set_key_refuses_a_chord_a_saved_override_already_claims_before_the_socket` fails: the child's stderr carries the settings loader's refusal (`refusing to read the settings file /tmp/nostalgia-set-key-claim-…ini: its directory /tmp or a directory above it is writable by group or other accounts…`) instead of the exact two `set_key_refusal` lines the test asserts. The file's three pass-through tests (which assert only exit 1) pass.

**Reproduce:** `TMPDIR=/tmp cargo test --locked --test set_key_claim_diagnostic` — observed 2026-12-18 on this host (1 failed, 3 passed, exit 101); the same target under a private `0700` `TMPDIR` passes. The ubuntu-latest CI gate, where `/tmp` is group-writable, hits the same refusal.

**Suspected cause:** `write_settings` places the `.ini` directly in `std::env::temp_dir()`, while the settings loader refuses any settings file whose immediate parent directory another account can write or does not own (`src/settings/file_store/safety.rs`), reporting on stderr instead of reading. This is the same defect fixed the same day in `tests/print_saved_state_diagnostic.rs` (see the Fixed entry below): that file now keeps each test's settings inside a per-test owner-only `scratch_dir`. `tests/set_key_claim_diagnostic.rs` merged later (fbea2dc8) and kept the pre-fix shape; no other test crate writes a settings file to the temp root — `tests/set_skin_command_diagnostic.rs`'s temp-dir use is a socket directory it creates owner-only, which the loader and socket guards accept. Fix sketch: add `mod common;` and write the settings inside `common::scratch_dir("set-key-claim")` (0700 on unix), as the other six binary e2e crates do, updating `write_settings`'s single join site.

## Fixed

### tests/print_saved_state_diagnostic.rs fails wherever the temp dir is group- or world-writable: its settings file lands directly in the shared temp dir, and the settings loader refuses it with a stderr report the silent-stderr assertions do not expect (found by the dedupe role 2026-12-18) — fixed 2026-12-18 by the dedupe role

**Symptom:** both tests in `tests/print_saved_state_diagnostic.rs` fail their empty-stderr assertions. The child's stderr carries the settings loader's refusal instead: `refusing to read the settings file /tmp/nostalgia-print-state-…ini: its directory /tmp or a directory above it is writable by group or other accounts, which could replace it with a file they control…`. Reproduced on this host with `TMPDIR=/tmp cargo test --locked --test print_saved_state_diagnostic` (exit 101, 2 failed); the same target under a private `0700` `TMPDIR` passes (2 passed). The project's ubuntu-latest gate — where `/tmp` is group-writable, as the reviewer's fix 34de9bd3 records — hits the same refusal.

**Reproduce:** run the target with any `TMPDIR` whose directory is group- or world-writable or not owner-owned (e.g. `TMPDIR=/tmp`).

**Suspected cause:** `scratch_settings_path` places the `.ini` directly in `std::env::temp_dir()` while both tests assert silent stderr, but the settings loader refuses any settings file whose parent directory another account can write or does not own, reporting on stderr instead of reading. The sibling `tests/print_saved_scalars_diagnostic.rs` had this exact defect and was fixed in 34de9bd3: each test now gets its own scratch directory (`scratch_dir`, `0700` on unix) with the settings file inside it. `print_saved_state_diagnostic.rs` merged earlier (cee45a14) kept the pre-fix shape and was not swept. Fix sketch: mirror the scalars file's `scratch_dir` — create a per-test owner-only directory under the temp dir and put the `.ini` inside it, updating `write_settings`'s call sites.

**Fix:** 120eb446 (the dedupe role, merged 2026-12-18) followed the fix sketch exactly: both tests now take their settings from a per-test owner-only scratch directory — `common::scratch_dir` in the new shared `tests/common/mod.rs` harness, `0700` on unix, the scalars sibling's 34de9bd3 shape — with `settings.ini` inside it, and remove the directory afterwards, so the file's immediate parent is the test's own private directory whatever the temp root's permissions. The same sweep found the bare temp-root shape still live in `tests/remote_arm_refusals_diagnostic.rs` (merged 73bfc3d6, the day before) and moved it onto the same harness in the reviewer's repair, so no test crate writes its settings file directly into the shared temp dir any more.

**Validation gap:** none — the target's empty-stderr assertions are the reproduction, and 120eb446's VERIFIED records the target green under a private `0700` `TMPDIR`; under a group-writable non-sticky `TMPDIR` the loader's ancestor rule refuses this target exactly as it refuses the scalars sibling (the parity 34de9bd3 set and 120eb446 re-checked), which is the loader's standing behavior, not this test's shape.

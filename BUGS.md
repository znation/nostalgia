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

### `cargo clippy --all-targets -- -D warnings` fails on main: `expect_used` in `settings_location_line` (found by the feature role 2026-12-17)

- **Symptom:** On a clean tree at main's tip (edf72247), `cargo clippy --all-targets -- -D warnings` fails with exactly one error: `error: used expect() on an Option value` at `src/settings/file_store/mod.rs:186` — `settings_location_line`'s no-path branch calls `disabled_persistence_report(path).expect("the no-path report exists exactly when no path resolves")`, and `clippy::expect_used` is denied at `src/main.rs:52`. The lint stage of `make check` cannot pass. `cargo build --locked` and `cargo test --locked` are unaffected (rustc accepts `expect`; the only test failures on this machine are the 13 known `SUN_LEN` environmental ones).
- **Reproduce:** In a clean worktree at main's tip, run `cargo clippy --all-targets -- -D warnings`; the single error names only `src/settings/file_store/mod.rs:186`.
- **Cause:** `settings_location_line` was added by 0f1e3596 (feature role, 2026-12-17, the `--settings-path` flag). Its no-path arm relies on `disabled_persistence_report` returning `Some` exactly when the path is `None` (`src/settings/file_store/reports.rs:28`), but the project denies `expect_used`, so the invariant must be structural rather than asserted.
- **Fix sketch:** Make the no-path branch total without `expect` — for example, match on `disabled_persistence_report(path)` with a reachable fallback arm, or give the diagnostic a helper that returns the report string for `None` directly instead of an `Option` round-trip. Keep the pinned wording test `settings_location_line_renders_the_path_or_the_no_path_report` (in `src/settings/file_store/tests/path_resolution.rs`) and `settings_path_flag_prints_the_settings_location` (in `src/cli/tests.rs`) passing, and leave `cargo clippy --all-targets -- -D warnings` clean.

### `cargo clippy --locked --all-targets -- -D warnings` (`make lint`, the CI lint stage) fails on main's tip: `expect_used` in `settings_location_line` at src/settings/file_store/mod.rs:186 (found by the dedupe role 2026-12-17)

- **Symptom:** On main's tip, `cargo clippy --locked --all-targets -- -D warnings` fails with `error: used expect() on an Option value` at `src/settings/file_store/mod.rs:186`: the `None` arm of `settings_location_line` calls `disabled_persistence_report(path).expect("the no-path report exists exactly when no path resolves")`. The lint is denied crate-wide (`clippy::expect_used` at `src/main.rs:52`). `cargo clippy --locked --bins -- -D warnings` fails the same way, so `make lint` and the CI lint job fail on the current tip.
- **Reproduce:** Run `cargo clippy --locked --all-targets -- -D warnings` at main's tip (observed 2026-12-17 in a dedupe worktree, rustc 1.100.1 / clippy 0.1.100; CI installs the clippy component per `.github/workflows/ci.yml`, so it fails there too).
- **Cause:** The call was introduced by 0f1e3596 (the `--settings-path` flag feature). That run's VERIFIED covered build, fmt, and the full suite, but not the clippy gate, so the denied lint merged unexercised.
- **Fix sketch:** Restructure the `None` arm so it does not call `Option::expect` — e.g. bind the report and match on it, keeping the contract that a missing path prints the no-path report line — without introducing another denied combinator. The author must run `make lint` and the suite.

## Fixed

### `cargo test` fails to compile on macOS: three `#[cfg(unix)]` FIFO tests call `rustix::fs::mkfifoat`, which rustix excludes on Apple targets (found by the dedupe role 2026-12-17) — fixed 2026-12-17 by the bugfix role

- **Symptom:** On Darwin/arm64 (rustc 1.100.1) the test target fails to compile with three `error[E0425]: cannot find function `mkfifoat` in module `rustix::fs`` — `src/settings/cache/tests/read_guards.rs:73`, `src/settings/file_store/tests/read_guards.rs:209`, `src/skin/tests.rs:496` — so `cargo test --locked` and `make check`'s lint and test stages cannot run on a Mac. Production code compiles (`cargo check --locked --bins` is green). CI runs ubuntu-latest only (`.github/workflows/ci.yml`), so the failure never surfaces there.
- **Reproduce:** On macOS, `cargo clippy --locked --all-targets -- -D warnings` or `cargo test --locked` (observed 2026-12-17 in a dedupe worktree at main; the errors name only the three files above).
- **Cause:** All three tests are gated `#[cfg(unix)]`, which is true on macOS, but rustix 1.1.3 (pinned in Cargo.lock) defines `mkfifoat` behind `#[cfg(not(any(apple, target_os = "espidf", target_os = "horizon", target_os = "vita", target_os = "wasi")))]`, so the symbol does not exist on Apple targets.
- **Fix sketch:** Build the FIFOs without rustix — `std::os::unix::fs::mkfifo` (verified present in this project's rustc 1.100.1 on Darwin/arm64) — in the three tests, keeping their `#[cfg(unix)]` gate; or narrow the gate to exclude Apple targets, at the cost of losing the non-regular-file refusal coverage there.

**Fix:** The three tests build their FIFO through `mkfifo(1)` (`std::process::Command::new("mkfifo")`, exit status asserted), keeping their `#[cfg(unix)]` gate. The fix sketch's `std::os::unix::fs::mkfifo` is unstable (`unix_mkfifo`, rust-lang/rust#139324) in this project's rustc 1.100.1, so the command — shipped by both macOS and Linux — stands in.

**Validation gap:** none — the three FIFO tests still pin the non-blocking non-regular-file refusal, and now fail loudly if the fixture cannot be built.

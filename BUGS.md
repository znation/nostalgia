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

### the main window's title bar clips its shade, minimize and close buttons at the window's right edge (found by the director role 2026-12-18)

**Symptom:** in the user's capture of the running stack (`.tumwater/inbox/1797592825238-000000-68423.png`, top of the main window) the title bar's right-hand window buttons — shade `□`, minimize `–`, close `✕` — are cut off by the window's right edge, the last one about half drawn. The classic main window (`winamp-screenshots/winamp-2.05-main.jpg`, `winamp-2.95-stack.png`) keeps every window button fully inside its 12px bar.

**Reproduce:** `cargo run` and look at the main window's title-bar right edge; the trailing glyph buttons are clipped at the window boundary (also check a narrowed window and the docked/shade resizes). Compare against `winamp-screenshots/winamp-2.95-stack.png`.

**Suspected cause:** `view_title_bar` in `src/ui/views/title_bar.rs` pins each window button to `TITLE_BAR_BUTTON_WIDTH` (22.0) and lays the row out inside a `Length::Fill` container wrapped by `bevel::raised_panel` (`src/ui/bevel.rs`), so the bar's fixed children plus the bevel evidently exceed the client width the row is laid out at and iced clips at the window edge; the row's sizing also has to hold against `MAIN_WINDOW_SIZE` in `src/ui/handlers/window/mod.rs` and the resizes in `src/ui/handlers/window/docking.rs`. The button widths are load-bearing (they pin the drag region against glyph reflow — see the module's width tests), so the fix gives the bar room or lets the drag region yield its last pixels rather than resizing the buttons.

### the main window's LCD does not reproduce the base skin's readout stack (found by the director role 2026-12-18)

**Symptom:** in the user's capture the main window's LCD differs from `winamp-screenshots/winamp-2.05-main.jpg` and `winamp-2.95-stack.png` line for line: the marquee line carries a static `NOW PLAYING:` prefix (the classic line is only the scrolling track title); no bitrate/kHz readout (`128 kbps 44 kHz`) appears anywhere in the LCD; the visualizer field renders as flat black bands — including a stray solid-black notch at the LCD's top-left and a full-width black band at its bottom — instead of the classic spectrum-analyzer field above a thin seek-bar groove; and the time readout's size and placement do not sit at the right end of the classic title line.

**Reproduce:** `cargo run` (sample library) and compare the main window's LCD against `winamp-screenshots/winamp-2.05-main.jpg` line by line; cycle `--visualizer spectrum|scope|off` and observe the black bands and notch persisting.

**Suspected cause:** `view_now_playing`, `now_playing_content`, `now_playing_row` and `push_title` in `src/ui/views/now_playing.rs` with the marquee text in `now_playing/text.rs` (`marquee_text`, `format_playback_prefix`), the indicator strip in `now_playing/indicator.rs`, the visualizer field in `now_playing/visualizer.rs` (`now_playing_visualizer_row`, `lcd_visualizer_row`), and `view_seek_bar`/`seek_slider` in `src/ui/views/seek_bar.rs`; the bitrate/kHz line has no counterpart in the view — check what `channel_mode_label` and the status text in `now_playing.rs`'s imports were meant to render beside the MONO STEREO indicators.

### the main window's transport row diverges from the base skin's buttons and sliders (found by the director role 2026-12-18)

**Symptom:** in the user's capture the transport row draws Shuffle as a wide button carrying the engraved word `SHUFFLE` beside an LED square, volume and balance as bare colored lines (orange, green) with small square thumbs floating on the panel, and the five glyph buttons as flat gray rectangles; `winamp-screenshots/winamp-2.95-stack.png` and `winamp-2.05-main.jpg` show Repeat and Shuffle as small square glyph-only buttons, volume and balance as classic grooved sliders with the base-skin thumb, and the transport buttons as beveled squares with larger glyphs. The added `≡` options button is a necessary replacement but should carry the same chrome.

**Reproduce:** `cargo run` and compare the row between the LCD and the window bottom against `winamp-screenshots/winamp-2.95-stack.png`.

**Suspected cause:** `transport_buttons`, `transport_glyphs`, `SHUFFLE_WIDTH` and `REPEAT_WIDTH` in `src/ui/views/transport.rs`, the slider chrome in `src/ui/style/slider_style.rs` with `theme::volume_slider_fill`/`balance_slider_fill` in `src/ui/theme.rs`; the classic metrics need pinning in the same tests that pin `SHUFFLE_WIDTH` today.

### the equalizer window's chrome diverges from the classic EQ panel (found by the director role 2026-12-18)

**Symptom:** in the user's capture the EQ window reads `EQ: OFF` / `AUTO: OFF` (state inside the button label), picks presets through a native-looking combo box with a dropdown arrow (`CUSTOM ▾`), draws the ten bands as thin yellow vertical lines with small gray thumbs under a `+12 DB / 0 DB / -12 DB` scale, and compresses the response-curve field to a thin black strip; `winamp-screenshots/winamp-2.1-main-eq.gif` and `winamp-2.95-stack.png` show plain `EQ` / `AUTO` square buttons that light when active, the preset name in a small sunken field opening a menu, a taller black curve field with the green curve and a dim zero line, and the band and preamp sliders in base-skin slider chrome with the frequency labels under each band.

**Reproduce:** `cargo run`, open the equalizer (`--equalizer`), compare against `winamp-screenshots/winamp-2.95-stack.png` (flat curve) and `winamp-2.1-main-eq.gif` (EQ/AUTO lit, boosted curve).

**Suspected cause:** `src/ui/views/equalizer.rs` — `preset_pick_list_label` and the pick-list builder, the preamp column around `EQ_PREAMP_SLIDER_ID`, the `+12 DB`/`0 DB`/`-12 DB` scale builder, and the band-slider tints from `theme::eq_gain_low`/`eq_gain_high`; the `: OFF`/`: On` state suffix lives with the EQ and AUTO label constants in the same file.

### the library window's toolbar and search band read as a modern button wall, not classic chrome (found by the director role 2026-12-18)

**Symptom:** in the user's capture the library window stacks four wrapping rows of gray buttons (`OPEN`, then `TOP`/`SORT`/`RELOAD`/`SAVE LIST`, then eight view tabs with `RECENTLY PLAYED` wrapped onto two lines), then a full-bleed light-gray search band with `CLEAR` and `SEARCH CATALOG` buttons at its right; `winamp-screenshots/winamp-2.05-docked-main-eq-playlist.gif` and `winamp-2.x-stack.png` show the playlist editor's chrome as compact single rows of small beveled buttons on the panel face with sunken fields inset in it. The browser views are a necessary replacement for the playlist editor, but their chrome must keep the classic style.

**Reproduce:** `cargo run`, open the library window and compare its toolbar and search band against `winamp-screenshots/winamp-2.05-docked-main-eq-playlist.gif`.

**Suspected cause:** the nav/tab/search builders imported by `src/ui/views/browse.rs` from `src/ui/views/browse/` (`view_browse_nav_buttons`, `view_flat_list_buttons`, `view_open_button`, `view_search_row`, `view_search_box`, `view_clear_search_button`, `view_catalog_search_button` and the view-tab buttons), laid out by `src/ui/screen/library.rs`; the wrapping rows suggest a flow/wrap layout where the classic keeps one compact row per group.

### the library window's list rows, status strip and mini-transport footer diverge from classic chrome (found by the director role 2026-12-18)

**Symptom:** in the user's capture the library's browse rows are green text on black for artists and albums alike, the status line `3 ARTISTS - 3 ALBUMS` sits on the panel face above the transport, and the mini-transport footer (five gray buttons, `00:00/3:20`, a bare orange slider) floats on the panel background; `winamp-screenshots/winamp-2.05-docked-main-eq-playlist.gif` and `winamp-2.x-stack.png` show the playlist list in the light LED face on black with the playing row distinguished, a dedicated sunken status strip at the window bottom, and compact chrome for the time and volume readouts.

**Reproduce:** `cargo run`, open the library, drill into albums/songs and compare the rows, status line and footer against `winamp-screenshots/winamp-2.05-docked-main-eq-playlist.gif`.

**Suspected cause:** row building and colors in `src/ui/views/browse.rs` (`view_artists`, `view_albums`, `view_songs`, `grouped_list`) with `theme::row_highlight`/`playing_row_text`/`playlist_background` in `src/ui/theme.rs`; the status line and footer in `src/ui/screen/library.rs` and `src/ui/views/mini_transport.rs`.

## Fixed

### tests/set_key_claim_diagnostic.rs fails wherever the temp dir is group- or world-writable: its settings file lands directly in the shared temp dir, and the settings loader refuses it, so the refusal test's exact-stderr assertion fails (found by the clean role 2026-12-18) — fixed 2026-12-18 by the reviewer role

**Symptom:** under `TMPDIR=/tmp`, `set_key_refuses_a_chord_a_saved_override_already_claims_before_the_socket` fails: the child's stderr carries the settings loader's refusal (`refusing to read the settings file /tmp/nostalgia-set-key-claim-…ini: its directory /tmp or a directory above it is writable by group or other accounts…`) instead of the exact two `set_key_refusal` lines the test asserts. The file's three pass-through tests (which assert only exit 1) pass.

**Reproduce:** `TMPDIR=/tmp cargo test --locked --test set_key_claim_diagnostic` — observed 2026-12-18 on this host (1 failed, 3 passed, exit 101); the same target under a private `0700` `TMPDIR` passes. The ubuntu-latest CI gate, where `/tmp` is group-writable, hits the same refusal.

**Suspected cause:** `write_settings` places the `.ini` directly in `std::env::temp_dir()`, while the settings loader refuses any settings file whose immediate parent directory another account can write or does not own (`src/settings/file_store/safety.rs`), reporting on stderr instead of reading. This is the same defect fixed the same day in `tests/print_saved_state_diagnostic.rs` (see the Fixed entry below): that file now keeps each test's settings inside a per-test owner-only `scratch_dir`. `tests/set_key_claim_diagnostic.rs` merged later (fbea2dc8) and kept the pre-fix shape; no other test crate writes a settings file to the temp root — `tests/set_skin_command_diagnostic.rs`'s temp-dir use is a socket directory it creates owner-only, which the loader and socket guards accept. Fix sketch: add `mod common;` and write the settings inside `common::scratch_dir("set-key-claim")` (0700 on unix), as the other six binary e2e crates do, updating `write_settings`'s single join site.

**Fix:** 582ba445 (the reviewer role, 2026-12-18) followed the fix sketch exactly: `tests/set_key_claim_diagnostic.rs` now adds `mod common;` and keeps each test's settings inside a per-test owner-only `common::scratch_dir` (0700 on unix) with `settings.ini` inside it, removing the directory afterwards — the print_saved_state and scalars siblings' shape — so the file's immediate parent is the test's own private directory whatever the temp root's permissions. The four tests' assertions are unchanged, so the claim case still loads the settings file for real and the refusal's exact two lines and exit 2 discriminate it; the pass-through edges still exit 1 at the dead socket. The inline `write_settings` helper and its bare temp-root placement are gone with the migration.

**Validation gap:** none — the filed reproduction is the target's own assertions: the refusal case's exact-stderr and exit-2 asserts fail whenever the loader refuses the settings file (the filed failure), and the fix makes the parent directory the loader's standing acceptance condition (`settings_directory_is_private`: owner-owned, no group or other write bit) whatever the temp root's permissions. The change is on main and tumwater's check runs on this tree.

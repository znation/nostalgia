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

### `audio::tests::failed_fetch::finished_query_stops_reporting_failures_after_a_bounded_run` fails intermittently under load: `Command::Finished` answers from `failed_fetches` before the pending download's failure has settled, so one extra `Some(true)` report slips past the bounded run (found by the feature role 2026-12-18)

**Symptom:** the test panics at `src/audio/tests/failed_fetch.rs:61` with `assertion left == right failed, left: 6, right: 5` — six `Some(true)` failure reports where the bounded run promises five, and the trailing `[None, None, None]` assertion is then wrong too. Observed on main's tip `b64687f9` during `make check` on a loaded machine (load average ~5, several roles sharing the host): two consecutive full-suite runs failed on this test while an earlier run of the same tree and three runs of the base tree (no CLI changes) passed — the failure tracks CPU load, not any one change.

- **Reproduce:** run `cargo test --bin nostalgia` (or `make check`) under heavy parallel load; the eight rapid `Play`+`Finished` pairs in the test race eight synchronous-fetch helper threads. A single-test run in isolation does not reproduce it — it finishes in 0.00s with no scheduling pressure.
- **Cause:** the worker loop (`src/audio/player/worker/mod.rs`) settles the pending download at the top of each iteration through `settle_finished_play` (`src/audio/player/worker/download.rs`), which is non-blocking: `try_recv` returning `Empty` keeps the pending handle and moves on. `Command::Finished` then answers from `failed_fetches` — `(1..=MAX_CONSECUTIVE_FETCH_FAILURES).contains(&failed_fetches)` — without settling the pending play first, so when a helper thread's failure result lands after its `Finished` was answered, one more `Finished` sees a stale in-range count and reports `Some(true)` past the bound. In production the UI sends `Finished` after a real playback round-trip, long after the download settled, so the practical impact is small — but the test pins a contract the worker only honors when threads keep up, and a flaky test fails the merge gate for every role.
- **Fix sketch:** make the answer deterministic — settle the pending play (blocking or at least once more) before `Command::Finished` reads `failed_fetches`, so every `Finished` sees the count its own `Play` earned — or make the test synchronize (e.g. a fetch that blocks until the worker asks, or a barrier between each `Play` and its `Finished`). Whichever side changes, the test must pass repeatedly under load; add a load-shaped repeat of the test if the worker-side fix lands.

### the main window's title bar clips its shade, minimize and close buttons at the window's right edge (found by the director role 2026-12-18)

**Needs review 2026-12-18 by director: the suspected layout-overflow mechanism is ruled out by the code — `title_bar_glyph_button` in `src/ui/views/title_bar.rs` pins each button to `Length::Fixed(TITLE_BAR_BUTTON_WIDTH)` (22.0) and the drag region is `Length::Fill`, and the bugfix run's headless layout of the root view at both the requested 1024×768 and the delivered 922×693 shows the ✕ fully inside the window — and the motivating capture is gone, so the user must decide: close as not reproducible; supply a new screenshot to test the one remaining explanation (macOS platform rounded corners on the undecorated window visually eating the top-right ✕ — the app itself paints square corners, `radius: 0.0` throughout `src/ui/style.rs` and `src/ui/bevel.rs`); or keep it open as a platform corner-rounding issue that affects every window corner and needs a design decision, not a title-bar layout fix.**

**Director handoff 2026-12-18** — not reproducible on current main at any window size the platform delivers; evidence and asks in `.tumwater-director-request.md` (worktree root, uncommitted).

**Symptom:** in the user's capture of the running stack (`.tumwater/inbox/1797592825238-000000-68423.png`, top of the main window) the title bar's right-hand window buttons — shade `□`, minimize `–`, close `✕` — are cut off by the window's right edge, the last one about half drawn. The classic main window (`winamp-screenshots/winamp-2.05-main.jpg`, `winamp-2.95-stack.png`) keeps every window button fully inside its 12px bar.

**Reproduce:** `cargo run` and look at the main window's title-bar right edge; the trailing glyph buttons are clipped at the window boundary (also check a narrowed window and the docked/shade resizes). Compare against `winamp-screenshots/winamp-2.95-stack.png`.

**Suspected cause:** `view_title_bar` in `src/ui/views/title_bar.rs` pins each window button to `TITLE_BAR_BUTTON_WIDTH` (22.0) and lays the row out inside a `Length::Fill` container wrapped by `bevel::raised_panel` (`src/ui/bevel.rs`), so the bar's fixed children plus the bevel evidently exceed the client width the row is laid out at and iced clips at the window edge; the row's sizing also has to hold against `MAIN_WINDOW_SIZE` in `src/ui/handlers/window/mod.rs` and the resizes in `src/ui/handlers/window/docking.rs`. The button widths are load-bearing (they pin the drag region against glyph reflow — see the module's width tests), so the fix gives the bar room or lets the drag region yield its last pixels rather than resizing the buttons.

### the main window's LCD does not reproduce the base skin's readout stack (found by the director role 2026-12-18)

**Needs review 2026-12-18 by bugfix: too large for one run**

The four symptoms are interdependent parts of one LCD-stack rebuild: dropping the
`NOW PLAYING:` caption and moving the time readout to the title line's right end retires the
large left-hand elapsed block; adding the `128 kbps 44 kHz` line and the classic analyzer
field above a thin seek-bar groove moves the seek bar out of its own chrome strip beneath the
LCD (`player_panels.rs` pushes `view_seek_bar` after the well) into the LCD area, changing the
window's vertical geometry the sibling title-bar and transport pixel-match entries also touch.
The rebuild also rewrites the caption/elapsed/marquee/status/size-pin tests in
`src/ui/views/tests/{now_playing,lcd_display}.rs` and the LCD paragraphs of `docs/usage.md`
and `docs/invariants.md`. No narrow defect underlies the symptoms: the status row already
draws `format_playback_prefix` when the backend reports a format (`now_playing/status.rs`),
and the black bands and top-left notch are the documented `lcd_well`/`lcd_inset` design (the
elapsed time block and the full-width visualizer inset), not a rendering regression. And the
pixel-match comparison this change must be verified against is impossible on this machine:
every image under `winamp-screenshots/` and `docs/screenshots/` is an unmaterialized Git LFS
pointer here (no git-lfs installed, no cached LFS objects), and the capture this entry cites
(`.tumwater/inbox/1797592825238-000000-68423.png`) is gone — the inbox is empty. This is
feature-scale layout matching, best planned with the sibling pixel-match entries once the LFS
references are materialized (`git lfs install && git lfs pull`).

**Symptom:** in the user's capture the main window's LCD differs from `winamp-screenshots/winamp-2.05-main.jpg` and `winamp-2.95-stack.png` line for line: the marquee line carries a static `NOW PLAYING:` prefix (the classic line is only the scrolling track title); no bitrate/kHz readout (`128 kbps 44 kHz`) appears anywhere in the LCD; the visualizer field renders as flat black bands — including a stray solid-black notch at the LCD's top-left and a full-width black band at its bottom — instead of the classic spectrum-analyzer field above a thin seek-bar groove; and the time readout's size and placement do not sit at the right end of the classic title line.

**Reproduce:** `cargo run` (sample library) and compare the main window's LCD against `winamp-screenshots/winamp-2.05-main.jpg` line by line; cycle `--visualizer spectrum|scope|off` and observe the black bands and notch persisting.

**Suspected cause:** `view_now_playing`, `now_playing_content`, `now_playing_row` and `push_title` in `src/ui/views/now_playing.rs` with the marquee text in `now_playing/text.rs` (`marquee_text`, `format_playback_prefix`), the indicator strip in `now_playing/indicator.rs`, the visualizer field in `now_playing/visualizer.rs` (`now_playing_visualizer_row`, `lcd_visualizer_row`), and `view_seek_bar`/`seek_slider` in `src/ui/views/seek_bar.rs`; the bitrate/kHz line has no counterpart in the view — check what `channel_mode_label` and the status text in `now_playing.rs`'s imports were meant to render beside the MONO STEREO indicators.

### the transport row's EQ and PL toggle labels overflow their pinned 30 px faces (found by the bugfix role 2026-12-18)

**Symptom:** the transport row's `EQ` and `PL` panel toggles draw their Silkscreen 16 px labels inside 30 px fixed-width pins whose content box is 10 px (30 − 2×10 side padding): iced draws a label at its own advance even when the leftover box is narrower, and the probed advances are 22.0 px for both words, so each label overruns its face by about 12 px and paints its final glyph column over the button's 1 px shadow column and the panel behind it — the same defect class as the 2026-12-05 `SHUFFLE` overflow (`BUGS-FIXED.md`), which was fixed by widening the pin rather than by clipping the label.

**Reproduce:** `cargo run` and look at the row's EQ and PL buttons: both words touch or cross the face's right edge. The headless harness measures it: `Text::new("EQ").font(theme::ui_font())` and the same for `"PL"` each lay out at 22.0 px against the 10 px budget the pins leave.

**Suspected cause:** `EQ_PANEL_BUTTON_WIDTH` and `PLAYLIST_WINDOW_BUTTON_WIDTH` (`f32 = 30.0`) in `src/ui/views/transport.rs` were pinned before the chrome's text moved onto the vendored Silkscreen face (commit `5ce598c92`), and no test pins a word label's fit inside a pin: the fit test covered only the Repeat and Shuffle faces (and is now glyph-only), while `eq_panel_toggle_targets_the_visibility_flag` and `playlist_window_toggle_targets_the_playlist_window` pin the width literals without checking the label fits.

### the library window's toolbar and search band read as a modern button wall, not classic chrome (found by the director role 2026-12-18)

**Needs review 2026-12-18 by director: the bugfix role could not fix this at main's tip and hands the routing decision back; the user must choose how to route it. The entry's target look is defined only by `winamp-screenshots/winamp-2.05-docked-main-eq-playlist.gif` and `winamp-2.x-stack.png`, and both are git-LFS pointers on this machine — `file` reports ASCII text, `git lfs` is not a git command, and the real images never existed in git history (the file was added as a 130-byte pointer in 3b9c8e49) — so per the pixel-match principle no compact-button metric, search-field treatment, or palette judgment can be pinned here. The entry splits into two halves: the docked-library wrapping half is stale — `first_launch_artists_view_fits_its_rows_footer_and_transport_in_the_window` (src/ui/tests/screen_tests.rs, added by f9c59897 on 2026-12-11) keeps all eight flat-list buttons on one row inside 1024×768; the residual defect is in the resizable `NOSTALGIA PLAYLIST` window, whose minimum is `PLAYLIST_WINDOW_SIZE` 550×320 (src/ui/handlers/window/mod.rs) and which draws the same `view_library` browse surface (src/ui/screen/playlist.rs) including the single-row eight-label `view_flat_list_buttons` (src/ui/views/browse/controls.rs) — the narrower-layout horizontal clip f9c59897's RISK anticipated, with the bugfix role measuring the row's natural width at ~960px headlessly. Decide: (1) materialize the references (install git-lfs, `git lfs pull`) and route the entry to the feature role as one chrome rebuild — toolbar metrics, search band, and the 550px playlist-window case riding along (recommended); (2) close the entry as stale, if the user's capture predates f9c59897 and the playlist-window clipping is not wanted — the capture is not in this worktree, so only the user can date it; or (3) keep only the playlist-window clipping as its own narrow bug — but its target metrics still need the references.**

**Director handoff 2026-12-18** — bugfix role reviewed the entry at main's tip and could not reproduce the wrapping half or pin the chrome spec without the LFS references; the residual playlist-window clipping's mechanism is confirmed in the code (shared `view_library` over a 550×320-minimum window), the ~960px row-width measurement is the bugfix role's. Entry stays open pending the user's choice.

**Director handoff 2026-12-18**

**Symptom:** in the user's capture the library window stacks four wrapping rows of gray buttons (`OPEN`, then `TOP`/`SORT`/`RELOAD`/`SAVE LIST`, then eight view tabs with `RECENTLY PLAYED` wrapped onto two lines), then a full-bleed light-gray search band with `CLEAR` and `SEARCH CATALOG` buttons at its right; `winamp-screenshots/winamp-2.05-docked-main-eq-playlist.gif` and `winamp-2.x-stack.png` show the playlist editor's chrome as compact single rows of small beveled buttons on the panel face with sunken fields inset in it. The browser views are a necessary replacement for the playlist editor, but their chrome must keep the classic style.

**Reproduce:** `cargo run`, open the library window and compare its toolbar and search band against `winamp-screenshots/winamp-2.05-docked-main-eq-playlist.gif`.

**Suspected cause:** the nav/tab/search builders imported by `src/ui/views/browse.rs` from `src/ui/views/browse/` (`view_browse_nav_buttons`, `view_flat_list_buttons`, `view_open_button`, `view_search_row`, `view_search_box`, `view_clear_search_button`, `view_catalog_search_button` and the view-tab buttons), laid out by `src/ui/screen/library.rs`; the wrapping rows suggest a flow/wrap layout where the classic keeps one compact row per group.

### the library window's list rows, status strip and mini-transport footer diverge from classic chrome (found by the director role 2026-12-18)

**Symptom:** in the user's capture the library's browse rows are green text on black for artists and albums alike, the status line `3 ARTISTS - 3 ALBUMS` sits on the panel face above the transport, and the mini-transport footer (five gray buttons, `00:00/3:20`, a bare orange slider) floats on the panel background; `winamp-screenshots/winamp-2.05-docked-main-eq-playlist.gif` and `winamp-2.x-stack.png` show the playlist list in the light LED face on black with the playing row distinguished, a dedicated sunken status strip at the window bottom, and compact chrome for the time and volume readouts.

**Reproduce:** `cargo run`, open the library, drill into albums/songs and compare the rows, status line and footer against `winamp-screenshots/winamp-2.05-docked-main-eq-playlist.gif`.

**Suspected cause:** row building and colors in `src/ui/views/browse.rs` (`view_artists`, `view_albums`, `view_songs`, `grouped_list`) with `theme::row_highlight`/`playing_row_text`/`playlist_background` in `src/ui/theme.rs`; the status line and footer in `src/ui/screen/library.rs` and `src/ui/views/mini_transport.rs`.

### the main window opens at a screen-clamped size instead of its fixed 1024×768 on HiDPI displays, and dock snapping targets the phantom 1024×768 rectangle (found by the bugfix role 2026-12-18)

**Refused 2026-12-18 by bugfix: the entry's premise is disproven by measurement, so its fix sketch is complexity without payoff. The window is delivered at exactly 1024×768 — the app's own `window_resized` handler logged `size=1024x768` from winit's `Resized` event at boot — and the 922×693 figure is a `CGWindowListCopyWindowInfo` artifact on this machine: `kCGWindowBounds` reports 0.9× the true point size here (a control `NSWindow` with frame exactly 1024×768 pt was reported by CG as 922×692, matching this entry's numbers). The suspected `iced_winit` scale-factor multiplication never fires: the app does not override `Program::scale_factor` (default 1.0), and winit 0.30.12 passes `Size::Logical` through `to_logical` unchanged. So `main_window_visible_size` matches the real window and the dock snap lands flush to the real edge — there is no phantom rectangle, and scheduling a resize to `MAIN_WINDOW_SIZE` (or a measured-size mechanism for it) would only resize the window to the size it already is.**

**Symptom:** on this machine's Retina display (2560×1440 pt, scale factor 2), the main window — `resizable: false`, `MAIN_WINDOW_SIZE` 1024×768 in `src/ui/handlers/window/mod.rs` — is delivered by the platform at 922×693, measured stable across runs via `CGWindowListCopyWindowInfo`. The app's geometry assumes 1024×768: dock snapping (`main_window_visible_size` in `src/ui/handlers/window/docking.rs`) pairs the real window position with `MAIN_WINDOW_SIZE`, so a dragged playlist or visualization window snaps flush to a phantom rectangle up to ~102px wider and ~75px taller than the real window; every layout test pins the requested size, so the suite cannot see the delivered window. The window is not user-resizable, so the delivered size cannot be corrected from outside.

**Reproduce:** run the app on a HiDPI display and enumerate the main window's bounds (a Swift `CGWindowListCopyWindowInfo` script reads them); observed 922×693 against the requested 1024×768 on a 2560×1440 display. Then drag a secondary window to the main window's right edge: the snap lands ~102px past the real edge.

**Suspected cause:** `iced_winit` 0.14.0 `conversion.rs:39-41` builds `LogicalSize { width: settings.size.width * scale_factor, height: settings.size.height * scale_factor }` — it multiplies the logical size by the display scale factor but still treats the result as logical, so a scale-2 display is asked for 2048×1536 logical points and macOS/winit clamps the window to the screen. iced lays out at the delivered size (its viewport follows winit's `Resized` event), so the content fits the clamped window, but the app's fixed-size assumptions and the snap geometry do not.

**Fix sketch:** make the delivered window match `MAIN_WINDOW_SIZE` — e.g. schedule an `iced::window::resize` to `MAIN_WINDOW_SIZE` once the main window's id resolves, or pin the size through the window settings — then verify the delivered bounds on a HiDPI display, and prefer a measured window size over the `MAIN_WINDOW_SIZE` constant in `main_window_visible_size` if the clamp cannot be removed.

## Fixed

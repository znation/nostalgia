# Fixed bugs

Fixed bugs, newest first, moved here by tumwater from BUGS.md's `## Fixed`. This file
only grows: search it with grep, or read one entry by its line range. Never read it whole.

## Fixed

### `music_kit_auth::tests::server::the_pending_list_is_capped_without_displacing_an_accepted_connection` fails nondeterministically under load: the single accept pass after a slot frees assumes the queued extra connection is already visible (found by the bugfix role 2026-12-19) — fixed 2026-12-19 by the bugfix role

**Symptom:** during the load probe that reproduced the expired-connection flake (two nice'd CPU burners, four 30k-iteration accept-visibility probes, and two parallel full-suite runs), the test failed with `assertion left == right failed — left: 63, right: 64` (`src/music_kit_auth/tests/server.rs:257`): after `pending.remove(0)` freed a slot, the one `accept_pending` pass that must take on the extra client waiting in the kernel's queue ended empty, leaving the list one short of the cap. The same run failed the expired-connection test, now fixed; this test was not reproduced standalone.

**Reproduce:** run the full suite under synthetic load (CPU burners plus parallel full-suite runs). A sequence probe repeating the test's exact steps under load showed the mechanism: after `connect` returns, a non-blocking `accept` can still report `WouldBlock` because the kernel has not queued the connection yet ("pass empty, direct accept WouldBlock").

**Suspected cause:** the same single-pass flaw as the fixed expired-connection entry: `accept_pending` never waits and its contract leaves an unqueued connection for the next pass, but this test's pass after freeing the slot assumes the extra connection is visible immediately. The fill loop above it (`while pending.len() < MAX_PENDING_CONNECTIONS`) already retries; only the post-free pass needs the wait.

**Fix sketch:** bound the wait by the existing 5s deadline — re-take passes until the extra connection arrives, rather than assuming one pass sees everything queued. The `accept_until_pending` helper added with the expired-connection fix waits "until non-empty"; generalizing it to "until the expected count" would serve this test too.

**Fix.** The test-only `accept_until_pending` helper (`src/music_kit_auth/tests/server.rs`) is generalized from "until non-empty" to "until the pending list holds the expected count", still bounded by the flow's deadline, and the capped-list test's post-slot-free wait now runs through it with `MAX_PENDING_CONNECTIONS` as the expected count — so the wait re-takes accept passes until the queued extra connection becomes visible instead of assuming one pass sees it. The new `the_cap_wait_takes_passes_until_the_expected_count_arrives` test injects the invisibility deterministically (every pass starts with an empty report; handovers land only on the second and fourth calls): it fails against the pre-fix "until non-empty" wait ("left: 1, right: 2" — watched, the cap-flake shape) and passes with the count loop. After the fix, 30 solo runs of the capped test plus two parallel full-module runs under two nice'd burners all pass, and the full suite is green. No production code changed.

**Validation gap:** real-run-needed — standalone runs never reproduced the flake (the filing's load probe — two burners, sequence probes, parallel full-suite runs — did), so confirming the bug took a real contention run; the new regression test now pins the wait deterministically without load.

### `music_kit_auth::tests::server::an_expired_connection_is_dropped_even_when_its_request_has_arrived` fails nondeterministically under full-suite load: its first accept pass never waits, so a connection the kernel has not queued yet leaves `pending` empty (found by the feature role 2026-12-19) — fixed 2026-12-19 by the bugfix role

**Symptom:** during a feature run's `make check`, the test failed with `assertion left == right failed: the connection must be taken on first — left: 0, right: 1` (`src/music_kit_auth/tests/server.rs:330`): `accept_pending(&listener, &mut pending, deadline, Duration::ZERO)` returned having taken on no connection, so the expired-connection drop it was about to pin never ran. The same suite passed the test in the two other full `make check` runs of the same change and in three standalone runs (`cargo test --locked --bin nostalgia -- … --exact`, 3/3 ok), so the failure is load-dependent, not a code regression: the run's change (a `--clear-cache` artwork-tier extension) touches no music_kit_auth code.

**Reproduce:** not reproduced standalone — the test passed 3/3 in isolation and in 2 of 3 full runs. The failing run was a full parallel suite (3818 tests in ~7s) on a shared machine. Reproduction likely needs the same contention: run the suite, or a loop of this test alongside load, until it fires.

**Suspected cause:** the test's first `accept_pending` pass never waits: the listener is non-blocking and `accept_pending_with` (`src/music_kit_auth/server.rs`) returns `Ok(())` at the first `WouldBlock`, bounded by `MAX_ACCEPTS_PER_PASS` with no deadline loop — the 5s `deadline` only caps per-connection budgets. The test assumes the client's just-completed `connect` is visible to that non-blocking accept on the first pass; under extreme load the pass can end with `pending` empty (a `WouldBlock` on the first call, or a transient-error retry window), and the assert fires. The exact trigger — accept-queue visibility vs. a transient-error edge — needs reproduction to pin.

**Fix sketch:** make the test's wait deterministic without weakening its intent (a zero per-connection budget must still make the accepted connection expired): loop `accept_pending` until `pending` is non-empty or the existing 5s deadline expires (re-calling is safe — it takes whatever the kernel has queued), or give the first pass a bounded blocking wait. Pin the fix so the pass cannot end empty while the deadline holds.

**Fix.** Reproduced first: under synthetic contention (two nice'd CPU burners, a probe repeating the test's exact sequence at 30k iterations, and parallel full-suite runs) the test failed with the filed assertion verbatim, and the probe pinned the mechanism — after `connect` returns, a non-blocking `accept` can still report `WouldBlock` because the kernel has not queued the connection yet ("pass empty, direct accept WouldBlock"). The fix follows the sketch: a test-only `accept_until_pending` helper (`src/music_kit_auth/tests/server.rs`) re-takes accept passes until `pending` is non-empty or the 5s deadline expires — the same re-taking the production loop does each round — and the test's wait now runs through it with its `Duration::ZERO` budget, so the accepted connection is still expired at acceptance. The new `the_accept_wait_takes_passes_until_a_connection_arrives` test injects the empty first pass deterministically (the first accept call reports `WouldBlock`, the second hands over a connected stream): it fails with a single pass ("left: 0, right: 1", watched) and passes with the loop. After the fix, 200 solo runs under burners and a loaded full-suite run all pass. The production loop needed no change: an empty pass is its normal, documented behavior.

**Validation gap:** real-run-needed — the standard suite alone did not reproduce it (10 loaded full-suite runs with the pre-fix test all passed), so confirming the flake took a real contention run (CPU burners, parallel suite runs, and the sequence probe); the new regression test now pins the wait without load.

### the main window opens at a screen-clamped size instead of its fixed 1024×768 on HiDPI displays, and dock snapping targets the phantom 1024×768 rectangle (found by the bugfix role 2026-12-18) — closed 2026-12-19 by the director role: premise disproven by measurement; no defect exists

**Closed 2026-12-19 by the director role: the bugfix role's 2026-12-18 refusal note records that the entry's premise was disproven by measurement — the window is delivered at exactly 1024×768 (the app's own `window_resized` handler logged `size=1024x768` from winit's `Resized` event at boot), and the 922×693 figure is a `CGWindowListCopyWindowInfo` artifact on this machine (a control `NSWindow` with frame exactly 1024×768 pt was reported by CG as 922×692). The suspected `iced_winit` scale-factor multiplication never fires: the app does not override `Program::scale_factor` (verified 2026-12-19: no `scale_factor` override exists anywhere in `src/`), so `main_window_visible_size` matches the real window and no phantom rectangle exists. The entry is therefore closed as not-a-defect rather than routed to bugfix: its fix sketch would only resize the window to the size it already is — complexity without payoff, not a feature to plan — and no user decision is needed, so no question is surfaced. A **Refused** note is reserved for a product or design decision that is the user's to make, so the refusal note is replaced by this closure; the entry's as-filed symptom, reproduce steps, suspected cause and fix sketch are kept above for the record.**

**Symptom:** on this machine's Retina display (2560×1440 pt, scale factor 2), the main window — `resizable: false`, `MAIN_WINDOW_SIZE` 1024×768 in `src/ui/handlers/window/mod.rs` — is delivered by the platform at 922×693, measured stable across runs via `CGWindowListCopyWindowInfo`. The app's geometry assumes 1024×768: dock snapping (`main_window_visible_size` in `src/ui/handlers/window/docking.rs`) pairs the real window position with `MAIN_WINDOW_SIZE`, so a dragged playlist or visualization window snaps flush to a phantom rectangle up to ~102px wider and ~75px taller than the real window; every layout test pins the requested size, so the suite cannot see the delivered window. The window is not user-resizable, so the delivered size cannot be corrected from outside.

**Reproduce:** run the app on a HiDPI display and enumerate the main window's bounds (a Swift `CGWindowListCopyWindowInfo` script reads them); observed 922×693 against the requested 1024×768 on a 2560×1440 display. Then drag a secondary window to the main window's right edge: the snap lands ~102px past the real edge.

**Suspected cause:** `iced_winit` 0.14.0 `conversion.rs:39-41` builds `LogicalSize { width: settings.size.width * scale_factor, height: settings.size.height * scale_factor }` — it multiplies the logical size by the display scale factor but still treats the result as logical, so a scale-2 display is asked for 2048×1536 logical points and macOS/winit clamps the window to the screen. iced lays out at the delivered size (its viewport follows winit's `Resized` event), so the content fits the clamped window, but the app's fixed-size assumptions and the snap geometry do not.

**Fix sketch:** make the delivered window match `MAIN_WINDOW_SIZE` — e.g. schedule an `iced::window::resize` to `MAIN_WINDOW_SIZE` once the main window's id resolves, or pin the size through the window settings — then verify the delivered bounds on a HiDPI display, and prefer a measured window size over the `MAIN_WINDOW_SIZE` constant in `main_window_visible_size` if the clamp cannot be removed.

### the main window's title bar clips its shade, minimize and close buttons at the window's right edge (found by the director role 2026-12-18) — fixed 2026-12-19 by the bugfix role

**Needs review 2026-12-19 by director: the bugfix role retested at main's tip and still cannot reproduce or observe the clipping, and its analysis holds against the code — `view_title_bar` in `src/ui/views/title_bar.rs` lays a Row of fixed-width children (the 18px `M` button plus three 22px window buttons, 84px total) beside a `Length::Fill` drag region, so at the size winit actually delivers — 1024×768, per the app's own `Resized` event — the ✕ button sits flush to the right edge with its glyph ink ~6px inside and the row cannot overflow at any width; the main window is `resizable: false` (`src/ui/mod.rs`) and the shade resize keeps the width (`shade_target_size` in `src/ui/handlers/window/main_window.rs`), so no narrowed live state exists, and the headless `layout_capture` probes down to 100px find the glyph fully drawn. The entry's 922×693 "delivered size" premise is disproven as a `CGWindowListCopyWindowInfo` reporting artifact (a control NSWindow at exactly 1024×768 pt was reported 922×692). The user's capture — the only evidence — is gone from `.tumwater/inbox/`, screen capture is blocked (no Screen Recording permission), and the macOS corner radius is not queryable, so the two remaining mechanisms — server-side rounded-corner clipping vs. a capture-tool crop at the distorted geometry — are indistinguishable here. One geometric fact tilts the balance: at the platform-default ~10pt macOS corner radius the corner clip removes only the ✕ bevel's top rows, not the glyph (its ink is ~6px inside the edge and ~10px below the corner, inside the 10pt quarter-circle); a half-drawn glyph would need a ≳20–25pt radius, which is not the default — tilting toward the capture-artifact explanation, unproven without a measurement. The user must decide: (1) settle it with new evidence — a full-screen (not window-snapped) re-capture on a healthy machine state, or grant the harness Screen Recording permission so the live window can be measured, or confirm with their own eyes that the live window clips the buttons; (2) if corner clipping is accepted without measurement, decide the inset margin and whether deviating from the classic flush-edge chrome is acceptable (the `winamp-screenshots/` references are LFS pointers, so pixel-match cannot be verified here), pinned by a spec test; or (3) close the entry as unverifiable. Recommendation: ask for (1)'s full-screen re-capture first — cheapest and decisive; if it shows the buttons intact, close under (3).**

**Progress 2026-12-18 by director: the user reconfirmed this on the current build and supplied the new screenshot the 2026-12-18 needs-review note asked for (`.tumwater/inbox/1797660901368-000000-20566.png`): the main window's top bar shows its trailing window-button group cut at the window's right edge, the last glyph half drawn. The user's direction is that the issue stands, so the hold is lifted and the entry stays open: bugfix should retest against this capture — the macOS rounded-corner explanation, and the bar's 12px/8px/22px stock against the main window's 16-24px content stock (see the "docked stack mixes three pixel scales" entry) — at the width the platform actually delivers, not only at the requested 1024×768. The earlier headless layouts (✕ inside at 922×693 and 1024×768) remain headless evidence and do not rule out clipping at the delivered HiDPI window width.**

**Director handoff 2026-12-18** — supersedes the morning handoff; retested per the Progress note above and the clipping is still not reproducible, and the entry's delivered-width premise is now disproven: the platform delivers exactly 1024×768, and the 922×693 figure in this entry's history is a `CGWindowListCopyWindowInfo` reporting distortion (geometry scaled 0.9× around the screen center — a control borderless `NSWindow` with AppKit frame exactly 1024×768 pt was reported 922×692, and in one run CG said 922×693 while the app's own winit `Resized` said 1024×768). At the true size the headless layout and a pixel color-map probe show the ✕ glyph fully drawn 6px inside the right edge (ink x=1014–1018 at width 1024; the ✕ button's bevel at 1022–1023), and the button row tracks the edge at every width down to 100px — the suspected layout overflow cannot occur (fixed children total 84px, drag region `Fill`). The retest could not examine the user's capture (`.tumwater/inbox/` is empty — both inbox PNGs are gone) and this machine denies screen capture (no Screen Recording permission), so the two remaining mechanisms — macOS rounded-corner clipping at the top-right corner (the corner radius is unmeasurable here), or the user's capture tool cropping with the distorted geometry — cannot be told apart on this machine. Asks in `.tumwater-director-request.md` (worktree root, uncommitted).

**Symptom:** in the user's capture of the running stack (`.tumwater/inbox/1797592825238-000000-68423.png`, top of the main window) the title bar's right-hand window buttons — shade `□`, minimize `–`, close `✕` — are cut off by the window's right edge, the last one about half drawn. The classic main window (`winamp-screenshots/winamp-2.05-main.jpg`, `winamp-2.95-stack.png`) keeps every window button fully inside its 12px bar.

**Reproduce:** `cargo run` and look at the main window's title-bar right edge; the trailing glyph buttons are clipped at the window boundary (also check a narrowed window and the docked/shade resizes). Compare against `winamp-screenshots/winamp-2.95-stack.png`.

**Suspected cause:** `view_title_bar` in `src/ui/views/title_bar.rs` pins each window button to `TITLE_BAR_BUTTON_WIDTH` (22.0) and lays the row out inside a `Length::Fill` container wrapped by `bevel::raised_panel` (`src/ui/bevel.rs`), so the bar's fixed children plus the bevel evidently exceed the client width the row is laid out at and iced clips at the window edge; the row's sizing also has to hold against `MAIN_WINDOW_SIZE` in `src/ui/handlers/window/mod.rs` and the resizes in `src/ui/handlers/window/docking.rs`. The button widths are load-bearing (they pin the drag region against glyph reflow — see the module's width tests), so the fix gives the bar room or lets the drag region yield its last pixels rather than resizing the buttons.


**Fix.** The clipping is vertical, not horizontal: at the true 1024×768 the button row tracks the right edge at every width (the 2026-12-18 handoff probes), but the pixel paint lands the `□`/`–`/`✕` ink at — or past — the 12px bar's bottom bevel: iced measures a pixel-font `Text` inside a `Button` with a degenerate ~2px height and the renderer paints the glyph ink a few pixels below that box, so at size 8 the strokes end on the bar's last face row (the user's capture shows the close glyph half drawn; the headless paint read ink rows 9..12 over face rows 2..11). Wrapper levers (container height/alignment, column spacers, `line_height`, button padding) left the painted ink unmoved or destroyed the glyph; the one lever that kept the chrome and moved the ink is size: `TITLE_BAR_WINDOW_GLYPH_SIZE` is now 5 — probed per size, 8 and 6 still end on the face's last row while 5 keeps a clean margin row with dark ink — and the `M` keeps the letterform's native 8 under a new `TITLE_BAR_MENU_GLYPH_SIZE`. The shared `title_bar_glyph_button` feeds the shade, playlist, and visualization bars too, so all four bars carry the fix.

**Validation gap:** none — the headless pixel paint reproduced the clipped rows exactly as the user's capture showed them (glyph ink ending on the bar's bottom bevel), failing the new `title_bar_window_button_glyphs_draw_inside_the_bar_face` test at size 8 ("button 0 ink rows 9..11 outside face 2..11") and passing at size 5.

### the equalizer's response-curve band fills the panel width while the band slider row below it occupies only the left part, so the curve's guides miss the sliders (found by the director role 2026-12-18) — fixed 2026-12-18 by the bugfix role

**Symptom:** in the user's capture the EQ window's black response-curve band spans nearly the whole panel width, while the preamp slider sits at the left edge and the ten band sliders with their frequency labels (`60`…`16K`) occupy only about the left 40% of that width: the curve's vertical band guides fall at different x positions than the sliders beneath them, and the curve's right ~60% has no sliders under it. The classic EQ keeps the curve directly above the band row at the same width (`winamp-screenshots/winamp-2.95-stack.png`; LFS pointer on this machine).

**Reproduce:** `cargo run`, open the equalizer window at any width, and compare the curve band's x-range with the band slider row's x-range.

**Suspected cause:** the response-curve rows are built at `Length::Fill` width with `RESPONSE_CURVE_HEIGHT`-tall segments (`src/ui/views/equalizer.rs`, the curve widget), while the band row assembles `eq_slider_column`/`preamp_column` columns that carry no fill width and lay out left-aligned, so the two widths diverge as the panel widens. Give the curve the band row's width (or the row the curve's) in one place; `src/ui/views/tests/equalizer.rs` pins the current Fill-width curve behavior and moves with the change.

**Fix.** The curve's width hint was the divergence: iced's `Column::push` turns a `Length::Fill` child hint into a Fill-width parent (`Shrink.enclose(Fill)` is `Fill`), so the curve's fill hint stretched its band column — and with it the panel — while the band row kept its natural width. The ten band columns now share one pinned width (`EQ_BAND_COLUMN_WIDTH`, the widest label's advance plus slack), making the band row the constant `BAND_ROW_WIDTH`, and the curve's plot — both the `LazyRow`'s unbuilt hint and the built element's own width — pins to that same width, so the two x-ranges are equal by construction at any panel width. The preamp column keeps its natural width; its `Preamp` label must not clip.

**Validation gap:** none — the layout harness reproduced the divergence exactly as filed (curve spanning [152, 1000] over a band row ending at 506 at a 1000 px limit); the new `response_curve_spans_exactly_the_band_row_underneath_it` test fails with the pre-fix Fill widths ("the curve ends on the last band column, not past the row: 1000 vs 506.0") and passes with the fix.

### main's `make check` stops at its docs step: the intra-doc link `[`refresh_saved_playlist_rows`]` in `src/ui/handlers/browse/row_drag.rs:134` does not resolve (found by the feature role 2026-12-18) — fixed 2026-12-18 by the bugfix role

**Symptom:** at main's tip (2c528a12), `make check`'s `docs` step — `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps` — fails with `error: unresolved link to refresh_saved_playlist_rows --> src/ui/handlers/browse/row_drag.rs:134` as its only error, and `make check` runs `docs` before `test`, so the suite's result never prints. Every role's `make check` stops here, blocking end-to-end gate verification of any change; `cargo build --locked`, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` (exit 0, no failures) all pass at the same tip.

**Reproduce:** at main's tip, run `make check` or `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps` — the single error above. The link exists identically in `git show main:src/ui/handlers/browse/row_drag.rs`.

**Suspected cause:** the doc comment on the saved-list row drag's drop handler links `[`refresh_saved_playlist_rows`]`, but that item is a `pub(super)` fn in `src/ui/handlers/browse.rs`, not imported into the `row_drag` module's scope (the code at `row_drag.rs:172` calls it as `super::refresh_saved_playlist_rows`); rustdoc resolves a bare intra-doc link only against items in scope. The feature role's lesson L10 covers exactly this shape: an item that is not `pub(crate)` fails even via a full path, and the established remedy is a plain code span. The link arrived with e8b8f748 (drag-to-reorder of saved-list rows).

**Fix sketch:** replace `[`refresh_saved_playlist_rows`]` at `src/ui/handlers/browse/row_drag.rs:134` with the plain code span `` `refresh_saved_playlist_rows` ``, then verify `make check` exits 0 end to end. One line, test-only effect none — the docs step is the only consumer of the link's resolvability.

**Fix.** No code change in this run — the entry is stale: b11328f2 (ci role, merged 2026-12-18) had already replaced the `[`refresh_saved_playlist_rows`]` link with the plain code span at `src/ui/handlers/browse/row_drag.rs:134`. Verified both directions at main's tip (578534db): restoring the bracketed link in-file made `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps` fail twice consecutively with `error: unresolved link to refresh_saved_playlist_rows --> src/ui/handlers/browse/row_drag.rs:134:7` (exit 101); reverting the file (`git checkout`) left the same command exit 0. The worktree is clean after the revert; no new code.

**Validation gap:** none — the docs gate reproduced the failure exactly as filed, both before and after the fix.

### main's tip fails `make check` at its docs step: a broken intra-doc link in `src/ui/handlers/browse/row_drag.rs` (found by the dedupe role 2026-12-18) — fixed 2026-12-18 by the ci role's b11328f2, before this entry's filing

**Symptom:** on a clean main tip (2c528a12, verified with `git stash -u` plus a re-run), `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps` fails: `error: unresolved link to `refresh_saved_playlist_rows` --> src/ui/handlers/browse/row_drag.rs:134`. `make check` runs its docs step with that flag, so it aborts before the test steps and no role can show a green `make check` at main's tip. A plain `cargo doc --locked --no-deps` exits 0 — the warning is only fatal under the gate's flag.

**Reproduce:** `git stash -u` on a clean worktree of main's tip, then `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps`.

**Suspected cause:** the `drop_saved_list_row` doc comment added by e8b8f748 (the saved-list drag feature) links `[`refresh_saved_playlist_rows`]`, but that function is not imported into `row_drag.rs`'s scope — the code calls it as `super::refresh_saved_playlist_rows` — and intra-doc links resolve against items in scope.

**Fix sketch:** qualify the link (`[`super::refresh_saved_playlist_rows`]`) or import the function, then confirm `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps` exits 0 and `make check` clears its docs step.

**Fix.** No code change in this run — b11328f2 (tumwater ci, merged 2026-12-18) already changed the doc comment at src/ui/handlers/browse/row_drag.rs:134 from the `[`refresh_saved_playlist_rows`]` link to a plain code span. Verified at main's tip (163917ac) per the stale-entry procedure, with no new code: restoring the pre-fix link in-file made `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps` fail verbatim (`error: unresolved link to `refresh_saved_playlist_rows` --> src/ui/handlers/browse/row_drag.rs:134`, exit 101) on two consecutive runs; restoring the file with `git checkout` (b11328f2's fix back in place) leaves the same command exiting 0.

**Validation gap:** none — the gate's own docs step reproduced the failure verbatim with the pre-fix link restored in-file (two consecutive runs) and exits 0 at the tip with b11328f2's fix in place.

### main's test target does not compile: three `view_songs` call sites in src/ui/views/tests/browse_list.rs miss parameters the signature has (found by the organize role 2026-12-18) — fixed 2026-12-18 by the bugfix role

**Symptom:** `cargo clippy --locked --all-targets` (and any `cargo test`) fails on main's tip with three `error[E0061]`s, all calling `view_songs` (`src/ui/views/browse.rs:175`, 15 parameters): `src/ui/views/tests/browse_list.rs:296` supplies 13 arguments — missing `noted: BTreeSet<String>` and `note_revision: u64`; the calls at `:730` and `:764` supply 14 — each missing the trailing `row_drag_active: bool`. Until this compiles, no role can verify a change through the test suite; `cargo build --locked`, `cargo fmt --check`, and `cargo doc` still pass because they do not compile `#[cfg(test)]` code.

**Reproduce:** `make check` on main's tip — it fails at the `lint` stage with exactly these three errors (observed 2026-12-18 on the organize run's worktree at main's tip).

**Suspected cause:** two merged features widened `view_songs` without updating every test call site: bb771c98 (trailing ` N` note marker) added `noted`/`note_revision` and missed the `:296` call, 470c551d (drag-to-reorder) added `row_drag_active` and missed the `:730`/`:764` calls. The merge gate's build does not compile the test target, so the breakage merged unnoticed; the ci role's full-job run on main's tip is the gate that should catch it.

**Fix sketch:** add the missing arguments at the three call sites, matching the neighboring calls in the same file (the `:730` call already passes `noted.clone(), 0, false, None, None` and needs only the trailing `false`; the `:764` call passes `noted, 1, false, None, None` and likewise needs the trailing `false`; the `:296` call needs an empty `BTreeSet::new()` and `0` in the `noted`/`note_revision` slots unless the test's intent says otherwise), then run the full suite.

**Fix:** updated the three call sites in `src/ui/views/tests/browse_list.rs` to the 15-parameter `view_songs` signature: the drag-toggle test's view closure gained `BTreeSet::new()` and `0` for `noted`/`note_revision`, and the note-marker test's two calls each gained the trailing `false` for `row_drag_active`. Verified both directions: before the fix `cargo test --locked --no-run` failed with exactly the three documented E0061s; after it `cargo test --locked` passes with exit 0 — including the two tests carrying the fixed calls — and `cargo clippy --locked --all-targets -- -D warnings`, `cargo build --locked`, and `cargo fmt --check` are clean. The dedupe role's duplicate filing of the same defect remains under ## Open for the steward to merge.

**Validation gap:** none — the suite reproduced it: the test target's own compilation failed with the three documented E0061 errors before the fix and passed after.

### main's tip fails to compile the test target: three `view_songs` calls in `src/ui/views/tests/browse_list.rs` supply 13 or 14 arguments against its 15-parameter signature, so `cargo test` fails tree-wide (found by the dedupe role 2026-12-18) — fixed 2026-12-18 by the bugfix role

**Symptom:** on main's tip (7f7fa01a), `cargo test --locked` fails before any test runs: `rustc` E0061 at three call sites in `src/ui/views/tests/browse_list.rs` — the call at line 296 misses `noted: BTreeSet<String>` and `note_revision: u64`, the one at line 730 misses one argument, and the one at line 764 misses argument #15 (`row_drag_active: bool`) — while `view_songs` in `src/ui/views/browse.rs` (line 175) takes 15 parameters. The bin target itself builds; only the test target is broken, so every role's `cargo test` verification is blocked tree-wide.

**Reproduce:** on main's tip, `cargo test --locked` (or `cargo clippy --locked --all-targets`); observed `error[E0061]: this function takes 15 arguments but 13 arguments were supplied` (and two 14-argument variants) pointing at `src/ui/views/tests/browse_list.rs:296`, `:730`, and `:764`.

**Suspected cause:** both `470c551d` (drag-to-reorder, which added `row_drag_active`) and `bb771c98` (the ` N` note marker, which added `noted`/`note_revision`) touched `src/ui/views/browse.rs` and `src/ui/views/tests/browse_list.rs`, yet the merged tip's test file still carries calls that do not match the merged signature — the tip's test-file state looks like a merge resolution that kept stale call sites. `bb771c98`'s own VERIFIED claimed a green suite, so the breakage likely entered at merge time rather than on the feature branch.

**Fix sketch:** update the three call sites to the 15-parameter signature, taking each missing argument's value from the neighboring updated calls in the same file (a `BTreeSet::new()`/`0` for the note arguments where the test does not exercise notes, `false` for `row_drag_active` where it does not), then confirm `cargo test --locked` compiles and passes; also confirm `cargo clippy --locked --all-targets -D warnings` is clean again.

**Fix:** updated the three call sites in `src/ui/views/tests/browse_list.rs` to the 15-parameter signature — inserted `BTreeSet::new(), 0` for `noted`/`note_revision` in the drag-toggle test and `false` for `row_drag_active` in all three, matching the neighboring updated calls.

**Validation gap:** none — the suite reproduced the failure directly (three E0061 compile errors), and after the fix the full `cargo test --locked` suite compiles and passes.

### main's test target does not compile: three `view_songs` call sites in src/ui/views/tests/browse_list.rs miss parameters the signature has (found by the organize role 2026-12-18) — fixed 2026-12-18 by the bugfix role

**Symptom:** `cargo clippy --locked --all-targets` (and any `cargo test`) fails on main's tip with three `error[E0061]`s, all calling `view_songs` (`src/ui/views/browse.rs:175`, 15 parameters): `src/ui/views/tests/browse_list.rs:296` supplies 13 arguments — missing `noted: BTreeSet<String>` and `note_revision: u64`; the calls at `:730` and `:764` supply 14 — each missing the trailing `row_drag_active: bool`. Until this compiles, no role can verify a change through the test suite; `cargo build --locked`, `cargo fmt --check`, and `cargo doc` still pass because they do not compile `#[cfg(test)]` code.

**Reproduce:** `make check` on main's tip — it fails at the `lint` stage with exactly these three errors (observed 2026-12-18 on the organize run's worktree at main's tip).

**Suspected cause:** two merged features widened `view_songs` without updating every test call site: bb771c98 (trailing ` N` note marker) added `noted`/`note_revision` and missed the `:296` call, 470c551d (drag-to-reorder) added `row_drag_active` and missed the `:730`/`:764` calls. The merge gate's build does not compile the test target, so the breakage merged unnoticed; the ci role's full-job run on main's tip is the gate that should catch it.

**Fix sketch:** add the missing arguments at the three call sites, matching the neighboring calls in the same file (the `:730` call already passes `noted.clone(), 0, false, None, None` and needs only the trailing `false`; the `:764` call passes `noted, 1, false, None, None` and likewise needs the trailing `false`; the `:296` call needs an empty `BTreeSet::new()` and `0` in the `noted`/`note_revision` slots unless the test's intent says otherwise), then run the full suite.

**Fix:** duplicate filing of the entry directly above — the same three call sites, the same E0061 breakage. The bugfix role's fa818067 (this tree's tip) applied the fix sketch: `BTreeSet::new(), 0` in the `noted`/`note_revision` slots of the drag-toggle call (now line 296) and the trailing `row_drag_active: false` on the two noted-marker calls (now lines 732 and 767), each argument landing in the slot its type names against `view_songs`'s 15-parameter signature at `src/ui/views/browse.rs:175`. The entry is archived here rather than left open for a fix that has already shipped; no separate code change was needed.

**Validation gap:** none — the same fix closes both filings: all three call sites now match the signature, and the bugfix run's `cargo test --locked` and `cargo clippy --locked --all-targets -D warnings` results recorded in the entry above cover this tree.

### main's tip fails to compile the test target: the 0b29f0e7 reviewer fix dropped `print_actions_flag_prints_the_action_names`'s closing brace in `src/cli/tests.rs` (found by the coverage role 2026-12-18) — fixed 2026-12-18 by the bugfix role

**Symptom:** `cargo test --locked` (and `make check`, and the `ci.yml` job that mirrors it) fails to compile the `nostalgia` bin test target: `error: this file contains an unclosed delimiter --> src/cli/tests.rs:2303:3`, the unclosed delimiter being `fn print_actions_flag_prints_the_action_names` at `src/cli/tests.rs:1516`. No test in the tree runs; the crate is bin-only, so every test target is blocked.

**Reproduce:** on main's tip, run `cargo test --locked` — the bin test target fails before any test runs. `cargo build --locked` (the declared check) passes, because it does not compile test code.

**Cause:** the reviewer fix 0b29f0e7 replaced the literal `CliAction::ExtraArgument { .. }` block in `print_actions_flag_prints_the_action_names` with `assert_extra_argument(&["--print-actions", "extra"]);`, but the removed block carried the function's closing `}` (the diff's `-}` line) and the replacement did not restore it. The function body now runs into the next `#[test]`.

**Fix sketch (ci lane — main-tip repair):** add the missing `}` after the `assert_extra_argument(&["--print-actions", "extra"]);` call (src/cli/tests.rs:1518), then confirm `cargo test --locked` compiles and `print_actions_flag_prints_the_action_names` passes.

**Fix (2026-12-18):** already fixed by b4f69f11 (tumwater dedupe run), which merged before this run: its commit message names restoring the closing brace of `print_actions_flag_prints_the_action_names` that 0b29f0e7's diff dropped, and its diff adds exactly that `}` line. Verified at main's tip (1562183f) with no new code: deleting that one brace in-file reproduces the entry's failure verbatim (`error: this file contains an unclosed delimiter`, bin test target blocked), and restoring it (git checkout) leaves `cargo test --locked --no-run` compiling and `print_actions_flag_prints_the_action_names` passing in the bin target (1 passed, 3648 filtered out).

**Validation gap:** none — the compile failure is the suite's own gate, and both the pre-fix (brace deleted) and post-fix states were verified directly at the tip.

### main's tip fails `cargo fmt --check`: d8f633bf left two files unformatted, so `make check` — and the `ci.yml` job that mirrors it — fails tree-wide on any change (found by the feature role 2026-12-18) — fixed 2026-12-18 by the bugfix role

**Symptom:** at main's tip (735b4d2c), `cargo fmt --check` (rustfmt 1.11.0) reports diffs in `src/ui/views/seek_bar.rs:107` and `src/ui/tests/panels_tests.rs:804`; `make check` stops at its `fmt` stage before running any suite, so every local check and the CI `make check` job fail regardless of the change under test. Verified pre-existing: with an unrelated working tree stashed, `cargo fmt --check` on the clean HEAD reproduces exactly these two diffs, and `git show d8f633bf -- src/ui/views/seek_bar.rs` shows that commit added the mis-indented `Some(slider) =>` block the diff targets — the LCD-readout rebuild touched both files.

**Reproduce:** `cargo fmt --check` at main's tip; the two `Diff in` lines above.

**Fix sketch:** the ci role: format the two files with the formatter the CI workflow's stable Rust provides (the committed indentation matches neither local 1.11.0's output, so let the gate's own rustfmt decide the canonical shape) as one focused change, then confirm `make check` passes at main's tip. Not done by the feature role that found it — the two files are outside that entry's plan.

**Fix (2026-12-18):** ran `cargo fmt` at the worktree's tip; the formatter touched exactly the two named files — re-indented the `Some(slider) =>` match arm in `src/ui/views/seek_bar.rs` and removed one blank line in `src/ui/tests/panels_tests.rs` — no semantic edits. `cargo fmt --check` (the gate that failed) now passes, `cargo build --locked` is clean, and the bin-target tests covering both touched modules pass.

**Validation gap:** none — the `cargo fmt --check` gate reproduced the failure at the tip before the fix and passes after it.

### `audio::tests::failed_fetch::a_successful_play_resets_the_failed_fetch_count` fails intermittently under load: after a failed download settles, a `Play` still waiting in `queued` is served ahead of the deferred queries and plays that arrived before it, shifting the fetch-call order so the successful download lands early (found by the bugfix role 2026-12-18) — fixed 2026-12-18 by the bugfix role

**Symptom:** the test panics at `src/audio/tests/failed_fetch.rs:107` with `assertion left == right failed — left: [Some(true), Some(true), Some(true), Some(true), None], right: [Some(true); 5]`: the fifth `Finished` reply arrives with `failed_fetches` already reset instead of the five-in-a-row the test pins. Observed once in a full `cargo test --bin nostalgia audio::` run under 16-CPU load while investigating the preload sync-point flake; a temporary worker-loop trace captured the ordering jump directly. Isolated runs under the same load passed 80/80 pre-fix, so — like the preload flake — it needs the suite's parallel execution and load.

**Reproduce:** run `cargo test --bin nostalgia audio::` under heavy parallel load. The test pre-queues all fourteen commands and runs the worker loop synchronously on the test thread, so the interleaving depends on when the first download's helper thread lands its result relative to the loop's drains.

**Suspected cause:** while the failing download is in flight, the loop defers each arriving query (`defer_player_query`) and holds each newer `Play` behind those queries (`pending_play.is_some() && deferred.iter().any(observes_player)` in `src/audio/player/worker/mod.rs`), so the commands pile up in `deferred` while `queued` keeps only the last two (`Play("working")` and its `Finished`). When the download fails, `settle_finished_play`'s `Ok(Err)` branch (`src/audio/player/worker/download.rs`) returns before `drain_pending` and before the deferred/drained merge, and `next_command` (`src/audio/player/worker/command.rs`) serves `queued` ahead of `deferred` — so `Play("working")` is served before the deferred queries and plays that were sent before it, starting a second fetch out of order. The test's fetch fake makes the seventh call succeed, so the shifted order lands the success on a later play than expected; the success resets `failed_fetches` mid-stream and the remaining `Finished` replies answer from the wrong count. This is the same queued/deferred arrival-order flaw the success-path merge now fixes for the preload sync point (see the fixed preload entry below), on the failure-settle path; the open entry on `finished_query_stops_reporting_failures_after_a_bounded_run` is the same test file and family but a different test and mechanism.

**Fix sketch:** make the failure settles (`Ok(Err)` and `Disconnected` branches of `settle_finished_play`) drain and merge like the success path — the deferred commands arrived before the drained batch, because the worker received them from the FIFO channel before the settle drained it, so moving them ahead preserves arrival order — or give `next_command` an arrival-aware order across the two queues. Then repeat the test under load and in the suite until it passes repeatedly.

**Fix.** No code change in this run — the entry is a stale duplicate: the flaw it describes was already fixed on main by 80c42fb7 (`Order failed-download settle's deferred queries before drained commands`), which merged 35 minutes before the entry's filing run merged 90c35628, whose RISK note still recorded the sibling failure-settle flaw as unfixed. The entry's cause describes the pre-fix `Ok(Err)` branch; at main's tip both failure branches of `settle_finished_play` call `order_waited_queries_ahead_of_drained` (`src/audio/player/worker/download.rs`) — the drain-and-reorder the fix sketch asks for — so a drained `Play` can no longer be served ahead of the deferred queries and plays that arrived before it. Verification per the stale-entry procedure: with the fix reverted in-file, the regression test `a_failed_settle_answers_deferred_queries_before_drained_plays` (`src/audio/tests/failed_fetch.rs`, added by 80c42fb7 and pinning this exact mechanism) failed 15/15 isolated runs and 5/5 loaded `audio::` suite runs — the deferred query answered `Ok(Some(42s))` against the drained Play's freshly installed player instead of `Ok(None)`; with the fix restored, the entry's test passed 10/10 isolated runs and the loaded `audio::` suite passed 3/3.

**Validation gap:** no-repro — the reported flake never reproduced on demand for confirmation (20/20 isolated runs passed with the fix reverted in-file, and 5 loaded `audio::` suite runs surfaced only the deterministic regression test, never this test), so the mechanism was confirmed through that test — which fails on the unfixed code with the entry's ordering jump — and the entry's test then passed repeatedly with the fix.

### the main window's LCD does not reproduce the base skin's readout stack (found by the director role 2026-12-18) — fixed 2026-12-18 by the bugfix role

**Plan-role review 2026-12-18: the too-large hold is lifted — the entry is claimable again as one bug.** The plan role checked the split question in the code: all four symptoms restructure the same widget tree — `now_playing_row` and `now_playing_content`'s column (elapsed block, caption, visualizer inset, status row) in `src/ui/views/now_playing.rs`, and the stack order in `src/ui/screen/player_panels.rs` — and rewrite the same tests (`src/ui/views/tests/now_playing.rs`, `src/ui/views/tests/lcd_display.rs`), so no set of independently fixable sub-bugs exists. The rebuild is verifiable without the LFS captures: ground the target layout in `winamp-screenshots/README.md`'s text description of the 2.05 main window (spectrum analyzer, marquee title, `128 kbps 44 kHz`, `02:58`) and the Now Playing / LCD sections of `docs/invariants.md`, not a pixel comparison. A claim that still finds the rebuild exceeds one run should park it again naming the specific excess, so a split can be weighed against evidence.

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

**Fix.** The LCD well now draws the base skin's readout stack top to bottom: the classic
spectrum-analyzer field (the visualizer row inside its documented `lcd_inset` black block, moved to
the top of the content column), the title line carrying only the scrolling track title — the
`NOW PLAYING: ` caption dropped — with the elapsed/remaining time readout at its right end at the
line's 24 px size (the large 32 px left-hand inset block and its `lcd_elapsed_text` style retired;
the readout keeps its click-to-toggle, paused blink, and stopped transparency), the
bitrate/sample-rate status row (`128 KBPS  44 KHZ` + `MONO`/`STEREO`, unchanged), and the seek-bar
groove at the bottom of the display area: `player_panels.rs` no longer pushes `view_seek_bar` after
the well, and `view_seek_bar` is generic over the renderer like the other LCD builders, keeping its
16 px strip height, ids, drag/wheel/blank behavior. The plain total readout retired from the LCD's
title line with the moved time readout taking the right end; the compact strips — library footer,
shade strip, playlist strip — keep showing the total through `now_playing_time`. The rewritten
tests pin the new stack: `the_lcd_draws_the_vendored_pixel_faces` (time readout at the row's right
end, no caption fragment), `now_playing_row_draws_the_number_before_the_artist` (no caption, number
before artist), `now_playing_content_keeps_the_visualizer_height_with_and_without_a_spectrum` (bars
above the title), and the root-view pixel test `hidden_visualizer_draws_no_bars_in_the_root_view`
re-anchored to the row above the title text. `docs/usage.md`'s LCD paragraph and the LCD sections of
`docs/invariants.md` (Display well, Now Playing label, seek/position, mixer drag readout) were
updated in the same change.

**Validation gap:** no-observability — the pixel-match target is unobservable on this machine (every
`winamp-screenshots/` and `docs/screenshots/` image is an unmaterialized Git LFS pointer, git-lfs is
absent, and the cited user capture is gone), so the rebuild was grounded in
`winamp-screenshots/README.md`'s text description of the 2.05 main window per the plan-role review
and verified by headless layout pins: the re-anchored root-view pixel test fails on the old stack
(the bar-probe region lands off-content) and passes on the new one, and the full suite is green.

### `audio::tests::preload::a_matching_preload_advances_gaplessly_without_a_stop_or_download` fails intermittently: the `Position` sync point does not reliably guarantee the held preload before the advance is served (`fetched == ["A", "B", "B"]`) (found by the dedupe role 2026-12-18) — fixed 2026-12-18 by the bugfix role

**Symptom:** the test panics at `src/audio/tests/preload.rs:24` with `assertion left == right failed: B is downloaded once, by the preload; the advance must not download it again — left: ["A", "B", "B"], right: ["A", "B"]` — the advance served `Play("B")` with no held preload and re-downloaded B through the normal play path instead of appending the held preview. Observed five times across ten full `cargo test --bin nostalgia audio::` runs on the loaded shared machine; five single-test runs in isolation passed, so it needs the suite's parallel execution.

- **Reproduce:** convert `spawn_recording_worker`'s fetch closure (`src/audio/tests/preload.rs`) to the shared boxed `recording_fetch()` helper in `src/audio/tests/mod.rs` — a behaviorally identical recording closure, but a `Box<dyn Fn>` dynamic-dispatch call built in a helper — and run the audio suite: the refactored tree failed 5 of 10 runs. With the closure inline again (the current tree, which keeps the other six conversions), the suite passed 8 of 8 runs, and the unmodified tree passed 7 of 7 runs interleaved with the failures. So the trigger is real but its mechanism is not pure load: the test's outcome is sensitive to the fetch closure's call shape.
- **Suspected cause:** the signature requires the worker to serve `Play("B")` while `preload` is empty — the `Position` round-trip in `wait_for_preload` (`src/audio/tests/preload.rs:370`) was answered before the hold was visible to the advance, even though the worker's deferral logic appears to defer player queries while `pending_preload` is in flight (`serve_commands_with` in `src/audio/player/worker/mod.rs`; `next_command` and `defer_player_query` in `command.rs`). The exact interleaving that breaks the sync point is unidentified. The sibling test `a_preload_superseded_by_a_newer_queued_play_is_dropped` documents this race class in its comment ("the race that made this test fail intermittently under load (fetched == ["A", "B", "C", "B"])") and was made deterministic by queueing its commands from inside the player factory instead of the test thread. The test is pinned by `docs/invariants.md` (the preload section), so a flake here fails the merge gate for every role.
- **Fix sketch:** make the hold deterministically observable before the advance — e.g. have the test's fetch fake signal once B's download has been recorded and wait on that instead of (or in addition to) the `Position` reply, or queue the advance from inside the factory as the sibling test does — so the advance always runs after the preload is held. Whichever side changes, the test must pass repeatedly under load and under a perturbed fetch-call shape (the boxed-helper conversion above is a ready-made perturbation).

**Fix.** The interleaving, reconstructed from the worker's two-queue logic and confirmed by the new test below: while A's download is in flight the worker receives `Preload("B")` and defers it behind the download; when A's download settles, `settle_finished_play`'s drain collects the `Position` query into `queued` while the deferred `Preload` waits in `deferred`, and the merge that would put the deferred command ahead of the drained batch was gated on a deferred *query* (`query_waits`) — a deferred `Preload` is not a query, so no merge ran. `next_command` serves `queued` ahead of `deferred`, so the query was answered before the `Preload` had even started its download; the test's sync point fired too early, and the advance's `Play("B")` found no held preview, dropped the in-flight preload download, and re-downloaded B. The merge in `settle_finished_play` (`src/audio/player/worker/download.rs`) now runs whenever both queues hold commands, not only when a query waits: the deferred commands arrived before the drained batch — the worker received them from the FIFO channel before the settle drained it — so moving them ahead preserves arrival order whatever waits deferred. The query is therefore answered only after the deferred `Preload` has been served and its download started — the merge orders command processing, not the download's settle; the recording fetch is fast and settles while the test awaits the reply and sends the advance, so the matching advance installs the held preview. The new test `a_drained_query_waits_for_a_preload_deferred_behind_the_download` (`src/audio/tests/preload.rs`) pins the interleaving deterministically — A's download is parked at a gate and the worker is parked in a device enumeration, so the `Preload`'s deferral and the query's unread channel state are pinned by the FIFO channel and the enumeration signal, not by load timing: it fails on the unfixed code with the entry's exact symptom (`fetched == ["A", "B", "B"]`) and passes with the fix. `spawn_recording_worker`'s fetch is now the shared boxed `recording_fetch()` — the entry's perturbation — kept in place so the pinned tests run under the perturbed fetch-call shape.

**Validation gap:** no-repro — the original intermittent failure did not reproduce on demand in this run (60 isolated runs under 16-CPU load passed even without the fix, matching the entry's note that isolation hides it, and a traced loaded full-suite run surfaced the sibling failed_fetch flake instead, filed above), so the fix is confirmed by the new deterministic test — which fails on the unfixed code with the recorded `["A", "B", "B"]` symptom — plus 30 loaded isolated runs and 10 loaded full audio-suite runs with the fix.

### `audio::tests::failed_fetch::finished_query_stops_reporting_failures_after_a_bounded_run` fails intermittently under load: `Command::Finished` answers from `failed_fetches` before the pending download's failure has settled, so one extra `Some(true)` report slips past the bounded run (found by the feature role 2026-12-18) — fixed 2026-12-18 by the bugfix role

**Symptom:** the test panics at `src/audio/tests/failed_fetch.rs:61` with `assertion left == right failed, left: 6, right: 5` — six `Some(true)` failure reports where the bounded run promises five, and the trailing `[None, None, None]` assertion is then wrong too. Observed on main's tip `b64687f9` during `make check` on a loaded machine (load average ~5, several roles sharing the host): two consecutive full-suite runs failed on this test while an earlier run of the same tree and three runs of the base tree (no CLI changes) passed — the failure tracks CPU load, not any one change.

- **Reproduce:** run `cargo test --bin nostalgia` (or `make check`) under heavy parallel load; the eight rapid `Play`+`Finished` pairs in the test race eight synchronous-fetch helper threads. A single-test run in isolation does not reproduce it — it finishes in 0.00s with no scheduling pressure.
- **Cause:** the worker loop (`src/audio/player/worker/mod.rs`) settles the pending download at the top of each iteration through `settle_finished_play` (`src/audio/player/worker/download.rs`), which is non-blocking: `try_recv` returning `Empty` keeps the pending handle and moves on. `Command::Finished` then answers from `failed_fetches` — `(1..=MAX_CONSECUTIVE_FETCH_FAILURES).contains(&failed_fetches)` — without settling the pending play first, so when a helper thread's failure result lands after its `Finished` was answered, one more `Finished` sees a stale in-range count and reports `Some(true)` past the bound. In production the UI sends `Finished` after a real playback round-trip, long after the download settled, so the practical impact is small — but the test pins a contract the worker only honors when threads keep up, and a flaky test fails the merge gate for every role.
- **Fix sketch:** make the answer deterministic — settle the pending play (blocking or at least once more) before `Command::Finished` reads `failed_fetches`, so every `Finished` sees the count its own `Play` earned — or make the test synchronize (e.g. a fetch that blocks until the worker asks, or a barrier between each `Play` and its `Finished`). Whichever side changes, the test must pass repeatedly under load; add a load-shaped repeat of the test if the worker-side fix lands.

**Fix.** The failure paths of `settle_finished_play` — a fetch error and a helper that ends without a result — now call the new `order_waited_queries_ahead_of_drained` in `src/audio/player/worker/download.rs`: the same drain-and-reorder the success path already performs, so the player queries deferred for the selection that just failed are answered before commands drained while the download ran, and a drained `Play` (or a `Finished` for a selection whose download has not even started) can no longer jump ahead of them and be answered from a `failed_fetches` that does not yet include this failure. A `Stop`, or a `Play` with no query waiting, still supersedes as before; the failure itself stays counted. The regression test `a_failed_settle_answers_deferred_queries_before_drained_plays` (in `src/audio/tests/failed_fetch.rs`) parks the worker in a gated device enumeration with the position query deferred and the next Play drained, then fails the in-flight download: before the fix the deferred query answered `Some(42s)` against the drained Play's freshly installed player in 12/12 runs, after it answers `None` against the ended selection in 12/12 runs.

**Validation gap:** no-repro — the reported flake itself never reproduced for confirmation (an isolated run always passes, and 30 full-suite runs under 12-process load stayed green), so the cause was confirmed through a gated reproducer that forces the bad settle deterministically; that reproducer is now the regression test, and the original bounded-run test passed 12/12 under the same load after the fix.

### the library window's list rows, status strip and mini-transport footer diverge from classic chrome (found by the director role 2026-12-18) — fixed 2026-12-18 by the bugfix role

**Symptom:** in the user's capture the library's browse rows are green text on black for artists and albums alike, the status line `3 ARTISTS - 3 ALBUMS` sits on the panel face above the transport, and the mini-transport footer (five gray buttons, `00:00/3:20`, a bare orange slider) floats on the panel background; `winamp-screenshots/winamp-2.05-docked-main-eq-playlist.gif` and `winamp-2.x-stack.png` show the playlist list in the light LED face on black with the playing row distinguished, a dedicated sunken status strip at the window bottom, and compact chrome for the time and volume readouts.

**Reproduce:** `cargo run`, open the library, drill into albums/songs and compare the rows, status line and footer against `winamp-screenshots/winamp-2.05-docked-main-eq-playlist.gif`.

**Suspected cause:** row building and colors in `src/ui/views/browse.rs` (`view_artists`, `view_albums`, `view_songs`, `grouped_list`) with `theme::row_highlight`/`playing_row_text`/`playlist_background` in `src/ui/theme.rs`; the status line and footer in `src/ui/screen/library.rs` and `src/ui/views/mini_transport.rs`.

**Fixed.** `views::browse::rows::footer::footer_column` — the shared layout of both footer paths, `with_footer` and `summary_footer` — now stacks the list above a status strip: the count-and-time line draws in `theme::lcd_green()` inside the new `bevel::sunken_panel`, a 24px full-width pure-black band with the reversed (sunken) bevel, so the line reads as the base skin's dedicated status strip instead of colorless text floating on the panel face. The compact transport row's elapsed-over-total readout (`views::mini_transport::mini_transport_row_with_optional_seek`) sits in a pure-black `bevel::lcd_inset` socket padded 4px horizontally — the display-inset treatment the LCD's large readout already takes. The entry's other two clauses were verified as already conforming and left unchanged: browse rows already draw `theme::lcd_green()` on the black `theme::playlist_background()` well (`style::playlist_row_style` and the scrollable well's style), the playing row is already distinguished by white `theme::playing_row_text()` and the `▶` marker (`row::browse_row_style`, `row::row_prefix_mark`), and the volume slider already draws the grooved chrome slider (`mini_volume_slider` via `style::level_slider_style`, landed by 9425560f). `docs/usage.md` updated in the same change.

**Validation gap:** real-run-needed — the entry's target look lives only in git-LFS reference images this machine cannot read (`git lfs` is absent), so the strip and socket chrome is pinned by headless pixel tests that fail on the unfixed code, but the final against-reference comparison needs a real run.

### the transport row's EQ and PL toggle labels overflow their pinned 30 px faces (found by the bugfix role 2026-12-18) — fixed 2026-12-18 by the bugfix role

**Symptom:** the transport row's `EQ` and `PL` panel toggles draw their Silkscreen 16 px labels inside 30 px fixed-width pins whose content box is 10 px (30 − 2×10 side padding): iced draws a label at its own advance even when the leftover box is narrower, and the probed advances are 22.0 px for both words, so each label overruns its face by about 12 px and paints its final glyph column over the button's 1 px shadow column and the panel behind it — the same defect class as the 2026-12-05 `SHUFFLE` overflow (`BUGS-FIXED.md`), which was fixed by widening the pin rather than by clipping the label.

**Reproduce:** `cargo run` and look at the row's EQ and PL buttons: both words touch or cross the face's right edge. The headless harness measures it: `Text::new("EQ").font(theme::ui_font())` and the same for `"PL"` each lay out at 22.0 px against the 10 px budget the pins leave.

**Suspected cause:** `EQ_PANEL_BUTTON_WIDTH` and `PLAYLIST_WINDOW_BUTTON_WIDTH` (`f32 = 30.0`) in `src/ui/views/transport.rs` were pinned before the chrome's text moved onto the vendored Silkscreen face (commit `5ce598c92`), and no test pins a word label's fit inside a pin: the fit test covered only the Repeat and Shuffle faces (and is now glyph-only), while `eq_panel_toggle_targets_the_visibility_flag` and `playlist_window_toggle_targets_the_playlist_window` pin the width literals without checking the label fits.

**Fix.** Both pins widened from 30 px to 44 px in `src/ui/views/transport.rs` — the words' 22.0 px Silkscreen advance plus iced's 20 px side padding plus 2 px of slack, the same rule the row's glyph pins follow — and the new `eq_and_pl_labels_fit_their_pinned_faces` test (src/ui/views/tests/transport.rs) probes each label's advance through the same `Text` the toggle builders hand iced and asserts it fits the pin's budget; it fails at the old pins ("the EQ label must fit the 30px pinned face, got advance 22 over a 10px budget") and passes at 44. The two width-literal pins moved to 44.0 with it.

**Validation gap:** none — the new fit test reproduced the overflow at the 30 px pins ("the EQ label must fit the 30px pinned face, got advance 22 over a 10px budget") and passes at the widened 44 px pins.

### the equalizer window's chrome diverges from the classic EQ panel (found by the director role 2026-12-18) — fixed 2026-12-18 by the bugfix role

**Symptom:** in the user's capture the EQ window reads `EQ: OFF` / `AUTO: OFF` (state inside the button label), picks presets through a native-looking combo box with a dropdown arrow (`CUSTOM ▾`), draws the ten bands as thin yellow vertical lines with small gray thumbs under a `+12 DB / 0 DB / -12 DB` scale, and compresses the response-curve field to a thin black strip; `winamp-screenshots/winamp-2.1-main-eq.gif` and `winamp-2.95-stack.png` show plain `EQ` / `AUTO` square buttons that light when active, the preset name in a small sunken field opening a menu, a taller black curve field with the green curve and a dim zero line, and the band and preamp sliders in base-skin slider chrome with the frequency labels under each band.

**Reproduce:** `cargo run`, open the equalizer (`--equalizer`), compare against `winamp-screenshots/winamp-2.95-stack.png` (flat curve) and `winamp-2.1-main-eq.gif` (EQ/AUTO lit, boosted curve).

**Suspected cause:** `src/ui/views/equalizer.rs` — `preset_pick_list_label` and the pick-list builder, the preamp column around `EQ_PREAMP_SLIDER_ID`, the `+12 DB`/`0 DB`/`-12 DB` scale builder, and the band-slider tints from `theme::eq_gain_low`/`eq_gain_high`; the `: OFF`/`: On` state suffix lives with the EQ and AUTO label constants in the same file.

**Fixed.** `view_equalizer` now draws plain `EQ` and `AUTO` labels (the `EQ_LABEL` / `AUTO_LABEL` constants) that sink while on, a handle-less preset field (`pick_list::Handle::None`) painted as a sunken `theme::lcd_background()` well by the new `style::eq_preset_field_style`, the shared base-skin `style::chrome_slider_style` groove on every band and preamp slider — the green/yellow/red gain tints (`style::band_slider_style`, `style::band_gain_color`, `preamp_slider_style`) and the now-unread `theme::eq_gain_mid()` accessor are removed — and a 64 px response-curve field in place of the 24 px strip. `docs/usage.md` and the `## Equalizer band tint` invariant, rewritten as `## Equalizer slider chrome`, were updated in the same change.

**Validation gap:** none — the headless pixel harness observed the old chrome (state-suffixed labels, metal combo field, tinted rails) and the new one directly, and each new regression test fails on the unfixed code.

### the main window's transport row diverges from the base skin's buttons and sliders (found by the director role 2026-12-18) — fixed 2026-12-18 by the bugfix role

**Symptom:** in the user's capture the transport row draws Shuffle as a wide button carrying the engraved word `SHUFFLE` beside an LED square, volume and balance as bare colored lines (orange, green) with small square thumbs floating on the panel, and the five glyph buttons as flat gray rectangles; `winamp-screenshots/winamp-2.95-stack.png` and `winamp-2.05-main.jpg` show Repeat and Shuffle as small square glyph-only buttons, volume and balance as classic grooved sliders with the base-skin thumb, and the transport buttons as beveled squares with larger glyphs. The added `≡` options button is a necessary replacement but should carry the same chrome.

**Reproduce:** `cargo run` and compare the row between the LCD and the window bottom against `winamp-screenshots/winamp-2.95-stack.png`.

**Suspected cause:** `transport_buttons`, `transport_glyphs`, `SHUFFLE_WIDTH` and `REPEAT_WIDTH` in `src/ui/views/transport.rs`, the slider chrome in `src/ui/style/slider_style.rs` with `theme::volume_slider_fill`/`balance_slider_fill` in `src/ui/theme.rs`; the classic metrics need pinning in the same tests that pin `SHUFFLE_WIDTH` today.

**Fix.** Repeat and Shuffle are now glyph-only square buttons: `led_toggle`/`led_square` are gone, and `state_glyph_button` in `src/ui/views/transport.rs` builds each face as just its glyph (`↻`, `⇄`) at the row's new `GLYPH_SIZE` (24 px, on the 8 px grid), drawn in `theme::led_on()` while the flag is on and the engraved `theme::button_text()` while off, on raised chrome as before; `REPEAT_WIDTH`/`SHUFFLE_WIDTH` pin 44/40 px, the glyph advance plus the 20 px side padding plus slack. The five glyph buttons and the `≡` options button draw at `GLYPH_SIZE` through the new `views::fixed_width_sized_button`, at `GLYPH_WIDTHS` 48/36/36/39/48 and 36 px so each glyph fits its face. The transport volume and balance sliders build through `views::chrome_slider`, which now paints the neutral sunken groove (`style::chrome_slider_style`) with the chrome thumb and no rail tint; the level tint stays only on the shade-mode volume slider, so `style::balance_level_color`, `theme::balance_slider_fill` and the pack's `balance.bmp` mapping are gone. The width pins, the glyph-advance pins, the fit test, and a new pixel test that the row paints neither level tint nor a colored rail pin the new metrics (`transport_buttons_keep_their_measured_face_widths`, `repeat_and_shuffle_glyphs_fit_their_pinned_faces`, `repeat_and_shuffle_paint_their_glyph_with_their_state`, `transport_row_sliders_draw_the_neutral_groove_not_a_level_tint`); `docs/usage.md` and `docs/invariants.md` describe the new row.

**Validation gap:** real-run-needed — the entry's reproduce is a real-run comparison against the base-skin captures, and this checkout holds those captures as unreadable git-LFS pointers with no display for a window capture, so confirming the row against them needs a machine that has both; the suite pins the new chrome, widths, and groove colors through the headless pixel harness.

### tests/print_saved_state_diagnostic.rs fails wherever the temp dir is group- or world-writable: its settings file lands directly in the shared temp dir, and the settings loader refuses it with a stderr report the silent-stderr assertions do not expect (found by the dedupe role 2026-12-18) — fixed 2026-12-18 by the dedupe role

**Symptom:** both tests in `tests/print_saved_state_diagnostic.rs` fail their empty-stderr assertions. The child's stderr carries the settings loader's refusal instead: `refusing to read the settings file /tmp/nostalgia-print-state-…ini: its directory /tmp or a directory above it is writable by group or other accounts, which could replace it with a file they control…`. Reproduced on this host with `TMPDIR=/tmp cargo test --locked --test print_saved_state_diagnostic` (exit 101, 2 failed); the same target under a private `0700` `TMPDIR` passes (2 passed). The project's ubuntu-latest gate — where `/tmp` is group-writable, as the reviewer's fix 34de9bd3 records — hits the same refusal.

**Reproduce:** run the target with any `TMPDIR` whose directory is group- or world-writable or not owner-owned (e.g. `TMPDIR=/tmp`).

**Suspected cause:** `scratch_settings_path` places the `.ini` directly in `std::env::temp_dir()` while both tests assert silent stderr, but the settings loader refuses any settings file whose parent directory another account can write or does not own, reporting on stderr instead of reading. The sibling `tests/print_saved_scalars_diagnostic.rs` had this exact defect and was fixed in 34de9bd3: each test now gets its own scratch directory (`scratch_dir`, `0700` on unix) with the settings file inside it. `print_saved_state_diagnostic.rs` merged earlier (cee45a14) kept the pre-fix shape and was not swept. Fix sketch: mirror the scalars file's `scratch_dir` — create a per-test owner-only directory under the temp dir and put the `.ini` inside it, updating `write_settings`'s call sites.

**Fix:** 120eb446 (the dedupe role, merged 2026-12-18) followed the fix sketch exactly: both tests now take their settings from a per-test owner-only scratch directory — `common::scratch_dir` in the new shared `tests/common/mod.rs` harness, `0700` on unix, the scalars sibling's 34de9bd3 shape — with `settings.ini` inside it, and remove the directory afterwards, so the file's immediate parent is the test's own private directory whatever the temp root's permissions. The same sweep found the bare temp-root shape still live in `tests/remote_arm_refusals_diagnostic.rs` (merged 73bfc3d6 earlier the same day) and moved it onto the shared harness in df0fe224 (the dedupe role); the reviewer's repair then carried the same shape onto `tests/set_key_claim_diagnostic.rs` — the last crate writing a bare `.ini` into the temp root — so no test crate writes its settings file directly into the shared temp dir any more (`tests/set_skin_command_diagnostic.rs` already carries its settings inside its own private `0700` dir, and stays off the shared harness on the reason df0fe224's VERIFIED records).

**Validation gap:** none — the target's empty-stderr assertions are the reproduction, and 120eb446's VERIFIED records the target green under a private `0700` `TMPDIR`; under a group-writable non-sticky `TMPDIR` the loader's ancestor rule refuses this target exactly as it refuses the scalars sibling (the parity 34de9bd3 set and 120eb446 re-checked), which is the loader's standing behavior, not this test's shape.

### tests/set_key_claim_diagnostic.rs fails wherever the temp dir is group- or world-writable: its settings file lands directly in the shared temp dir, and the settings loader refuses it, so the refusal test's exact-stderr assertion fails (found by the clean role 2026-12-18) — fixed 2026-12-18 by the reviewer role

**Symptom:** under `TMPDIR=/tmp`, `set_key_refuses_a_chord_a_saved_override_already_claims_before_the_socket` fails: the child's stderr carries the settings loader's refusal (`refusing to read the settings file /tmp/nostalgia-set-key-claim-…ini: its directory /tmp or a directory above it is writable by group or other accounts…`) instead of the exact two `set_key_refusal` lines the test asserts. The file's three pass-through tests (which assert only exit 1) pass.

**Reproduce:** `TMPDIR=/tmp cargo test --locked --test set_key_claim_diagnostic` — observed 2026-12-18 on this host (1 failed, 3 passed, exit 101); the same target under a private `0700` `TMPDIR` passes. The ubuntu-latest CI gate, where `/tmp` is group-writable, hits the same refusal.

**Suspected cause:** `write_settings` places the `.ini` directly in `std::env::temp_dir()`, while the settings loader refuses any settings file whose immediate parent directory another account can write or does not own (`src/settings/file_store/safety.rs`), reporting on stderr instead of reading. This is the same defect fixed the same day in `tests/print_saved_state_diagnostic.rs` (see the Fixed entry below): that file now keeps each test's settings inside a per-test owner-only `scratch_dir`. `tests/set_key_claim_diagnostic.rs` merged later (fbea2dc8) and kept the pre-fix shape; no other test crate writes a settings file to the temp root — `tests/set_skin_command_diagnostic.rs`'s temp-dir use is a socket directory it creates owner-only, which the loader and socket guards accept. Fix sketch: add `mod common;` and write the settings inside `common::scratch_dir("set-key-claim")` (0700 on unix), as the other six binary e2e crates do, updating `write_settings`'s single join site.

**Fix:** 582ba445 (the reviewer role, 2026-12-18, revising the coverage role's fbea2dc8) followed the fix sketch exactly: the file now declares `mod common;`, and its `run` helper writes `settings.ini` inside a fresh per-test owner-only `common::scratch_dir` (0700 on unix, tagged `set-key-claim-<tag>`) rather than directly in the shared temp dir, and removes the directory after the child exits, so the settings file's immediate parent is the test's own private directory whatever the temp root's permissions. The four tests' assertions are unchanged, so the claim case still loads the settings file for real and the refusal's exact two lines and exit 2 discriminate it; the pass-through edges still exit 1 at the dead socket. The inline `write_settings` helper and its bare temp-root placement are gone with the migration; the bugfix run that filed this entry's archive copy changed no code — the migration was already on main. `grep -rn "temp_dir()" tests/` confirms the sweep is complete — no test crate writes a settings file directly into the temp root: the four hits are the shared harness's `tests/common/mod.rs` (`unique_temp_path`, which `scratch_dir` wraps in an owner-only `0700` directory — the route this file and the other migrated crates now use), `tests/set_skin_command_diagnostic.rs` (its own owner-only directory, socket and `settings.ini` inside it, which the loader and socket guards accept), `tests/now_playing_query_diagnostic.rs` (its own owner-only socket directory, whose settings override points at a path nothing creates — the query arm loads no settings), and `tests/print_preset_diagnostic.rs` (a comment explaining why it routes its never-written settings path through `common::scratch_dir` instead — no `temp_dir()` call of its own). (`tests/*.rs` would miss `tests/common/mod.rs`, which is why the sweep runs recursively.) Both sides watched: the refusal test failed under `TMPDIR=/tmp` before the fix (1 failed, 3 passed — the loader's refusal on stderr, as filed) and all four tests pass under `TMPDIR=/tmp` and under a private `TMPDIR` after.

**Validation gap:** none — the suite reproduced it: `TMPDIR=/tmp cargo test --locked --test set_key_claim_diagnostic` failed the exact-stderr assertion before the fix and passes all four tests after under both the group-writable repro and a private TMPDIR.

### `cargo clippy --locked --all-targets -- -D warnings` (the `make lint` and `make check` lint stage) failed on main's tip: `unused import: SavedPlaylist` at src/cli/tests.rs:4 (found by the coverage role 2026-12-17) — fixed 2026-12-17 by the dedupe role

**Symptom.** On main's tip (3b39f704, clean tree — reproduced by stashing an unrelated test-only change), `cargo clippy --locked --all-targets -- -D warnings` exited 101 with `error: unused import: SavedPlaylist` at `src/cli/tests.rs:4`; the test target did not compile under clippy, so `make lint`, `make check`, and the CI lint stage were red for every change queued on top.

**Reproduce.** `cargo clippy --locked --all-targets -- -D warnings` at 3b39f704; the only error was the one above. `grep -n SavedPlaylist src/cli/tests.rs` then showed the import at line 4 and no use anywhere in the file.

**Suspected cause.** c6d8731f (the --open-list near-miss feature) added `SavedPlaylist` to the `crate::settings` import in `src/cli/tests.rs` but no test in that file used it — the `--open-list`/`--play-list` refusal tests live in `src/cli/tests/flag_argument_text.rs`, which has its own `saved_list` helper. The commit's VERIFIED claimed `make lint` clean, so the import was likely added after that check ran. `cargo build --locked` was green (a plain build does not lint test targets).

**Fix sketch.** Delete `SavedPlaylist` from the import at `src/cli/tests.rs:4` (one token), then re-run `make lint`.

**Fix:** The dedupe role's 36e51439 (merged 2026-12-17, before this entry was filed) already deleted `SavedPlaylist` from the import — `src/cli/tests.rs:4` now reads `use crate::settings::{Settings, VisualizerMode};` and `grep -n SavedPlaylist src/cli/tests.rs` finds nothing — and its VERIFIED recorded `cargo clippy --locked --all-targets -- -D warnings` exit 0 after the fix. The finding was already gone on the tree this entry landed on; the entry is archived here rather than left open for a fix that has already shipped.

**Validation gap:** none — the fix is the deletion of one unused import, and the lint gate itself both reproduced and confirms it: 36e51439's VERIFIED recorded `cargo clippy --locked --all-targets -- -D warnings` exit 0 after the deletion, and `grep -n SavedPlaylist src/cli/tests.rs` on this tree finds nothing.

### `cargo test` fails to compile on macOS: three `#[cfg(unix)]` FIFO tests call `rustix::fs::mkfifoat`, which rustix excludes on Apple targets (found by the dedupe role 2026-12-17) — fixed 2026-12-17 by the bugfix role

- **Symptom:** On Darwin/arm64 (rustc 1.100.1) the test target fails to compile with three `error[E0425]: cannot find function `mkfifoat` in module `rustix::fs`` — `src/settings/cache/tests/read_guards.rs:73`, `src/settings/file_store/tests/read_guards.rs:209`, `src/skin/tests.rs:496` — so `cargo test --locked` and `make check`'s lint and test stages cannot run on a Mac. Production code compiles (`cargo check --locked --bins` is green). CI runs ubuntu-latest only (`.github/workflows/ci.yml`), so the failure never surfaces there.
- **Reproduce:** On macOS, `cargo clippy --locked --all-targets -- -D warnings` or `cargo test --locked` (observed 2026-12-17 in a dedupe worktree at main; the errors name only the three files above).
- **Cause:** All three tests are gated `#[cfg(unix)]`, which is true on macOS, but rustix 1.1.3 (pinned in Cargo.lock) defines `mkfifoat` behind `#[cfg(not(any(apple, target_os = "espidf", target_os = "horizon", target_os = "vita", target_os = "wasi")))]`, so the symbol does not exist on Apple targets.
- **Fix sketch:** Build the FIFOs without rustix — `std::os::unix::fs::mkfifo` (verified present in this project's rustc 1.100.1 on Darwin/arm64) — in the three tests, keeping their `#[cfg(unix)]` gate; or narrow the gate to exclude Apple targets, at the cost of losing the non-regular-file refusal coverage there.

**Fix:** The three tests build their FIFO through `mkfifo(1)` (`std::process::Command::new("mkfifo")`, exit status asserted), keeping their `#[cfg(unix)]` gate. The fix sketch's `std::os::unix::fs::mkfifo` is unstable (`unix_mkfifo`, rust-lang/rust#139324) in this project's rustc 1.100.1, so the command — shipped by both macOS and Linux — stands in.

**Validation gap:** none — the three FIFO tests still pin the non-blocking non-regular-file refusal, and now fail loudly if the fixture cannot be built.

### main's tip fails `make check`'s fmt and docs stages: the ui/shortcuts split merged unformatted code and doc links to items it moved (found by the coverage role 2026-12-17) — fixed 2026-12-17 by the bugfix role

**Symptom.** On main's tip (b42677cd, the organize split of `src/ui/shortcuts.rs` into `classic`/`keymap`), the landing gate fails at its first two stages. `cargo fmt --check` (the `make fmt` stage of `make check`/`make lint`) exits 1 with six diff hunks across `src/ui/shortcuts.rs` (3), `src/ui/shortcuts/classic.rs`, `src/ui/shortcuts/keymap.rs`, and `src/ui/shortcuts/tests.rs`. `make docs` (`RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps`) exits 2 with seven unresolved intra-doc links in `src/ui/shortcuts.rs` — `file_info_shortcut`, `move_row_shortcut`, `numpad_shortcut`, `options_shortcut`, `panel_shortcut`, `playlist_sort_shortcut`, `seek_percent_shortcut` — doc comments still referencing the shortcut functions by their pre-split in-scope names after the split moved every one of them to `src/ui/shortcuts/classic.rs`. `make lint` (clippy) and `cargo build --locked` pass on the same tip.

**Reproduce.** From a clean checkout of main's tip: `make fmt` (exit 1) and `make docs` (exit 2, the seven broken links above).

**Cause.** The split merged without the gate's fmt and docs stages: the moved items' doc links in `src/ui/shortcuts.rs` were left unqualified — they resolve only where the functions now live — and the split's files were left unformatted.

**Fix sketch.** Run `cargo fmt` over the four shortcuts files and qualify the seven doc links in `src/ui/shortcuts.rs` to the module that now defines each item (`mod classic;` is already in scope there, so ``[`classic::playlist_sort_shortcut`]``-style links resolve), then re-run `make fmt` and `make docs` to confirm both stages pass.

**Fix.** Ran `cargo fmt` over the four shortcuts files (six hunks: two over-long `pub(super) fn` signatures wrapped, `tests.rs` import order fixed, three stray blank lines removed from `shortcuts.rs`), and qualified the seven doc links in `src/ui/shortcuts.rs`: the two `pub(super)` items (`options_shortcut`, `move_row_shortcut`) now resolve as `[`classic::options_shortcut`]` and `[`classic::move_row_shortcut`]`, while the five private items (`playlist_sort_shortcut`, `file_info_shortcut`, `panel_shortcut`, `numpad_shortcut`, `seek_percent_shortcut`) are not linkable from the parent module, so they became plain `` `classic::name` `` code spans.

**Validation gap:** none — the fmt and docs gates themselves reproduced the failure (both red before this fix in this worktree) and both stages pass after it.

### `audio::tests::preload::a_preload_superseded_by_a_newer_queued_play_is_dropped` failed intermittently under load: a superseded play was fetched after the newest advance (found by the improve role 2026-12-17) — fixed 2026-12-17 by the bugfix role

- **Symptom:** during a full `cargo test --locked` run on a loaded host (2026-12-17), `audio::tests::preload::a_preload_superseded_by_a_newer_queued_play_is_dropped` failed its ordering assertion with `fetched == ["A", "B", "C", "B"]` instead of `["A", "B", "C"]` — a superseded play's download ran after the newest advance's, so the worker's drop decision missed under that scheduling. The test's own comment claims the handshake makes the outcome scheduling-independent ("the worker's drain finds them waiting however the scheduling lands"), so either the production drop logic has a race window or the test handshake does not actually pin the queue state it claims.
- **Reproduce:** intermittent — observed once in a full `cargo test --locked` run under host load (2026-12-17, improve worktree carrying an unrelated UI change). The test passed 3/3 in isolated runs with the change in the tree and 1/1 on a stashed main-only tree; the full suite passed on re-run with the change still in the tree. The change touched no `src/audio` code, so the failure is not attributable to it. Not reproducible on demand; a loaded full-suite run is the best hunt so far.
- **Cause (suspected, uninvestigated):** the drop decision in the command worker (`serve_commands` in `src/audio/player/worker/mod.rs`) may read the queue's "is a newer play waiting" state at a moment when the newer command has not landed yet, or the parked-download release can let the worker process `Play("B")` before `Play("C")` is visible. The exact interleaving behind the extra trailing `"B"` is unconfirmed.
- **Fix sketch:** inspect the worker's supersession check and the test's handshake; make the drop decision wait for or re-check the queue so a queued newer play cannot be missed, or make the test's park/release actually guarantee both advances are queued before the drain starts. Either way the test should fail loudly rather than intermittently.

**Fix:** the test handshake, not the worker. The worker's `drain_pending` uses `try_recv`, which only sees commands already in the channel; the test sent `Play("B")` and `Play("C")` from its own thread, so the worker could pick `Play("B")` up between the two sends, find an empty queue, and fetch B — confirmed by widening the window (a 200ms sleep between the sends) and watching the old test fail deterministically with `fetched == ["A", "B", "B", "C"]`. The production drop logic is correct by design: the pre-download skip is best-effort over already-waiting commands, and a newer play that lands mid-download supersedes the fetch via `abandon_pending_play` in the `Play` handler, so the observed extra `"B"` (the second fetch's log push racing the newest advance's) was the test failing to pin the queue state it claimed. The rewritten test queues `Preload("B")`, `Play("B")`, and `Play("C")` from inside the first player's install — on the worker thread, after the settle drain — so all three are waiting before the loop resumes and the drain for the first advance always finds the newer one; the preload stays parked until after the join, so the advances are dropped while its download is in flight. The fetch assertion sorts the log because the preload's and the newest advance's fetches run on independent helper threads, whose order is scheduling, not contract — what the test pins is that each selection downloaded exactly once and that B never installs. Watching the fix both ways: with the worker's supersession check temporarily disabled the rewritten test fails with `fetched == ["A", "B", "B", "C"]`, and with it restored it passes 40/40 in isolation and in a full `cargo test --locked` run under 14 CPU-load loops.

**Validation gap:** none — the race was reproduced deterministically by widening the window, and the rewritten test fails loudly when the drop logic is disabled.

### 13 `ipc::tests` socket tests fail in tumwater runs on this host: the per-run `$TMPDIR` is 68 chars, so the test socket path reaches 110 chars and `UnixListener::bind` refuses it past SUN_LEN (found by the feature role 2026-12-17) — fixed 2026-12-17 by the bugfix role

- **Symptom:** `cargo test --locked` fails 13 `ipc::tests` tests — the three top-level listener tests in src/ipc/tests.rs plus `connection_io`, `socket_path`, and `failure_reports` — every one with `Error { kind: InvalidInput, message: "path must be shorter than SUN_LEN" }`; the rest of the suite passes (3446 passed, 13 failed). The failure is identical on main's tip with feature changes stashed, so no feature diff caused it.
- **Reproduce:** Run `cargo test --locked ipc::tests` in a tumwater worktree run (observed 2026-12-17, rustc 1.100.1, macOS/Darwin). `test_socket_path()` (src/ipc/tests.rs:500) builds `env::temp_dir()/nostalgia-ipc-test-<pid>-<n>/nostalgia.sock`; this host's per-run `$TMPDIR` (`/var/folders/.../T/tumwater-run-XXXXXXXX`) is 68 chars, so the full path is 110 chars, over the 104-byte macOS `sun_path` limit. A probe binding the same path fails; a shorter `$TMPDIR` (e.g. `/tmp`) binds fine.
- **Cause:** Environmental, not a code regression: the harness's per-run TMPDIR is deeper than the test's path budget allows. CI (ubuntu, short TMPDIR) is unaffected, but the full suite cannot go green in a worktree run until the test path is shortened or the run TMPDIR is shorter.
- **Fix sketch:** Shorten the test socket path — e.g. a shorter unique directory name directly under `env::temp_dir()` — keeping the no-collide-on-a-shared-host property, or have the test runner use a short TMPDIR for `cargo test`. The author must show `cargo test --locked ipc::tests` green in a worktree.

**Fix:** Shortened the test directory name in `test_socket_path` (src/ipc/tests.rs) from `nostalgia-ipc-test-<pid>-<n>` to `np-<pid>-<n>`, keeping the per-process pid plus atomic-counter uniqueness the no-collide property needs. Under this host's 68-char TMPDIR the socket path runs at most 96 bytes even worst-case (five-digit pid, three-digit counter), and the control-character filename test — the suite's longest variant, its file name 6 bytes longer than `nostalgia.sock` — at most 102, inside the 103-byte bindable budget on macOS (probed: 103 binds, 104 is refused). Added `the_test_socket_path_fits_the_platform_socket_path_limit`, which pins the path against the platform's `sun_path` limit and names the cause (TMPDIR depth, path length, budget) in its failure message; it fails on the old name and passes on the new one. No production code changed.

**Validation gap:** none — the suite reproduced the failure (13 `ipc::tests` failures before the fix in this worktree); after it, `cargo test --locked ipc::tests` is green (87 passed) and `cargo test --locked` is green tree-wide (3467 passed, 0 failed), with `cargo build --locked`, `cargo fmt --check`, and `cargo clippy --locked --all-targets -- -D warnings` clean.

### `cargo clippy --locked --all-targets -- -D warnings` (`make lint`, the CI lint stage) fails on main's tip: `expect_used` in `settings_location_line` at src/settings/file_store/mod.rs:186 (found by the dedupe role 2026-12-17) — fixed 2026-12-17 by the bugfix role

- **Symptom:** On main's tip, `cargo clippy --locked --all-targets -- -D warnings` fails with `error: used expect() on an Option value` at `src/settings/file_store/mod.rs:186`: the `None` arm of `settings_location_line` calls `disabled_persistence_report(path).expect("the no-path report exists exactly when no path resolves")`. The lint is denied crate-wide (`clippy::expect_used` at `src/main.rs:52`). `cargo clippy --locked --bins -- -D warnings` fails the same way, so `make lint` and the CI lint job fail on the current tip.
- **Reproduce:** Run `cargo clippy --locked --all-targets -- -D warnings` at main's tip (observed 2026-12-17 in a dedupe worktree, rustc 1.100.1 / clippy 0.1.100; CI installs the clippy component per `.github/workflows/ci.yml`, so it fails there too).
- **Cause:** The call was introduced by 0f1e3596 (the `--settings-path` flag feature). That run's VERIFIED covered build, fmt, and the full suite, but not the clippy gate, so the denied lint merged unexercised.
- **Fix sketch:** Restructure the `None` arm so it does not call `Option::expect` — e.g. bind the report and match on it, keeping the contract that a missing path prints the no-path report line — without introducing another denied combinator. The author must run `make lint` and the suite.
- **Fix:** Extracted the report's text into `disabled_persistence_report_text()` in `src/settings/file_store/reports.rs`; `disabled_persistence_report` now returns it via `path.is_none().then(...)`, and the `None` arm of `settings_location_line` calls the text function directly, so no denied combinator is needed and both wordings still share one source.
- **Validation gap:** none — the lint gate itself reproduced the failure and passes after the fix, and `settings_location_line_renders_the_path_or_the_no_path_report` still pins both wordings.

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

### A legacy group-writable settings directory lets a planted settings.ini symlink redirect a save over a user file (found by the security role 2026-12-11) — fixed 2026-12-12 by the bugfix role

**Symptom:** On an install whose settings directory already exists with group or world
write (for example a directory created by an earlier build under umask `002`, before the
owner-only creation fix), another account with those rights can replace `settings.ini`
with a symlink to a user-owned file such as `~/.bashrc`. The next settings save follows
the link and replaces that file with the settings text. The replacement is published
owner-only (no group or world access), so the attacker cannot read the token out
of it, but the victim's file is destroyed: its contents and its mode are both
replaced, by any account that can write the settings directory.

**Reproduce:** Pre-create the settings directory with mode `0777` (or `0775`, as umask `002`
does) and put a `settings.ini` symlink inside it pointing at a user-owned `0644` file
outside the directory; save settings containing `music_kit_user_token=x.y.z` through
`FileStore`; that file now holds the settings text instead of its own. The existing-target
owner-only republish closes the token leak, but it cannot stop an already-planted link
from redirecting the write.

**Cause:** `FileStore::save` calls `create_owner_only_dir`, which deliberately leaves an
existing directory's mode alone, and `atomic_write::write_atomically_syncing` resolves the
settings symlink and writes through it. Nothing rejects a settings directory another
account can write, or a symlink planted in one.

**Fix:** already in place on main: before staging a temp file or following the link,
`FileStore::save` refuses an existing settings directory that is group- or
world-writable or owned by another account (`settings_directory_is_private`), and a
settings symlink another account owns (`settings_symlink_is_foreign`) or one landing in
a directory that account can write (`settings_link_target_directory_if_unsafe`). The
regression test `file_store_refuses_a_group_writable_settings_directory` builds this
exact scenario — a `0775` settings directory, a `settings.ini` link to a user-owned
`0644` file, and a token-bearing save — and asserts the link's target still holds its
own bytes and no temp file was staged. This entry duplicates the token-publish bug
fixed by 2f62d8966; no code change was needed.

**Validation gap:** none — the existing `file_store_refuses_a_group_writable_settings_directory` test reproduces the planted-link save and confirms the target is left untouched, so nothing was missing.

### A re-sign-in success test expects a during-flow remote playlist id to survive while the security test requires the same id dropped (found by the improve role 2026-12-12) — fixed 2026-12-12 by the bugfix role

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

**Fix.** No source change was needed: commit `997224b1` (ci) had already corrected the stale
test and its pin. It renamed the test to
`a_successful_re_sign_in_drops_the_snapshot_and_the_flows_recorded_id`, flipped its assertions to
the security contract (empty map after success, and a persisted save point with no remote id),
and added `a_save_reply_landing_during_the_sign_in_flow_cannot_leave_the_old_remote_id` to the
`docs/invariants.md` pin list. The handler's second clear remains at
`src/ui/handlers/browse/sign_in.rs:81`, and the invariant prose already says a success clears the
map. This entry was stale against that fix.

**Validation gap:** none — the existing suite reproduced and confirmed the failure before
`997224b1`; the renamed test and the security test both pin the corrected behavior and pass.

### A successful re-sign-in clears a mid-flow save's remote playlist id while a coverage test still requires it kept (found by the plan role 2026-12-12) — fixed 2026-12-12 by the bugfix role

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

**Fix.** Main already carried the suggested correction when this run started: commit `997224b14`
renamed the coverage test to `a_successful_re_sign_in_drops_the_snapshot_and_the_flows_recorded_id`
in `src/ui/tests/sign_in_tests.rs`, asserted that a success drops the snapshot, the during-flow id,
and the persisted save point's ids, and updated its pin in `docs/invariants.md`.
`sign_in_again_finished`'s success arm still calls `player.saved_playlist_remotes.clear()`, so the
security behavior is unchanged. Temporarily removing that clear makes the renamed test fail at
`src/ui/tests/sign_in_tests.rs:353` with "the success must drop the id a during-flow save recorded
under the previous account"; restoring it makes the test pass.

**Validation gap:** none — the existing suite reproduced and confirmed it; the renamed test passes
on main and fails when the success arm's clear is temporarily removed.

### The sign-in success re-clear drops a remote playlist id a save recorded during the flow, and its test pins the opposite (found by the dedupe role 2026-12-12) — fixed 2026-12-12 by the bugfix role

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
the flow's save the test expects.

**Fix.** The security clear is the intended behavior, and `docs/invariants.md`'s
account-bound remote-id guarantee already pins it: the previous session stays
stored while the flow waits, so a mid-flow save records its playlist id under
that account, and the id must not reach the fresh account. The test now pins
that outcome — the map is empty after success and the success's save point
persists the cleared map — and is renamed from
`a_successful_re_sign_in_drops_the_snapshot_and_keeps_the_flow_save` to
`a_successful_re_sign_in_drops_the_snapshot_and_the_flows_recorded_id`;
`docs/invariants.md`'s Pinned by list names the new test. Every local list keeps
its saved songs and is saved again against the fresh session on its next write.

**Validation gap:** none — the failing test reproduced the disagreement before the change, and the corrected test passes after it.

### `ui::tests::sign_in_tests::a_successful_re_sign_in_drops_the_snapshot_and_keeps_the_flow_save` fails on main, so `make check` exits 2 (found by the feature role 2026-12-12) — fixed 2026-12-12 by the bugfix role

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

**Fix.** The success arm's re-clear is the correct account bound: a save reply that landed
while the flow waited ran under the previous session, which stays stored until the flow stores
the fresh one, so the id it recorded names that account's playlist. The coverage pin was the
stale side of the conflict, not the security code. Its test now asserts the success drops both
the press-time snapshot and the during-flow id and that the success's save point persists the
cleared map; it is renamed
`a_successful_re_sign_in_drops_the_snapshot_and_the_flows_recorded_id`, and the pin list in
`docs/invariants.md` follows. The success arm itself is unchanged.

**Validation gap:** none — the existing suite reproduced the failure deterministically at the
stale assertion; with the success arm's re-clear temporarily removed the rewritten test fails
("the success must drop the id a during-flow save recorded under the previous account"),
and it passes with the re-clear restored.

### Play after Stop drops the list-position number from the replayed track's name (found by the qa role 2026-12-12) — fixed 2026-12-12 by the bugfix role

**Symptom.** With the built-in sample library's All Songs view showing, `--play` starts
`1. The Sample Band - Opening` and the window title carries the documented `1. ` list-position
prefix (docs/usage.md:20-21). `--stop` keeps it (`1. The Sample Band - Opening - nostalgia
[Stopped]`), but the next `--play` restarts the same song as `The Sample Band - Opening -
nostalgia`: it is still the showing All Songs list's first row and the view never changed, yet
the name no longer carries the number that docs/usage.md:895-896 reserves for a track that
"came from a list row", and docs/usage.md:858-859 says Play only restarts the stopped track.

**Reproduce.** From a fresh worktree after `cargo build --locked`, on X11 `:1` with
`WINIT_X11_SCALE_FACTOR=1` and an absolute, owner-only scratch path (relative
`XDG_CONFIG_HOME`/`XDG_RUNTIME_DIR` make the app refuse settings or remote control):

```sh
S=$(mktemp -d); chmod 700 "$S"; mkdir -p "$S/run" "$S/config"; chmod 700 "$S/run" "$S/config"
E="env -u WAYLAND_DISPLAY DISPLAY=:1 WINIT_X11_SCALE_FACTOR=1 NOSTALGIA_SETTINGS_PATH=$S/settings.ini XDG_RUNTIME_DIR=$S/run XDG_CONFIG_HOME=$S/config target/debug/nostalgia"
$E & APP=$!
for i in $(seq 1 40); do [ -S "$S/run/nostalgia.sock" ] && break; sleep 0.5; done
WID=$(xdotool search --onlyvisible --name NOSTALGIA | head -1)
$E --view all-songs; sleep 3
$E --play; sleep 3   # title: 1. The Sample Band - Opening - nostalgia
$E --stop; sleep 2   # title: 1. The Sample Band - Opening - nostalgia [Stopped]
$E --play; sleep 3   # actual: The Sample Band - Opening - nostalgia
xdotool getwindowname "$WID"
```

All four remote commands exit 0. Reading the title after the last `--play` shows the prefix
missing; re-reading after the earlier steps shows it present.

**Expected.** The replay is the same All Songs row, so its name keeps the `1. ` position:
`1. The Sample Band - Opening - nostalgia`.

**Actual.** `The Sample Band - Opening - nostalgia` — the prefix is gone.

**Suspected cause.** The sample song supplies no preview URL, so Play from stopped takes the
resolve/replay path rather than the remembered-preview resume. `replay_resolved` calls
`begin_play(player, *song, None)` (`src/ui/handlers/playback/resolve.rs:77`), and `begin_play`
rebuilds the `known_tracks` entry with `row.map_or(String::new(), …)`
(`src/ui/handlers/playback.rs:352-357`), overwriting the stored `1. ` number with an empty one
even though the track was played from a row this session. The blank number is right for a
launch-restored id with no row context (`current_track_resolved`), not for this in-session replay.

**Fix.** `begin_play` now takes the playlist number from the `known_tracks` entry already
recorded for the id when the play names no row, instead of writing an empty prefix. A row press
still replaces it with the pressed row's 1-based position, so a Play after Stop keeps the `1. `
and a launch-restored id either has no entry or a blank-number one and still shows none. Pinned
by `a_replay_after_stop_keeps_the_rows_playlist_number` (in `src/ui/tests/transport_tests.rs`),
which recorded an empty number before the change.

**Validation gap:** none — the existing replay tests already drive `replay_resolved` into
`begin_play`; the new test adds the number assertion that pins the drop deterministically.

### A Play queued behind a deferred query is dropped when the download settles and the worker drains it as superseding, so the query answers against the newer player (found by the feature role 2026-12-12) — fixed 2026-12-12 by the bugfix role

**Symptom.** `audio::tests::worker::a_play_behind_a_deferred_query_waits_for_the_pending_download` fails in the full suite under load: with plays A, B, and C and B's query deferred, the worker installs only two players. The deferred B query still receives position 11, which is now C's player, so the test reaches its player-count assertion (left 2, right 3) instead of failing the query assertion.

**Cause.** `Command::Play` held C behind B only once C had been read and saw `pending_play.is_some()` plus a deferred query. If C was still in the channel when B's download settled, `settle_finished_play` drained it into `queued` and `queued.iter().any(supersedes_selection)` dropped B's preview without consulting the deferred query, so C started and answered that query with its own player.

**Fix.** `settle_finished_play` now also sees the deferred queue: when a player query is already waiting, a newly drained `Play` does not supersede the finished selection, while a `Stop` still does. The older deferred commands are moved ahead of the newly drained batch, so the waiting query is answered against the installed selection before the newer `Play` starts. The new test `a_play_drained_when_the_download_settles_still_waits_for_the_deferred_query` parks the worker inside the injected device enumeration, releases B's download, and sends C while C is therefore guaranteed unread at settle; it failed in the player count before the fix (left 2, right 3). `docs/invariants.md`'s Play download guarantee and Pinned by list name the behavior.

**Validation gap:** no-repro — the original failure depended on thread scheduling and reproduced only under load, so the regression test uses the existing injected device enumeration to make C unread at settle deterministically.

### A Stop, Pause, or volume change is not handled while a Play or device-switch preview download is in flight (found by the bugfix role 2026-12-12) — fixed 2026-12-12 by the bugfix role

**Symptom.** A `Command::Play`, and a `Command::SetDevice`'s restart of the loaded URL, still
download and decode on the worker's own command loop through `handle_play`. A stalled CDN
holds that download for `preview::PREVIEW_TIMEOUT` (30 s), and every command behind it — Stop,
Pause, a volume change, a newer Play — waits in the channel until it returns. The preload path
serves those commands during its download; these two paths shared the old shape and the same
delayed-silence failure.

**Reproduce.** In `src/audio/tests/worker.rs`, run `serve_commands` on a worker thread with a
fetch fake that blocks on a channel for the played URL. Send `Play("A")`, wait for the fake to
be entered, send `Stop`, and poll the recording player's `stop` call for a couple of seconds:
it does not happen until the fake is released.

**Cause.** `handle_play` calls `fetch(url)` synchronously inside the command loop; the loop
cannot observe the receiver or act on the transport while it runs.

**Fix sketch.** Give the Play install and the device-switch restart the preload seam's shape:
start the fetch on a helper thread bound to a play generation, keep serving transport, gain,
and seek commands, and install or drop the decode when it lands while keeping the existing
supersession rules and the `MAX_CONSECUTIVE_FETCH_FAILURES` accounting for a query answered
before the install.

**Fix.** A `Play` and a device-switch restart now start their fetch on a named `nostalgia-play`
helper thread and store a pending-play handle; `settle_finished_play` installs the decoded preview
when it lands, drops it when a newer `Play` or a `Stop` already superseded it, or stops the old
player and counts the failure. The worker keeps serving `Stop`, `Pause`, `Resume`, volume, balance,
seeks, the equalizer, and device commands while the download runs, defers its player queries until
it settles, and remembers a pause so the installed preview stays paused. A device switch issued
during a `Play` download opens the new sink without restarting the old URL, since the pending
selection installs there.

**Validation gap:** no-fake — the existing suite never held a `Play` download open, so confirming
the delay needed a fetch fake that blocks on a channel, which no test support provided.

### A Stop, Pause, or volume change is not handled while a preload download is in flight (found by the robustness role 2026-12-12) — fixed 2026-12-12 by the bugfix role

**Symptom.** After a play committed, the UI preloaded the likely successor with
`Command::Preload`. `serve_commands_with` ran that download inside the worker's own command
loop, so every command that arrived while it ran waited in the channel: the worker drained and
acted on them only after `fetch` returned. A stalled CDN held the download for
`preview::PREVIEW_TIMEOUT` (30 s). In that window the UI had already applied a Stop (the shared
transport state read stopped) but the current preview kept sounding at its present gain;
Pause, a volume or balance change, a seek, and an output-device switch were delayed the same
way. The `SetDevice` arm's restart through `handle_play` and a `Play`'s own download still have
the same shape (recorded separately under Open); the preload was the clearest fault because
its work is speculative. The existing post-download supersession kept state consistent — a
queued `Play` or `Stop` dropped the preview that was just downloaded — but it could not make
that command take effect any earlier.

**Reproduce.** In `src/audio/tests/worker.rs`, run `serve_commands` on a worker thread with a
fetch fake that, for the successor URL, signals when it is entered and then blocks on a
channel. Send `Play("A")` and let it install, send `Preload("B")`, wait for the entered
signal, send `Stop`, then poll for a few hundred milliseconds for the recording player's
`stop` call (or for a `Finished` query to answer). It does not happen until the fake is
released; a worker that serves commands while the download runs would handle the Stop
immediately.

**Cause.** In `src/audio/player/worker.rs`, the `Command::Preload` arm called `fetch(&url)`
synchronously and only afterwards called `drain_pending` and checked
`supersedes_selection`; the loop could not observe the receiver while `fetch` ran, so up to
30 s of delayed silence on a Stop was possible.

**Fix sketch.** Take preview fetches off the command loop: a named helper thread fetches into
a one-slot result bound to a preload generation and enqueues a wake command; the worker
installs or discards that result on wake while still serving Stop/Pause/volume. The same seam
should cover the `SetDevice` restart and the Play download, which share the root cause. A
narrow first step that shrinks but does not close the window: drain queued commands before
starting a preload fetch and skip the fetch when a queued Stop or Play already supersedes it.

**Fix.** A `Preload` now starts its fetch on a named `nostalgia-preload` helper thread
(`start_preload`) and stores a `PendingPreload` holding the URL and that one download's result
channel. The loop keeps serving every command while the download runs — `Stop`, `Pause`,
`Resume`, volume, balance, seeks, equalizer, device enumeration and switch, `Play`, and
`Preload` — and defers only the player queries (`Position`, `Duration`, `PlaybackFormat`,
`Spectrum`, `Finished`) until it settles, which is the order a query behind a synchronous
download always had. A result is applied only while its own handle is still the pending
download (`settle_finished_preload`), so a reply from a download superseded by a `Play`, a
`Stop`, or a newer `Preload` is dropped with the handle. Play and device-switch downloads still
run on the worker thread and still queue the commands behind them; that residual shape is
recorded as its own Open entry. `docs/invariants.md`'s Preview preload guarantee, Enforced by,
and Pinned by name the behavior and the new test.

**Validation gap:** no-fake — the existing suite never held a preload download open, so
confirming the delay needed a fetch fake that blocks on a channel, which no test support
provided.

### A re-sign-in leaves the previous account's Albums, Songs, or search rows on screen (found by the security role 2026-12-12) — fixed 2026-12-12 by the bugfix role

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

**Fix.** A successful `sign_in_again_finished` now clears the shared `songs` and `albums`
buffers and switches a showing `Albums` or `Songs` view (including an active search, which lives
in `songs`) back to Artists before running `lists::session_ready`. The artists refetch then
replaces that list with the new session's rows, and reopening the level fetches it under the
fresh session. Regression test:
`a_finished_re_sign_in_drops_a_showing_child_level_and_returns_to_artists`
(`src/ui/tests/sign_in_tests.rs`) covers a loaded Songs view, an active search, and a loaded
Albums view; it fails on the pre-fix behavior (view remains `Songs`, rows stay stored) and
passes with the reset.

**Validation gap:** unclear-invariant — the existing `session_ready` test pinned a showing child
view as unchanged, so the successful re-sign-in's cross-account reset had to be reconstructed and
recorded in `docs/invariants.md` before a test could assert it.

### A browse level's cache write can freeze iced's update thread on a contested lock or a wedged fsync (found by the robustness role 2026-12-12) — fixed 2026-12-12 by the bugfix role

**Symptom.** Loading any browse level freezes the whole UI — no redraw, key, mouse, or quit — for as long as the cache write takes. `CacheLock::acquire` polls for up to `CACHE_LOCK_WAIT` (500 ms) while another player holds `browse-cache.json.lock`, and `write_atomically` then calls `File::sync_all` and a parent-directory sync with no bound, so a wedged network home directory or FUSE mount can hold the update thread indefinitely. This contradicts `docs/invariants.md`'s Offline browse cache section, which says a lock still held after the wait "skips that update ... instead of blocking iced's update thread".

**Reproduce.** (1) Start one player so it holds the cache lock across a write (or take `flock` on the sibling `browse-cache.json.lock` for longer than 500 ms), then trigger a browse level whose rows changed in a second player and observe its update loop stop for the remaining lock wait. (2) Point `NOSTALGIA_SETTINGS_PATH` at a directory on a mount whose `fsync` stalls, then trigger any `*Loaded` handler: `handlers::browse::fetch` calls `BrowseCache::write_level` inline, so the update thread never returns.

**Cause.** Every `*_loaded` handler in `src/ui/handlers/browse/fetch.rs` calls `BrowseCache::write_level` on iced's update thread. `write_level_using` performs the whole read-merge-lock-rename there, including `CacheLock::acquire`'s 500 ms poll in `src/settings/cache/lock.rs` and the two unbounded syncs in `settings::atomic_write::write_atomically`.

**Fix sketch.** Move the cache file work to a named writer thread (the shape `settings::writer::BackgroundWriter` already uses), preserving per-level publication order and draining before a sign-in `clear` and at shutdown, or make the lock attempt non-blocking and defer/skip the sync off the update thread with a clear report. Add a test that holds the lock past the wait (and a fake writer that blocks) and asserts the update-thread call returns promptly while reporting the deferred/skipped write.

**Fix.** `BrowseCache::write_level` now only queues the level on the named
`nostalgia-browse-cache-writer` thread (`src/settings/cache/writer.rs`), which runs the same
read-merge-lock-rename as before. The queue keeps only the newest pending rows for each level,
so a burst of navigations stays bounded, and different levels queue independently. A write that
cannot be queued (the OS refused the thread) falls back to the old on-caller path and says so.
`clear` first drains every queued write, then publishes the empty file synchronously, so a fetch
that landed before a sign-in cannot republish its rows afterwards; dropping the cache waits a
bounded time for the worker and reports one still wedged instead of keeping the process alive.
The update thread now does only the level's serialization and queue hand-off.

**Validation gap:** no-fake — the lock half was reproducible with the existing lock, but confirming the stalled-sync half needed a blocking writer injection the suite did not have; the two new tests now provide it.

### A browse fetch started under the old account can still write its rows after a re-sign-in finishes (found by the security role 2026-12-12) — fixed 2026-12-12 by the bugfix role

**Symptom.** After `Sign in again` finishes as account B, a fetch that started while account A
was still stored can land, write A's rows to `browse-cache.json`, and store them in the browse
list; a later failed fetch for that level then serves A's rows as B's library, with the
`cached library — not refreshed` note.

**Source, sink and path.** The source is A's REST reply, captured by a fetch issued before
`AppleMusicService::store_session` stored B. The reply travels as `Message::BrowseReply` through
`browse_reply`'s per-list `is_current` check, which compares only the list's request generation,
not the session; `artists_loaded`, `albums_loaded`, and `songs_loaded` then call
`BrowseCache::write_level`. `store_session` clears the in-memory `RestLibrary` caches and
`sign_in_again_finished` clears the offline cache, but neither invalidates an in-flight UI fetch
nor guards its later write. The sink is `fail_serving_cache`, which reads that level and renders
it. The gap left after the 2026-12-12 fix is the reply that lands *after*
`SignInAgainFinished(Ok)`: the panel's `session_ready` refetches only Artists and the showing flat
list, so an in-flight Albums or Songs reply is still current and writes A's rows.

**Reproduce.** Sign in as A, start a fetch for Albums (or Songs), press `Sign in again` and
complete it as B; let the old fetch land after `SignInAgainFinished(Ok)`, then make B's fetch for
that level fail. Before a fix the list shows A's cached rows; the during-flow half of this path is
now cleared by the successful-reply clear pinned by
`a_reply_landing_during_the_sign_in_flow_cannot_leave_the_old_rows_cached`.

**Fix sketch.** Bind each browse fetch (or at least its cache write) to a session or account
generation captured when the fetch is issued, bump it on `store_session`/`sign_in_again`, and drop
a reply whose generation is stale before it stores rows or writes the cache.

**Fix.** `AppleMusicService::store_session` and `sign_out` now bump a session generation on
`AppleMusicService`, and a browse fetch captures it when issued. `loading::fetch_into` (and the
saved-list resolver in `handlers::save_list::open`) stamps the generation on
`Message::BrowseReply` and drops a reply whose session changed before it is mapped; `browse_reply`
re-checks it on the UI thread before any `*Loaded` handler stores rows or calls
`BrowseCache::write_level`. The new regression test in the existing UI suite drives an Albums
reply to its stamp before the press, completes `SignInAgainFinished(Ok)`, then feeds the old reply:
it leaves the Albums list empty and the cache's albums level unset. `docs/invariants.md`'s Browse
reply freshness and Offline browse cache sections name the guarantee, its enforcement, and the
test.

**Validation gap:** none — the new UI test reproduced the old rows and cache write before the fix and passes after it.

### A `SetDevice` whose named output-device open wedges leaves the audio worker stuck (found by the robustness role 2026-12-12) — fixed 2026-12-12 by the bugfix role

**Symptom.** Picking a device in Preferences (or applying a saved `audio_device=`) can block
`open_named_device` in the platform audio daemon. The caller times out after
`DEVICE_OPEN_TIMEOUT` (5s), but the worker thread is still inside the open, so every later Play,
Stop, Pause, volume change, and playback query queues behind it and never runs for the rest of the
session. The same worker implements the bounded device listing, which now runs on a helper thread;
the named-open path does not have that escape because the opened `MixerDeviceSink` owns a platform
stream and is not portable to move off the worker.

**Reproduce.** Make the player's device factory block forever for a named device (or point it at a
wedged audio daemon), send `Command::SetDevice("Speakers", reply)`, then send
`Command::Play("…")` and `Command::Position(reply)`. The SetDevice caller observes its timeout,
but the Play and Position commands never reach a reply because `serve_commands` is still inside
the device open.

**Cause.** `serve_commands` calls `super::device::open_named_device(name)` directly in
the single command loop. `RodioOutput::set_output_device` bounds only its own channel wait, not the
worker's call, so a hung open has no cancellation and no way to return control to the loop.

**Fix.** `open_default_device` and `open_named_device` now run the blocking platform call on a
named helper thread (`nostalgia-device-open`) through `open_device_within`, which waits at most
`DEVICE_OPEN_TIMEOUT` and otherwise reports `device_open_timeout_error` — naming the picked device
or the host default — so the worker treats it as a refused open and leaves the current device
playing. A refused spawn or a helper that ends without a result is reported as an open failure
rather than falling back to the calling thread. `serve_commands` is therefore never inside the
open: a wedged daemon costs the loop one bound, and the Play, Stop, pause, gain, and query commands
queued behind it then run. The entry's premise that the sink cannot leave the worker does not hold
on this target: `MixerDeviceSink` is `Send` here (cpal's ALSA stream asserts `Send` and `Sync`), so
the opened sink returns to the worker over the channel; a sink opened late by an abandoned helper
is dropped on that helper instead of being installed after the caller was told the open timed out.
`docs/invariants.md`'s Output device guarantee, Enforced by, and Pinned by name the bound and its
tests.

**Validation gap:** no-fake — confirming the wedge needed an injected hanging open, a seam that did
not exist because the production opener called the platform directly; the new `open_device_within`
spawn/bound injection supplies it, and with the bound reverted to a direct call the same test fails
at the SetDevice reply in 0.2 s.

### `settings::cache::tests::a_write_racing_another_cache_keeps_both_levels` can fail under full-suite load when the racing writer's cache-lock wait expires (found by the ci role 2026-12-12) — fixed 2026-12-12 by the bugfix role

**Symptom.** Running the full test suite, the test panicked at `src/settings/cache/tests.rs:383` with
`albums kept`: `first.read_level(LEVEL_ALBUMS)` returned `None`. The cache lock guard had printed
`could not lock the offline browse cache at …/browse-cache.json: another process held the cache
lock for more than 500ms; the albums rows were not cached, so a later failed fetch of that level
may show older rows …`.

**Reproduce.** Run `cargo test --locked` (or `make check`) on a loaded host. The test races a
second writer spawned from the first writer's hook; that writer waits at most `CACHE_LOCK_WAIT`
(500 ms, `src/settings/cache/lock.rs`) for the lock. When the host is busy, the wait expires, the
writer's albums write is dropped, and the final albums read is `None`. The test passes when run
alone (`cargo test --locked --bin nostalgia
a_write_racing_another_cache_keeps_both_levels`) and passed in the same run's other toolchain run.

**Suspected cause.** The test's fixed 500 ms lock timeout is too tight under full-suite
parallelism and shared-host load. The product is not implicated: its write correctly reports the
lock timeout instead of clobbering the first writer's rows.

**Fix.** The race test now uses a test-injected lock wait instead of the product's
`CACHE_LOCK_WAIT`: `CacheLock::acquire` takes the wait (production passes `CACHE_LOCK_WAIT`), and
the test-only `BrowseCache::write_level_waiting` threads it through `write_level_using` beside the
size cap and injected file write. The test gives the second writer ten seconds and makes the first
writer sleep 700 ms after the second starts, holding the lock past the production wait; the second
writer must therefore outlast a hold longer than `CACHE_LOCK_WAIT` and merge the first's artists
level. With the second writer bounded by the production wait the test fails at `albums kept` in
under a second; with the injected wait it passes. The production wait and its timeout report are
unchanged.

**Validation gap:** no-repro — the failure only surfaced under full-suite and shared-host load, so confirming it meant making the test hold the lock past the bounded wait deterministically rather than reproducing the load.

### The OPTIONS menu is clipped to the unshaded content height, losing its last three rows on first launch and ten after the equalizer is hidden (found by the qa role 2026-12-12) — fixed 2026-12-12 by the bugfix role

**Symptom.** Following README.md's Usage section literally — `cargo run` with no saved settings, so the
fixed 1024×768 window opens with the equalizer open and the library docked on Artists — the transport
row's `≡` button opens the OPTIONS menu, but the menu stops after `Preferences…`: the three rows
`docs/usage.md:501-503` lists next — `File info`, `About Nostalgia`, and `Close` — are not drawn,
even though the window keeps unused space below the menu. Hiding the equalizer (the `EQ` button, or
`eq_panel_visible=false` in the settings file) and reopening OPTIONS is worse: the panel is cut after
`Fwd 5 seconds`, with a partially drawn row sliver at the cut, so ten documented rows (`Start of
list` through `Close`) are unreachable. The window stays 1024×768 and the menu has no scrollbar, so
neither a window edge nor the panel explains the loss.

**Reproduce.** Under X11 at 1:1 (`WAYLAND_DISPLAY` unset, `WINIT_X11_SCALE_FACTOR=1`), from a fresh
`cargo build --locked` and a scratch settings file:

```
S=$(mktemp -d "$TMPDIR/qa-options.XXXX"); chmod 700 "$S"
mkdir -p "$S/run" "$S/config"; chmod 700 "$S/run" "$S/config"
printf 'eq_panel_visible=true\nlibrary_view=artists\n' > "$S/settings.ini"
env -u WAYLAND_DISPLAY DISPLAY=:1 WINIT_X11_SCALE_FACTOR=1 \
  XDG_CONFIG_HOME="$S/config" XDG_RUNTIME_DIR="$S/run" NOSTALGIA_SETTINGS_PATH="$S/settings.ini" \
  timeout 120 ./target/debug/nostalgia > "$S/out.log" 2>&1 &
sleep 6
WID=$(DISPLAY=:1 xdotool search --name nostalgia | head -1)   # 1024x768
DISPLAY=:1 xdotool windowfocus "$WID"
DISPLAY=:1 xdotool mousemove 768 131 click 1                 # the ≡ button
sleep 1
DISPLAY=:1 xwd -id "$WID" -silent | convert xwd:- "$S/options.png"
```

(`import -window "$WID"` returned a uniform black frame on this host; `xwd -id` captured the real
frame.) Then rewrite the settings file with `eq_panel_visible=false`, relaunch, and repeat the click
and capture.

**Expected.** The menu draws every row `docs/usage.md:501-503` lists, ending with `Close`, inside the
1024×768 window. The project's own headless test `options_overlay_fits_every_row_in_the_main_window`
(`src/ui/views/tests/options.rs:171`) asserts that all of the overlay's rows fit a 1024×768 window.

**Actual.** With the equalizer open the menu's dark backing ends where the unshaded root view's 1px
bottom outline sits (y=674), and the last row drawn is `Preferences…`; the window continues to y=768.
With the equalizer hidden that outline is at y=487 and the menu is cut there, after `Fwd 5 seconds`.

**Suspected cause.** `src/ui/screen/mod.rs:51-57` wraps the whole main-window tree in
`Container::height(Length::Shrink)` (so the shade bar sizes to its content), and `modal_overlay`
(`src/ui/views/modal.rs:61-101`) lays its `Fill`-sized backdrop and panel out inside that container:
the overlay's usable height resolves to the unshaded content's height, not the window's. The
27-row OPTIONS panel is taller than that content, so it is clipped at 674px with the equalizer open
and 487px with it hidden. The headless test lays the overlay out alone at 1024×768, bypassing the
root's shrink container, so it passes.

**Fix.** `src/ui/screen/mod.rs` now stacks `overlay::apply_overlays` *outside* the
`Length::Shrink` container (and its window-edge border) instead of inside it, so a modal
overlay's `Fill`-sized `Stack` resolves to the whole 1024×768 window while the base tree
still sizes the unshaded window edge and the shade bar to their content. The equalizer-open
and equalizer-hidden cases now both draw every row through `Close`. New test
`options_panel_fits_the_window_with_the_equalizer_shown_or_hidden` lays the root view out at
the real window bounds with both equalizer states; before the fix it failed with
`left: Size { width: 1024.0, height: 582.8 }` where the window height is 768.

**Validation gap:** none — the existing suite reproduced and confirmed it once the root view
was laid out at the real window bounds instead of the overlay alone.

### The remote-command inventory test fails on main because its scanner misses multi-line `remainder_argument` calls (found by the plan role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** `make check` fails on main's tip in
`cli::inventory::the_parser_and_wire_protocol_name_the_same_commands`:
`src/cli.rs accepts remote flags with no wire command: ["add-to-list", "rename-list"]`.
The product commands themselves parse and work; only the new cross-check test is wrong.

**Reproduce.** From a clean checkout of main, run `make check` (or
`make test-one TEST=the_parser_and_wire_protocol_name_the_same_commands`); the test panics with
the message above.

**Cause.** The improve run's `wire_commands_in` (`src/cli.rs`, inventory test module) recognizes a
`remainder_argument` command name only when the literal `remainder_argument(trimmed, "` appears on
one source line. `src/ipc/protocol.rs`'s `add-to-list` and `rename-list` calls are split across
lines (the name is on its own line), so `wire_accepted()` omits both, while the CLI accepts
`--add-to-list` and `--rename-list`. The improve branch was green before its merge; the merge with
the multi-line `rename-list` arm produced a tree whose cross-check was never run.

**Fix.** `wire_commands_in` already remembers that a `remainder_argument(` call began without a
quoted name on its marker line and takes the first quoted literal on the following lines; that
scanner change reached main with `--delete-preset` in a8e45b7d9, so the cross-check passes on
main's tip. This run adds the missing regression pin,
`wire_commands_in_reads_remainder_calls_wrapped_across_lines`, which reads one call whose marker
line ends after the open parenthesis and one whose marker line ends after `trimmed,`; it failed
against the old one-line scanner (`left: []`) and passes against the current one.

**Validation gap:** none — the cross-check test reproduced the missing commands on main, so
confirmation needed no new coverage.

### Rebinding a configurable action leaves its old Shift+letter chord working (found by the improve role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** After a `key-<action>` row moves or unbinds a letter action —
say `key-next=j` — pressing Shift with the action's old letter (Shift+B for
Next) still runs it. The Configurable keymap guarantee in
`docs/invariants.md` says that once an action is moved its old default chord
publishes nothing, and the classic table deliberately treats Shift plus a
letter as the same binding (`Shift+Z` steps back like `Z`). The same leak hits
named-key defaults the classic table also accepts with Shift, such as
Ctrl+Shift+Up after `key-move-browse-selection-up=ctrl+k`.

**Reproduce.** Put `key-next=j` in the settings file, launch, and press
Shift+B: the next track plays instead of nothing. The Preferences key row's
`Set` produces the same saved row, so the panel route reproduces it too.

**Suspected cause.** `shortcuts::suppresses_default` compares an action's
saved-override state against each default chord with exact modifiers, but
`classic_message_for`'s letter and named-key arms allow Shift (and the Ctrl
block allows it too). The unshifted default is suppressed while its shifted
form falls through to the classic table.

**Fix.** `suppresses_default` now swallows an extra Shift exactly where the
classic table tolerates it: when the shifted event matches a moved action's
unshifted default and `classic_message_for` still resolves that shifted chord
to the same action. It leaves the shifted chord alone when the classic table
sends it to a different action (Shift+V still fades out after Stop moves, and
Ctrl+Shift+R still shuffles after Ctrl+R moves) or when the chord is the
action's own new binding. `docs/invariants.md`'s Configurable keymap
guarantee and Pinned by list name the shifted rule and the two tests.

**Validation gap:** unclear-invariant — the guarantee said a moved action's old chord publishes nothing but not how the classic table's Shift tolerance applied, so the fix first reconstructed that rule (swallow the shifted form only when the classic table still sends it to the same action) and recorded it in `docs/invariants.md`.

### Opening the playlist or visualization window makes `--quit` panic the player on exit (found by the qa role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** With the playlist window or the visualization window opened during the session, `--quit`
returns 0 but the player process panics on its way out instead of exiting cleanly: `wait` on the
player reports exit status 101, and its stderr ends with

```
thread 'main' (...) panicked at .../iced_winit-0.14.0/src/lib.rs:508:1:
`async fn` resumed after completion
```

The final settings save still lands (the settings file is complete after the panic), so the loss is
the crash itself and the failed process status a script sees, not saved state. Quitting with neither
window ever opened exits 0 with no panic, and opening then closing the window before `--quit` still
panics, so merely creating the secondary window once is enough.

**Reproduce** (from the worktree, with a private scratch dir on `:1`):

```sh
cargo build --locked
S=$(mktemp -d); mkdir -p "$S/run" "$S/cfg"; chmod 700 "$S" "$S/run" "$S/cfg"
printf 'volume=50\n' > "$S/cfg/settings.ini"
timeout 60 env -u WAYLAND_DISPLAY DISPLAY=:1 WINIT_X11_SCALE_FACTOR=1 \
  XDG_RUNTIME_DIR="$S/run" XDG_CONFIG_HOME="$S/cfg" \
  NOSTALGIA_SETTINGS_PATH="$S/cfg/settings.ini" target/debug/nostalgia >"$S/out.log" 2>&1 &
APP=$!
for i in $(seq 1 100); do [ -S "$S/run/nostalgia.sock" ] && break; sleep 0.2; done
env XDG_RUNTIME_DIR="$S/run" XDG_CONFIG_HOME="$S/cfg" \
  NOSTALGIA_SETTINGS_PATH="$S/cfg/settings.ini" target/debug/nostalgia --playlist-window
env XDG_RUNTIME_DIR="$S/run" XDG_CONFIG_HOME="$S/cfg" \
  NOSTALGIA_SETTINGS_PATH="$S/cfg/settings.ini" target/debug/nostalgia --quit
wait "$APP"; echo $?   # 101
```

`--visualization-window` reproduces the same panic, alone or together with the playlist window.

**Expected.** `--quit` exits the running player through the title bar's close path and the player
process ends successfully (status 0), as it does when no secondary window was opened.

**Suspected cause.** iced 0.14's multi-window runner (`iced_winit::run_instance`, lib.rs:508) polls a
secondary window's task after it has completed when the main window closes; the product keeps a
`window::run` future per playlist/visualization window alive across `--quit`.

**Fix.** The bounded run showed the collision needs a quit that arrives while a secondary window's
`window::open` task is still in flight: iced handles the exit from inside its `Control::CreateWindow`
recursion and then polls its already-completed `run_instance` future. A quit now defers when
`WinampPlayer::playlist_window_opening` or `visualization_window_opening` holds an id, and
`handlers::window::quit_when_windows_opened` exits once the matching
`Message::WindowOpened`/`VisualizationWindowOpened` (or `Message::WindowClosed`) confirms it. A
quit after the open settles still exits at once. The same bounded repro now exits 0 with no panic
for the playlist and visualization windows, including quitting immediately after the open request
and closing a window before its open lands.

**Validation gap:** unclear-invariant — the existing suite had no offline check that a quit waits
for an in-flight secondary open, and the real X11 run was needed to see that the collision is with
iced's window-creation recursion; the reconstructed guarantee is recorded in `docs/invariants.md`
under the playlist-window section.

### A Save list panel's delete reopens a saved list whose ids are still resolving (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Open a saved list from Playlists (its ids resolving in the hidden Songs buffer),
press Back, open a different loaded song list such as All Songs, open the `Save list` panel,
and delete the first list by typing its name. When the resolution answers, the current view
switches to Songs and shows the deleted list.

**Reproduce.** `deleting_a_list_by_name_with_its_resolution_in_flight_does_not_reopen_it` in
`src/ui/tests/save_list_tests.rs`; it failed before the fix with the view at `Songs` instead of
`AllSongs`.

**Cause.** `delete_selected_saved_list` cancelled the deleted list's pending resolution, but
`delete_list_submitted` (the panel's `Delete` button) removed the entry and left
`resolving_saved_list` current, so `UserPlaylistLoaded` applied its late reply.

**Fix.** Both delete paths share `cancel_pending_resolution`, which invalidates the resolution
only when it names the list being deleted and its generation is current, storing the hidden
songs buffer empty. `docs/invariants.md`'s Saved playlists guarantee now says so.

**Validation gap:** unclear-invariant — the guarantee that both saved-list deletion paths
cancel their list's pending resolution had to be reconstructed from the context-menu path and
written into `docs/invariants.md`; the panel bullet covered only the showing rows.

### A Rename list panel shows an old Apple Music sync's note (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Signed in, save a list to Apple Music (the panel keeps its `Saving to Apple
Music…` note while the POST runs), close the panel, then open the shared naming panel through
the Playlists context menu's `Rename list` row. When the old POST answers, the rename panel's
note line changes to that old save's outcome (`Saved to Apple Music`, or a failure note) even
though the rename panel has issued no save. The saved lists themselves are correct; only the
visible note is stale.

**Reproduce.** `signed_in_player_showing_songs`, open the Save list panel, name it `Mix`,
submit, capture the `Message::SaveListSynced` the task produces, show the Playlists view with
that saved list's sentinel row, open `Rename list` on it, then feed that message to `update`:
the note becomes `Some("Saved to Apple Music")` instead of `None`. The pinned test is
`a_save_sync_from_before_a_rename_panel_opened_changes_no_note` in
`src/ui/tests/save_list_tests.rs`; it failed before the fix with that stale success note.

**Cause.** The earlier sync-epoch fix bumped `save_list_sync_epoch` in `toggle_save_list`'s
open path only. `rename_list_selected` opens the same panel directly, so an in-flight reply
from before the rename panel opened still matched the epoch.

**Fix.** `rename_list_selected` bumps `save_list_sync_epoch` when it opens the panel, so the
rename panel starts a fresh sync session like the Save list toggle's open. `docs/invariants.md`'s
Saved playlists guarantee names both opening paths.

**Validation gap:** unclear-invariant — the guarantee that every path opening the naming panel
starts a fresh sync session had to be reconstructed from the epoch fix's intent and written into
`docs/invariants.md`, since the invariant only named the toggle's open.

### A Save list panel's in-flight Apple Music sync writes its note into a reopened panel (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** With Apple Music signed in, save the showing song list (the panel
shows `Saving to Apple Music…`), close the panel, and reopen it. When the
earlier create request answers, its `Saved to Apple Music` (or failure) note
lands in the fresh panel even though no save was made there. Two saves from
one open panel likewise let the first reply overwrite the second's in-flight
note. The saved lists themselves were always correct; only the visible note
went stale.

**Reproduce.** In `src/ui/tests/save_list_tests.rs`,
`a_save_sync_from_a_closed_and_reopened_panel_changes_no_note` captures the
first save's `SaveListSynced` reply, toggles the panel closed and open, then
applies the reply: before the fix the reopened panel's note was
`Saved to Apple Music` instead of `None`. `an_older_save_sync_does_not_replace_a_newer_saves_note`
captures a first save's reply, makes a second save, then applies the first
reply: before the fix it replaced `Saving to Apple Music…` with
`Saved to Apple Music`.

**Cause and fix.** `save_list_synced` wrote the note unconditionally; the
reply carried no identity for the panel session that issued it. The player now
has `save_list_sync_epoch`, bumped when the panel opens and after each accepted
signed-in save; `sync_into` and `Message::SaveListSynced` carry the captured
id, and the handler writes a note only while it still matches. A stale failure
is still logged to stderr; a stale success is dropped.

**Validation gap:** unclear-invariant — the doc comment claimed a playlist
create request could not be superseded, so it had to be reconstructed that a
settled sync must be bound to the panel session that issued it; the guarantee
is now recorded in `docs/invariants.md`.

### A re-opened Save list panel shows an old Apple Music sync's note (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Signed in, save a list to Apple Music (the panel keeps its `Saving to Apple
Music…` note while the POST runs), close the panel, and reopen it. When the old POST answers,
the fresh panel's note line changes to that old save's outcome (`Saved to Apple Music`, or a
failure note) even though the reopened panel has issued no save. Two saves from one open panel
have the same fault: the first reply replaces the second save's in-flight note. The saved lists
themselves are correct; only the visible note is stale.

**Reproduce.** `signed_in_player_showing_songs`, open the panel, name it `Mix`, submit, capture
the `Message::SaveListSynced` the task produces, close and reopen the panel, then feed that
message to `update`: the note becomes `Some("Saved to Apple Music")` instead of `None`. The
pinned tests are `a_save_sync_from_a_closed_and_reopened_panel_changes_no_note` and
`an_older_save_sync_does_not_replace_a_newer_saves_note` in `src/ui/tests/save_list_tests.rs`;
both failed before the fix with that stale success note.

**Cause.** `save_list::sync_into`'s reply carried only the list name and result, and
`save_list_synced` wrote the note unconditionally. `sync_into`'s own doc claimed a playlist
creation could not be superseded, which is false once the panel session or a newer save replaces
it.

**Fix.** `WinampPlayer::save_list_sync_epoch` is bumped when the panel opens and on each accepted
signed-in save; `Message::SaveListSynced` carries the epoch and `save_list_synced` writes the note
only while it still matches. A stale failure is still logged on stderr; a stale success is
dropped. `docs/invariants.md`'s Saved playlists guarantee records the binding.

**Validation gap:** unclear-invariant — the code and its doc asserted a create request could not
be superseded, so the guarantee that a sync reply binds to the panel session it was issued from
had to be reconstructed and written into `docs/invariants.md`.

### A deleted saved list's in-flight resolution reopens it after its row is gone (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Open a saved list from the Playlists view, press Back to Playlists
before its ids finish resolving, and delete that row with the context menu's
`Delete list`. When the earlier resolution lands, it switches to the Songs view
and shows the songs of the saved list whose row and settings entry were just
deleted.

**Reproduce.** In `src/ui/tests/save_list_tests.rs`, the regression test
`a_deleted_saved_lists_in_flight_resolution_does_not_reopen_it` drives that
sequence: capture the resolution reply, back out to Playlists, delete the row,
then apply the reply. Before the fix it ended on `CurrentView::Songs`; after the
fix it stays on Playlists.

**Cause and fix.** The reply was bound to the shared songs list's request
generation, which deletion did not touch. `delete_selected_saved_list` now
invalidates the resolution only when it belongs to the deleted list (tracked by
`WinampPlayer::resolving_saved_list` with the request generation it was issued
under), empties the hidden songs buffer, and leaves another saved list's
pending resolution alone.

**Validation gap:** unclear-invariant — no test pinned that deleting a saved
list must invalidate its in-flight resolution; the guarantee was reconstructed
from the asynchronous-result binding principle and is now recorded in
`docs/invariants.md`.

### A deleted saved list's in-flight resolution reopens it after its row is gone (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Open a saved list from the Playlists view, press Back to Playlists
before its ids finish resolving, and delete that row with the context menu's
`Delete list`. When the earlier resolution lands, it switches to the Songs view
and shows the songs of the saved list whose row and settings entry were just
deleted.

**Reproduce.** In `src/ui/tests/save_list_tests.rs`, the regression test
`a_deleted_saved_lists_in_flight_resolution_does_not_reopen_it` drives that
sequence: capture the resolution reply, back out to Playlists, delete the row,
then apply the reply. Before the fix it ended on `CurrentView::Songs`; after the
fix it stays on Playlists.

**Cause and fix.** The reply is bound to the shared songs list's request
generation, which deletion did not touch. `delete_selected_saved_list` now
invalidates the resolution only when it belongs to the deleted list (tracked by
`WinampPlayer::resolving_saved_list`), empties the hidden songs buffer, and
leaves another saved list's pending resolution alone.

**Validation gap:** unclear-invariant — no test pinned that deleting a saved
list must invalidate its in-flight resolution; the guarantee was reconstructed
from the asynchronous-result binding principle and is now recorded in
`docs/invariants.md`.

### First launch's Artists view clips two artist rows, the list footer, and the docked library's transport strip below the 1024×768 window (found by the qa role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Following README.md's Usage section literally — `cargo run` with no saved settings — the
player opens its fixed 1024×768 main window with the equalizer open and the docked library on the
Artists view (both are the documented first-launch defaults: docs/usage.md:90 and :129). The Artists
list's viewport is only one row tall: row 1 (`The Sample Band  2 albums`) is visible, but rows 2
(`Echo Chamber  1 album`) and 3 (`Mono Tones`) and the artists footer (`3 artists - 3 albums`,
docs/usage.md:83-86) are drawn below the window's bottom edge, and the docked library's compact
transport strip (`Previous/Play/Pause/Stop/Next`, time readout, volume slider —
docs/usage.md:132-137) is entirely off-window. The window is not resizable (`src/ui/mod.rs:91`), so
there is no way to reveal them without knowing to hide the equalizer; wheel-scrolling the list can
bring rows 2 and 3 into the one-row viewport, but never the footer or transport strip.

**Reproduce.** From a clean checkout at main, under X11 at 1:1 (`WAYLAND_DISPLAY` unset,
`WINIT_X11_SCALE_FACTOR=1`, where `import -window` works), with a fresh settings file that has no
`eq_panel_visible=` line:

```
cargo build --locked
S=$(mktemp -d "$TMPDIR/qa-artists.XXXX")
mkdir -p "$S/run" && chmod 700 "$S/run"
printf 'volume=0.5\nbalance=0\nrepeat=false\nshuffle=false\nshade=false\nplaylist_window_visible=false\nvisualization_window_visible=false\n' > "$S/settings.ini"
env -u WAYLAND_DISPLAY DISPLAY=:1 WINIT_X11_SCALE_FACTOR=1 \
  XDG_CONFIG_HOME="$S/config" XDG_RUNTIME_DIR="$S/run" NOSTALGIA_SETTINGS_PATH="$S/settings.ini" \
  timeout 90 ./target/debug/nostalgia > "$S/out.log" 2>&1 &   # kill this pid when done
WID=$(DISPLAY=:1 xdotool search --name nostalgia | head -1)    # 1024x768
DISPLAY=:1 import -window $WID "$S/open.png"
DISPLAY=:1 xdotool mousemove 694 131 click 1                  # the EQ button hides the equalizer
sleep 1
DISPLAY=:1 import -window $WID "$S/hidden.png"
```

**Expected.** The default state draws the whole docked library the docs describe: all three sample
artists with their album counts, the `3 artists - 3 albums` footer beneath them, and the compact
transport strip beneath that (docs/usage.md:126-140). Hiding the equalizer moves the same content up
into the freed height without changing it (docs/usage.md:89-90).

**Actual.** In `open.png` the window ends immediately below the single visible artist row: only row
1 is drawn — rows 2 and 3, the artists footer, and the whole compact transport strip are absent
(wheel-scrolling the list brings rows 2 and 3 through the one-row viewport, but never the footer or
the strip). Clicking `EQ` at (694,131) and capturing again shows the same Artists view with all
three rows, the `3 ARTISTS - 3 ALBUMS` footer, and the transport strip inside the identical
1024×768 window — so the content exists; the default layout overflows the fixed height.

**Suspected cause.** The root column (`src/ui/screen/normal.rs`) stacks the player panels (title bar,
Now Playing bar, seek bar, transport row, and the open equalizer) above the docked library, and at
the Artists view `src/ui/screen/library.rs:174-182` pushes each of the eight view-selector buttons
(`All Songs`, `All Albums`, `Playlists`, `Genres`, `Years`, `Composers`, `Recently Added`, `Recently
Played`) as its own column row. Together with the open equalizer that makes the content
taller than iced's fixed 1024×768 window, and iced clips the overflow. No test pins the docked
library's footer inside the window: `src/ui/views/tests/options.rs:167-178` does that for the OPTIONS
menu only, while `src/ui/layout_capture.rs` offers `capture_text_in_window` for exactly this check.
(Not the artist data: the sample library supplies three artists, as the EQ-hidden capture shows.)

**Validation gap:** real-run-needed — no offline test laid the first-launch root out at the window's real 1024×768 bounds, so the original confirmation needed a real X11 screenshot run; the new in-window layout capture now covers it offline.

### The keyboard module doc calls Alt+E a library toggle (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** The module doc at the top of `src/ui/shortcuts.rs` said "Alt+E and
Alt+G to show or hide the library and equalizer panels". The table binds Alt+E
to `Message::TogglePlaylistWindow` (the separate playlist editor window) and
Alt+G to `Message::ToggleEqualizerPanel`; `docs/usage.md` and the
`panel_shortcut` doc already described that mapping, so the module doc — the
first reference a maintainer reads — sent Alt+E to the wrong panel.

**Reproduction.** `grep -n 'show or hide the library' src/ui/shortcuts.rs`
matched the module doc before the fix while the `panel_shortcut` mapping and
`docs/usage.md:386-387` named the playlist editor window. The new
`the_shortcut_module_doc_names_what_alt_e_and_alt_g_toggle` test joins the
module-doc lines and reads them; it failed on the stale wording before the fix
and passes now.

**Cause.** The doc sentence predates the separate playlist editor window (the
Alt+E binding was documented when that panel was still the library) and was not
re-synced when `panel_shortcut` and `docs/usage.md` changed.

**Fix.** The module doc now says Alt+E and Alt+G open or close the playlist
editor window and show or hide the equalizer panel, matching `panel_shortcut`
and the usage reference. No behavior changed.

**Validation gap:** no-observability (closest) — a stale module-doc sentence
leaves no runtime trace; the new source scan is what observes it, and it failed
on the old wording before the fix.

### An `eq_custom_preset=` line splits its whole comma tail before rejecting the count (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** A damaged or hand-edited `eq_custom_preset=` line can carry as many
comma-separated fields as the settings file's 1 MiB read cap allows. Parsing it allocated a
`Vec` holding one `&str` per field just to discover that the count was not
`BAND_COUNT + 1`, and scanned the whole tail on every launch.

**Reproduction.** `parse_eq_custom_curve` over an iterator of 20 curve fields examined all 20
before the fix; with a curve of `BAND_COUNT + 1` fields it needs to inspect only one more. The
new `eq_custom_curve_parse_stops_at_one_field_past_the_curve` test failed at 20 examined and
now passes at `BAND_COUNT + 2` (12).

**Cause.** `Settings::parse_eq_custom_preset` in `src/settings/text/keys.rs` ran
`curve.split(',').collect::<Vec<&str>>()` before its field-count check.

**Fix.** A `parse_eq_custom_curve` helper fills a fixed `[f32; BAND_COUNT + 1]` from the
iterator, then accepts only when no field follows; a wrong-count line is refused after one
field past the curve without allocating its tail. `docs/invariants.md` records the bound.

**Validation gap:** no-observability (closest) — the over-allocation left no behavioral trace;
the new test observes the scan by counting fields, and failed at 20 examined before the fix.

### A Play URL success superseded by a newer play is recorded as the last-played URL (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Submit a URL, then start another play (a browse row or a transport step) before the
URL task settles. `AppleMusicService::play_url` sees its `RequestGeneration` is stale and returns
`Ok(())` without playing, but `Message::PlayUrlSettled` carried only the panel epoch, so the UI
closed the panel and recorded the URL in `last_play_url=` even though the backend never received
it. The next open then seeded a URL that had never played.

**Cause.** The service answers a superseded request with `Ok`, not an error; the settle path
compared only `play_url_epoch`, which a different play path does not bump. `TrackPlayed` already
binds a play outcome to `plays_generation`; `PlayUrlSettled` did not carry that token.

**Fix.** `PlayUrlSettled` carries the task's `generation`; `play_url_settled` applies an `Ok` only
while it still matches `plays_generation`. A stale `Ok` leaves the panel, its typed URL, and the
remembered URL alone.

**Validation gap:** unclear-invariant — the Play URL guarantee said only that an `Ok` closes the panel, so the generation binding had to be reconstructed and is now recorded in `docs/invariants.md`.

### Settings reports echo an unbounded key or keysym value to stderr (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** A settings file whose unrecognized key, `key-<action>` action name, or malformed
keysym value is very long makes startup print that whole text in the line's report. The file
store reads up to 1 MiB and prints up to 20 individual reports, so a hand-edited or damaged file
can flood the terminal with many megabytes of key text at launch.

**Reproduction.** `Settings::from_text_with_reports` on a line with a 207-character unknown key
followed by `=1`, or on `key-play=` followed by a 201-character malformed keysym, returned a
report containing the full key or value. The report for a stray line with no `=` was already
bounded.

**Cause.** In `src/settings/text/reports.rs`, `unknown_key_report`,
`unusable_value_report`, and `unusable_key_binding_report` escaped the whole key (and, for the
last, the whole value) through `escaped`, while `not_a_key_value_line_report` cut its line echo
to `REPORT_ECHO_LIMIT` first.

**Fix.** One `echo_bounded` helper now performs the limit-then-escape echo for a stray line, a
settings key, and a keysym value, so none of the untrusted text can fill the report with its
tail.

**Validation gap:** none (closest) — the existing suite had no long-key or long-value case, but a
direct unit test reproduced it without a fake or a real bounded run.

### Remote control accepts a `play-url` URL containing a control character (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** `parse_line("play-url https://example.com/a\tb")` returned
`Ok(PlayUrl("https://example.com/a\tb"))`: the listener delivered the control character to the UI and
echoed it raw in `ok play-url https://example.com/a\tb`. The `--play-url` client already refused such
a value, but any local process can connect to the socket and bypass the client.

**Cause.** The `play-url` branch of `ipc::parse_line` trimmed the remainder into a URL but never
checked it for control characters, so the listener's own boundary accepted what the CLI rejected.

**Fix.** After trimming, `parse_line` refuses a URL containing any control character with
`play-url contains a control character`; surrounding whitespace on an ordinary URL is still trimmed.
The regression test `a_play_url_with_an_embedded_control_character_is_refused` covers tab, carriage
return, DEL, and NUL and fails before the fix (the tab case returned `Ok(PlayUrl(…))`).
`docs/invariants.md` records the listener guarantee and pins the test.

**Validation gap:** unclear-invariant — the listener's grammar did not say whether its URL may carry control characters; the reconstructed guarantee (refused, matching the CLI) is now in `docs/invariants.md`.

### Remote control's `play-url` accepts a control character inside the URL (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom:** A `play-url` line written straight to the listener's socket with a tab, CR, DEL, or
NUL inside the URL was accepted and delivered to the UI, while the `--play-url` client refused the
same value. The line protocol carries one command per line, so the listener's half of the guard was
missing.

**Reproduce:** `ipc::parse_line("play-url https://example.com/a\tb")` returned
`Ok(Command::PlayUrl("https://example.com/a\tb"))` before the fix; the new test
`a_play_url_with_an_embedded_control_character_is_refused` failed on it with
`left: Ok(PlayUrl("https://example.com/a\tb"))` and passes after.

**Cause:** `parse_line` trimmed the `play-url` remainder and returned it without the client's
control-character check, so only `--play-url` enforced the protocol rule. It now refuses any
control character in the trimmed URL, while control characters in the surrounding whitespace stay
ignored like every other line's trailing newline.

**Validation gap:** unclear-invariant — the remote-control guarantee said only that the URL was
trimmed, so the protocol's control-character rule had to be reconstructed and is now written in
`docs/invariants.md` (remote-control section), with the listener and client tests pinned there.

### CLI `--play-url` accepts an embedded newline and plays a prefix while reporting the command refused (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** `nostalgia --play-url $'https://example.com/live\nstop'` delivered a play-url command
for the text before the newline — the player played `https://example.com/live` — while the client
printed `the player answered "ok play-url https://example.com/live", not an acceptance` and exited
with status 1.

**Cause.** `cli::play_url_action` accepted every non-blank trimmed value, including an embedded
control character. The socket protocol carries one command per line: `ipc::parse_line` trims the
listener's first line and echoes `ok play-url <prefix>`, but `ipc::refusal` compares that reply
with `Command::line()`, which still carried the newline and the text after it, so the acceptance
looked like a different answer. Other embedded control characters survive the line intact, but the
same rule refuses them so none can reach the player from the CLI.

**Fix.** `play_url_action` now refuses a trimmed value containing any control character, reported
by the existing `--play-url` usage error with the typed value `Debug`-escaped; surrounding
whitespace is still trimmed away as before. `docs/usage.md` states the new rule. The regression
test `play_url_refuses_control_characters_inside_the_url` covers a newline, carriage return,
tab, and DEL, and fails before the fix (the newline case returned
`Remote(PlayUrl("https://example.com/a\nb"))` instead of `PlayUrlArgument`).

**Validation gap:** none — closest fit: no existing test fed a control character through the CLI, so the suite never saw the mismatch; the new CLI test reproduces it deterministically.

### CLI `--play-url` with surrounding whitespace plays the URL but reports the command refused (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** `nostalgia --play-url "  https://example.com/live.mp3  "` started the stream but
printed `the player answered "ok play-url https://example.com/live.mp3", not an acceptance` and
exited with status 1: the player accepted and played the URL while the client called it refused.

**Cause.** `cli::play_url_action` kept the argument "as typed" in `Command::PlayUrl`, but
`ipc::parse_line` trims the URL off the wire line and the listener echoes the trimmed
`ok play-url <url>`; `ipc::refusal` compares that reply with `Command::line()`, which still carried
the padding, so the acceptance looked like a different answer. Both the Play URL panel's submit and
the socket parser already trim, so the CLI was the only entry point that did not.

**Fix.** `play_url_action` trims the value before building `Command::PlayUrl` (inner spaces and
punctuation survive; a whitespace-only value is still the usage error, reported with the original
text). `docs/usage.md` and `docs/invariants.md` say the surrounding whitespace is trimmed, and the
invariants list names the new test
`play_url_trims_surrounding_whitespace_from_the_url`, which fails before the fix
(`Remote(PlayUrl("  https://example.com/live.mp3  "))` vs the trimmed command) and passes after.

**Validation gap:** none — closest fit, since no existing test fed a whitespace-padded URL through the CLI: the suite never observed the mismatch, and the new CLI test reproduces it deterministically.

### Streamed audio grows the forward buffer without bound until the player runs out of memory (found by the security role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Playing an open-ended preview URL — the Play URL panel, or an API-supplied
`preview_url` whose response is chunked or typed `audio/mpeg`/`audio/aacp` — keeps every byte it
has read in memory. A long radio stream, or a hostile server that never stops sending, grows the
process RSS for as long as the stream lasts and ends in an OOM kill instead of a reported error.

**Source, sink, and path.** The untrusted source is the preview URL and the response body. The URL
is API-supplied (or typed into Play URL), and `ensure_preview_url_is_valid` /
`preview_url_problem` check only scheme, host, and control characters; the body's length and shape belong to the server.
`fetch_audio_cached` in `src/audio/preview.rs` chooses the streaming branch when `streams_by_shape`
sees no known length plus a streamed-audio shape, and `decode_streaming_audio` wraps the response
body in `BufferingReader` from `src/audio/buffering.rs`. That adapter's `Read::read` appends every
byte handed out to `self.buffer` (`self.buffer.extend_from_slice(&buf[..read])`) and never drops
any, because `Seek` must answer from the bytes already read. The streaming agent deliberately has
no global body timeout (`stream_agent` in the same file), so nothing else stops the growth. The
finite download path is capped at `MAX_PREVIEW_BYTES`; the streaming path has no corresponding
bound on the retained buffer.

**Reproduction.** A chunked `audio/mpeg` response that keeps sending valid MPEG frames is enough;
leave it playing and watch the process RSS rise with the bytes received. A unit-level reproduction
is `BufferingReader::new(std::io::repeat(...))` read in a loop: the private buffer's length equals
the total bytes read and never stops growing. The existing streaming tests cover only short bodies.

**Expected.** Memory should stay bounded while a stream plays: stop retaining bytes once the
decoder no longer needs them (a bounded window for the format probe), spill the retained bytes to
disk, or cap the retained buffer and end the stream with a reported failure. Any of those has to
preserve the documented seek-within-read-bytes behavior or deliberately narrow it for streams.

**Suspected cause / missing check.** `BufferingReader` has no `MAX_STREAM_BUFFER_BYTES` and never
discards consumed bytes; the streaming branch intentionally omits the finite-preview cap, but its
comment assumes the only cost is memory retained for the stream's life. Choose the policy (bounded
window, spill, or a hard cap) and enforce it in the adapter/worker, with a test that reads far more
than the bound.

**Validation gap:** no-fake — confirming the growth needed an endless synthetic source that the streaming suite did not have; `std::io::repeat` supplied it in a new unit test.

### Settings merge omits the visualization window size, so the crate does not build and a save would revert another player's resize (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** At the tip that merged the two-player settings merge with the visualization-window-size
persistence, `cargo check` fails with `error[E0063]: missing field 'visualization_window_size' in
initializer of 'settings::Settings'` at `src/settings.rs:887`: the merge's exhaustive field list
predates the newer setting. A save from a player that had not resized would also revert another
player's remembered size instead of merging it.

**Cause.** `Settings::merged_with` lists every field explicitly, and that list omitted
`visualization_window_size`.

**Fix.** The merge now keeps this process's size when it changed since load and otherwise takes
the file's value, like every other field. `docs/invariants.md` `## Settings persistence` names the
new test. The regression test
`a_save_keeps_a_visualization_window_size_another_store_changed_since_this_store_loaded` seeds
480×270, has one store resize to 700×420, has a second store change only the volume, and checks
both survive; before the fix its test build failed with the error above, and after it the test
passes.

**Validation gap:** none — `cargo check` and the new test reproduced the failure directly.

### Two players sharing a settings file overwrite each other's changes (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** With two players running against one `settings.ini`, each saves a whole snapshot
built from its own load-time state, so the last player to save silently reverts every setting
the other player changed since it loaded (for example, a volume change disappears when the other
player later changes the balance).

**Cause.** `FileStore::save` always rendered its caller's snapshot, even when the file on disk
held a newer value for a field this process never touched.

**Fix.** A store keeps the snapshot it loaded and, before staging a save, reads the current file
and merges field by field: a field this process changed since the load keeps its value, and a
field it left alone takes the on-disk value. The merge is skipped when the file cannot be read or
has any unusable line, so a damaged file cannot turn a missing value into a default that
overwrites a kept one. `Settings::merged_with` holds the field list; `FileStore::merged_for_save`
performs the read. The regression test
`a_save_keeps_a_setting_another_store_changed_since_this_store_loaded` failed before the fix
with the second save reverting the first player's volume (0.25 instead of 0.9).

**Validation gap:** none — the new test drives both stores through the real file and reproduced
the overwrite before the fix.

### Settings file: a saved playlist window size above 65,535 is adopted and opened as an enormous window (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

`parse_window_size` accepted any positive finite pair, so a damaged or hand-edited
`playlist_window_size=1e38,1e38` line loaded, `adopt_saved_settings` copied it to
`WinampPlayer::playlist_window_size`, and `playlist_window_target_size` (which only raises the
minimum) passed it to `iced::window::open`, asking the window system for a window no display can
hold. 65,535 is the largest dimension a 16-bit X11 window request can carry; larger values are now
malformed and skipped like a zero or negative pair, leaving the setting unset (the 550×320
default) unless an earlier line set it. The existing
round-trip test's bad-value list pins `65536,420`, `700,65536`, and `1e38,1e38`, and the accepted
boundary `65535,65535`.

**Validation gap:** none — the existing settings parse test harness confirmed the acceptance with one added case; no new fixture or observer was needed.

### Settings file: a malformed duplicate keeps the earlier value while stderr says it keeps its default (found by the qa role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** A settings file with a valid line followed by a malformed duplicate of the same key
loads the earlier value, but the diagnostic for the malformed line says the setting "keeps its
default". With `repeat=true` on line 1 and `repeat=yes` on line 2, launch prints `ignoring
settings line 2: the 'repeat' value cannot be used, so that setting keeps its default; the other
settings lines still load`, yet the player is running with Repeat on and the next save writes
`repeat=true`. `docs/usage.md:565` documents the opposite ("A missing or malformed entry falls
back to its default"), so a hand edit meant to turn the flag off leaves it on while the warning
says it was turned off.

**Repro.** From a checkout whose binary is built per the README:

```
SCR=$(mktemp -d)
mkdir "$SCR/run"
printf 'repeat=true\nrepeat=yes\n' > "$SCR/settings.ini"
env -u WAYLAND_DISPLAY DISPLAY=:1 XDG_RUNTIME_DIR="$SCR/run" \
  NOSTALGIA_SETTINGS_PATH="$SCR/settings.ini" target/debug/nostalgia &
# wait for the window and the socket (the launch already printed the line-2 report), then
# force one whole-snapshot save:
env -u WAYLAND_DISPLAY DISPLAY=:1 XDG_RUNTIME_DIR="$SCR/run" \
  NOSTALGIA_SETTINGS_PATH="$SCR/settings.ini" target/debug/nostalgia --volume 40
grep '^repeat=' "$SCR/settings.ini"
```

**Expected.** The saved value is `repeat=false`, the documented default a malformed entry falls
back to (and the value the report claims is in effect); the launch still prints its one line for
line 2.

**Actual.** The launch prints the "keeps its default" line for line 2, but `grep` prints
`repeat=true`: the earlier valid line still stands and is what the next save persists.

**Suspected cause.** `Settings::from_text_with_reports` in `src/settings/text/mod.rs` skips a
value it cannot parse without resetting that key, so an assignment from an earlier line survives;
the report built in `src/settings/text/reports.rs` assumes no earlier assignment and says the
field keeps its default. Either reset the key to its default on a malformed value (matching the
doc and the message), or report that the line was skipped and an earlier value stands, and update
`docs/usage.md`'s sentence to match.

**Fix.** Took the second option: the parse still skips the malformed line and keeps the earlier
value (resetting a scalar would silently discard a value the user's earlier line set, and map and
list keys have no sensible default to reset to), the report now says the setting "keeps the value
it already had", and `docs/usage.md` and `docs/invariants.md` describe the duplicate case.

**Validation gap:** none — a unit test driving `Settings::from_text_with_reports` reproduced the mismatch deterministically; no external run or fake was needed.

### Offline browse cache: another player's level is dropped by the next write (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Two players can run against one settings directory: the second's remote-control socket
fails to bind, but it keeps running and browsing. Each process's cache keeps the cache file's
levels from its first write. The last writer builds the file from that stale snapshot, so a level
the other process stored after that load is dropped; a later failed fetch of that level then serves
older cached rows or none.

**Repro.** `a_write_after_another_cache_rewrote_the_file_keeps_its_levels` (in
`src/settings/cache.rs`): two `BrowseCache` instances beside one settings file; the first writes
artists, the second writes albums, then the first writes songs. Before the fix
`read_level(LEVEL_ALBUMS)` was `None`; after it returns the album while artists and songs remain.

**Cause.** `BrowseCache::write_level` spliced the new level into the snapshot its first write had
loaded and never checked the file again. The snapshot now records the file's stamp (length,
modification time, and on Unix the inode, which each atomic write's rename changes), and the next
write re-reads the file when it is present with a different stamp; a file deleted since the load
keeps the snapshot.

**Validation gap:** unclear-invariant — the guarantee that a write preserves levels another
process stored was not stated or tested; the offline-cache section of `docs/invariants.md` now
records the reload-on-changed-stamp rule and names the test.

### Playlist window: a late shade-strip resize overwrites the remembered unshaded size (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Resize the playlist window taller than 320px, then shade and unshade it. A resize
report from the 14px strip that was still in flight when the unshade cleared the shaded flag
lands afterwards and is stored as the unshaded size. The next shade/unshade or close/reopen
restores the 320px minimum height instead of the height the user chose.

**Repro.** `a_late_strip_resize_after_unshade_keeps_the_unshaded_size` (in
`src/ui/tests/window_tests.rs`): store a 700x500 playlist size, toggle shade on and off, then
deliver `Message::WindowResized(playlist, 700x14)`; before the fix `playlist_window_size` became
`700x14`, after it stays `700x500`.

**Cause.** `handlers::window::window_resized` guarded only on the stored playlist id and
`!playlist_window_shaded`. The flag flips before the window system answers, so a strip resize
still in flight can report after the unshade. It now also ignores a report whose height is not
above `views::SHADED_HEIGHT`; the unshaded window's 320px minimum means no legitimate unshaded
size can be the strip's height.

**Validation gap:** unclear-invariant — the guarantee that a resize report belongs to the current
shade mode was not recorded or tested across the unshade transition; the `## Playlist window`
section of `docs/invariants.md` now records the height guard.

### Play URL panel: an older submit polled late can play over the newer URL (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Submit URL A, then URL B before A's task settles. Both tasks can reach
`AppleMusicService::play_url` in either order; if A's task is polled after B's, A commits last,
so the backend plays A while the panel closed for B (the UI epoch treats B as the current submit).

**Repro.** `a_late_earlier_submit_does_not_override_the_newer_url` (in
`src/ui/tests/play_url_tests.rs`): submit two URLs without driving the first task, drive the
newer submit's task and its settle, then drive the older task; before the fix the recorded plays
were `[new, old]` and `current_track` was `url:old`.

**Cause.** `play_url` took no generation guard, unlike `play_track`; the transport lock serialized
the calls but not the tasks' poll order. Each accepted submit now issues a `RequestGeneration`
over `WinampPlayer::plays_generation`, and `play_url` checks it under the locks before committing
or rolling back.

**Validation gap:** unclear-invariant — the guarantee that the latest Play URL submit wins
regardless of task completion order was not recorded or tested; the `## Play URL panel` section
in `docs/invariants.md` now pins it.

### OPTIONS menu: Enter on the Play URL row does nothing (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** With the OPTIONS menu open, move the highlight to `Play URL...` and press Enter:
the menu stays open and the Play URL panel does not. Clicking the same row with the mouse opens
the panel, so the row works only by mouse.

**Repro.** `options_activate_on_play_url_opens_the_panel_and_closes_the_menu` (in
`src/ui/tests/options_menu_tests.rs`): open the menu, select `OptionsRow::PlayUrl`, deliver
`Message::OptionsActivate`; before the fix `play_url_open` stayed false and `options_visible`
stayed true.

**Cause.** `handlers::window::options_activate` matched `OptionsChoice`, `ToggleAbout`,
`ToggleOptions`, and `TogglePreferences` explicitly and ignored every other message. The Play
URL row publishes `Message::TogglePlayUrl`, so its keyboard route fell into the ignored arm. It
now re-dispatches any non-`OptionsChoice` row message through `update`, the same route the
mouse message takes.

**Validation gap:** unclear-invariant — the guarantee that keyboard activation applies the
highlighted row's own message was not recorded or tested for rows outside the four explicit
arms; the `## Options menu` section of `docs/invariants.md` now pins it.

### Play URL panel: a settle from before a close and reopen changes the new panel (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Submit a URL, close the Play URL panel with `Ctrl+L` while the `play_url` call
runs, then reopen it and type a new URL. When the old call settles, an `Ok` closes the freshly
reopened panel and clears the new text; an `Err` writes the old refusal into the new panel's
note. A second submit made before the first settles has the same problem, because neither a
reopen nor a newer submit invalidated the older result.

**Repro.** `a_settle_from_before_a_reopen_changes_nothing_in_the_new_session` (in
`src/ui/tests/play_url_tests.rs`): submit an old URL without driving its task, close and reopen
the panel, type a new URL, then deliver the old task's `Err` and `Ok`. Before the fix the `Err`
set `play_url_note` to `stale failure` and the `Ok` closed the panel.

**Cause.** `Message::PlayUrlSettled` carried only the result, and `play_url_settled` checked
only `play_url_open`, so it could not tell which panel session or submit the result belonged
to. Opening the panel and each accepted submit now bump `WinampPlayer::play_url_epoch`; the
settled message carries the id its submit captured, and a result whose id no longer matches
changes no panel state (the poll transition still ends unconditionally).

**Validation gap:** unclear-invariant — the guarantee that a settled submit applies only to the panel session that issued it was not recorded, so the reopened-panel path had no test; the `## Play URL panel` section in `docs/invariants.md` now pins it.

### Playlist editor window: the OPTIONS row shows Shown while its close is unconfirmed (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Close the playlist editor with its `✕`, a window-manager close, or the `PL`
button, then open the OPTIONS menu before the window system sends `WindowClosed`: the
`Playlist window` row reads `Shown`, matching neither the `PL` button (already raised) nor the
shared toggle, which would reopen a fresh window instead of closing the closing one.

**Repro.** `options_playlist_row_hides_the_window_during_the_close_confirmation` (in
`src/ui/tests/options_menu_tests.rs`): open the playlist window, toggle it closed (the id stays
stored until `WindowClosed`), then read `screen::options_state`. Before the fix the row's flag
was still true.

**Cause.** `screen::overlay` built `OptionsState::playlist_window_visible` from
`player.playlist_window.is_some()`, but since the toggle fix the stored id outlives the open
state until the close confirms. It now reads `WinampPlayer::playlist_window_visible`, the same
pressed-state flag the `PL` button draws.

**Validation gap:** none — a handler-level test drove the open/close message sequence and
reproduced the stale row deterministically; the existing test harness sufficed.

### Playlist editor window: a press while its close is confirming closes again instead of reopening (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Pressing `PL`, Alt+E, or the OPTIONS `Playlist window` row to close the playlist
editor and pressing it again before the window system confirmed the close left the window
closed: the second press asked the window system to close the same already-closing id instead
of opening a new window. The visualization toggle has no such stuck interval because it clears
its id at once.

**Repro.** `toggle_playlist_window_reopens_before_the_close_confirmation` (in
`src/ui/tests/window_tests.rs`): open, close (the id stays stored until `WindowClosed`), then
toggle again. Before the fix the pressed state stayed false; after it a fresh id is stored and
the earlier `WindowClosed` for the old id leaves that id alone.

**Cause.** `handlers::window::toggle_playlist_window` treated any stored id as an open window.
The close arm deliberately keeps the id until `WindowClosed` confirms it, so that arm caught
the next press and closed again. It now closes only while `playlist_window_visible` holds and
otherwise falls through to the open arm.

**Validation gap:** none — a handler-level test drove the toggle through the close-confirmation
interval and reproduced the stuck state deterministically; nothing beyond the existing test
harness was needed.

### A fullscreen visualization move overwrites the remembered windowed position (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Close the visualization window while it is fullscreen, then reopen it in the same run
or at the next launch: it opens at the fullscreen placement (the screen or monitor origin) instead
of the spot it last held in windowed mode.

**Reproduction.** `handlers::window::window_moved` saved every reported move for the visualization
window's id, including a fullscreen placement report. The new
`a_fullscreen_visualization_move_keeps_the_windowed_saved_position` test first saves a windowed
point, sets `visualization_fullscreen`, and reports the `(0,0)` move a fullscreen transition can
send; against the old handler the saved point became `(0,0)` instead of staying at the windowed
point.

**Cause.** The handler did not distinguish a windowed move from the window system placing the
window for fullscreen, so the fullscreen origin replaced the remembered windowed spot.

**Fix.** `window_moved` ignores a visualization window move while `visualization_fullscreen` holds;
the flag clears before the windowed-mode restore, so moves reported after leaving fullscreen are
still saved. The remembered windowed point therefore survives closing the fullscreen window.

**Validation gap:** no-repro — the fullscreen placement report comes from the window system, so the
test drives the handler with the move such a transition reports instead of reproducing a real
window-manager transition.

### The visualization field stays 480×258 in a fullscreen window (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom:** `docs/usage.md` says the visualization field is "scaled to the window", but a
fullscreen visualization window draws only the windowed 480×258 field in its top-left corner;
the rest of the screen stays empty chrome.

**Reproduction:** `view_visualization_field` built its row and black container at the fixed
`VISUALIZATION_FIELD_WIDTH`/`VISUALIZATION_FIELD_HEIGHT` regardless of the space the window
offered, so a layout at any size larger than 480×270 still produced a 480×258 container. The new
`filling_visualization_field_fills_the_available_space` test lays out the field the screen now
draws and fails against that fixed tree, where every captured container is 480×258.

**Cause:** `screen::visualization::view_visualization` called the fixed-size field builder;
nothing fed the window's available size into the column pitch or the bar heights.

**Fix:** `views::view_visualization_field_sized` now takes the field width and height, divides the
width into `ANALYZER_BINS` columns, and scales every bar and scope row to the height.
`view_visualization_field` keeps the windowed 480×258 defaults, and
`view_visualization_field_filling` wraps the sized field in iced's responsive widget; the
visualization window now uses that filling builder, so fullscreen scales with the screen.
`view_visualization_field_scales_its_columns_and_bars_to_a_larger_window` pins the 960×540 result.

**Validation gap:** unclear-invariant — the usage reference said the field scaled to the window
while `docs/invariants.md` pinned only the windowed 480×258 field, so the intended fullscreen
guarantee had to be reconstructed before the scaling test could be written; the invariant now
states that the field fills its window.

### A stale window-open confirmation replaces a newer playlist or visualization window id (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Open the playlist or visualization window, close it, and reopen it before the first
open's task resolves: the late `Message::WindowOpened`/`Message::VisualizationWindowOpened`
carries the first window's id, and the handler overwrites the newer stored id with it. The
window that is actually open is then untracked, and a later `Message::WindowClosed` for the
stale id can clear the state of the wrong window, so a save records the auxiliary window closed
while it is still showing.

**Reproduce.** In a unit test, set `player.playlist_window` (or `player.visualization_window`)
to a newer id and dispatch `Message::WindowOpened(stale_id)` (or
`Message::VisualizationWindowOpened(stale_id)`): before the fix the stored id became the stale
one; the regression tests assert it stays the newer id.

**Cause.** `window_opened` adopted any id whenever the playlist window was expected open, and
`visualization_window_opened` adopted any id whenever an id was stored. But `iced::window::open`
returns the id it stores at once and its task resolves with that same id (`on_open.send(id)` in
`iced_winit`), so a confirmation for a different id can only be a late open from before a close
and reopen.

**Fix.** Both handlers accept only the stored id; a confirmation for any other id leaves the
newer id (or the closed state) alone. The message docs, the two handler docs, and the playlist
and visualization guarantees in `docs/invariants.md` state the rule, and the two regression
tests pin it.

**Validation gap:** unclear-invariant — the existing tests asserted the opposite (a different
confirmation id replaced the stored one) while the message docs said the id was already stored,
so I reconstructed the rule from the iced 0.14 task source and recorded it in
`docs/invariants.md`.

### A window-manager close of the playlist or visualization window can save it as open (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Close either auxiliary window from its window manager's close button and then exit
before `Message::WindowClosed` is handled: the last persisted snapshot still records the window
open, so the next launch reopens it. The close request never reached the handler that clears the
open state.

**Reproduce.** Open the playlist or visualization window, close it through the window manager,
and exit before the closed event is processed. The settings file keeps
`playlist_window_visible=true` or `visualization_window_visible=true`; a deterministic offline
reproduction needs the real window-manager event sequence.

**Cause.** Both auxiliary windows left `iced::window::Settings::exit_on_close_request` at its
default `true`, so iced closed the window directly instead of forwarding the request to
`Message::WindowCloseRequested`. `window_close_requested` already clears the playlist pressed
state or the visualization id before asking for the close, but it only receives close requests
when the setting is false (as the main window already sets it).

**Fix.** `playlist_window_settings` and `visualization_window_settings` set
`exit_on_close_request: false`, routing a window-manager close through the update loop so the
close message's save point records the window closed. The two settings tests pin the flag.

**Validation gap:** no-repro — the stale save needs a window-manager close followed by an exit
before `WindowClosed`, which the offline suite cannot drive; the tests pin the close routing
instead.

### The playlist title-bar close button saves the window as open (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Clicking the playlist editor's title-bar `✕` leaves `playlist_window_visible` true
for the message's save point, so the settings file records the window as open; if the process
exits before `Message::WindowClosed` arrives, the next launch reopens a window the user just
closed.

**Reproduce.** Open the playlist window, move it so a save records `playlist_window_visible=true`,
then drive `Message::ClosePlaylistWindow`: the close message's saved snapshot still says the
window is open. The new test failed on that flag before the fix.

**Cause.** `close_playlist_window` only asked the window system to close and left the flag for
`Message::WindowClosed`. The update loop saves after every message, so the close message itself
captured the window as open, unlike the PL toggle and the window manager's close request, which
clear the flag immediately.

**Fix.** `close_playlist_window` clears `playlist_window_visible` before returning the close
task; `Message::WindowClosed` still clears the stored id. The Playlist window section of
`docs/invariants.md` now names that close-message guarantee and its test.

**Validation gap:** none — a focused test reproduced it with the existing player and memory
settings store; the suite had no title-bar close-button case, but no harness was missing.

### A remote seek that races a Stop reaches the discarded preview and restores the readout (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** Running `nostalgia --stop` and then immediately `nostalgia --seek 42` while the Stop
transition is still reaching the backend queues a seek for the preview Stop is discarding, and the
stopped readout shows `0:42` instead of `--:--` — no position poll runs while stopped, so nothing
clears it again.

**Reproduce.** A player playing `song-1`'s preview, then `Message::Stop` (which clears the readout
and begins the transition) followed by `Message::RemoteSeek(42)` before the Stop task lands. The
recording backend saw `SeekTo(42s)` and the player held `playback_position = Some(42s)`.

**Cause.** `remote_seek` (`src/ui/handlers/playback/preview.rs`) guarded only on
`has_loaded_preview`, which deliberately answers `true` while a transport transition holds the
transport lock. The seek is a non-blocking channel send, so it accepted a preview the Stop was
already discarding and optimistically recorded the position.

**Fix.** `remote_seek` also returns without acting while `pending_position_transitions > 0`, the
same in-flight-transition signal the position poll and reply handlers use. `docs/invariants.md`'s
Command line guarantee records the reconstructed rule.

**Validation gap:** unclear-invariant — the guard checked a predicate documented to report `true`
across a held transition, so what "a loaded preview" means for a state-changing remote command had
to be reconstructed before the failure could be confirmed.

### A launch skin is erased by the first settings save (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** A hand-edited `skin=<path>` line installs its palette at launch, but the settings
file loses the line at the first save: the next launch draws the base skin with no report.

**Reproduce.** Save `skin=/packs/classic.wsz` in the settings file, launch, and change any
setting (volume, Repeat, a shade toggle). The rewritten file has no `skin=` line. Even an
unchanged launch writes a snapshot without it on the first message, because `scalars_match`
compares `skin` and the new snapshot never carried it.

**Cause.** `persist_settings_if_changed` builds its snapshot from `AppState`, which has no skin
field, and the feature merge that added `Settings::skin` did not copy the adopted value onto the
snapshot. The accessors' comments already promised the player writes it back.

**Fix.** The persist path now carries `self.saved_settings.skin()` onto the snapshot beside
`audio_device`, so a save preserves the hand-edited line and an unchanged launch writes nothing.

**Validation gap:** unclear-invariant — the suite never pinned that launch-adopted, UI-owned
values reach the save snapshot, so the guarantee was reconstructed and added to the Skin packs
section of `docs/invariants.md` with its new test.

### A device pick that times out is shown as refused and left unsaved although the worker may switch later (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom:** Picking an output device while a preview download is in flight can
draw `switching the output device timed out` in the Preferences row and leave
`audio_device=` unchanged, yet the worker handles the queued `SetDevice` after
the download and moves playback to the picked device. The row then denies a
device that is in use, the mirror image of the bug just fixed.

**Reproduce:** Start a `Play` whose download stalls (up to
`preview::PREVIEW_TIMEOUT`, 30 s), then trigger
`Message::PreferencesDevicePicked("<name>")`. The worker is inside the download
and cannot take the `SetDevice` off the channel. `RodioOutput::set_output_device`
waits `DEVICE_OPEN_TIMEOUT` (5 s), reports a timeout, and the handler stores no
pick; when the download finishes, the worker opens the named device.

**Suspected cause:** The bounded reply covers the worker's whole queue, not just
the device open. The worker's reply is correct and prompt once it reaches the
command; the caller cannot distinguish "still queued behind a download" from
"refused".

**Fix direction:** Keep the refusal reply, but do not report a timeout as a
refusal: either carry a distinct timed-out outcome that leaves the row's note
honest without claiming the old device is current, or take the device commands
off the download's critical path. A test should pin whichever distinction is
chosen.

**Validation gap:** no-fake — the existing audio fake returned one generic error, so confirming the timeout arm needed a recording backend that returns the timeout kind.

### A refused output-device pick is saved and shown as selected although the worker kept the old device (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom:** Picking an output device whose sink fails to open (for example a
USB headset unplugged between enumeration and the pick) highlights that device in
Preferences and persists it as `audio_device=<name>`, while the worker logs the
refusal and keeps playing on the old device. The Preferences row shows no error,
so the panel claims a device that is not actually in use.

**Reproduce:** With a device that enumerates but refuses to open, trigger
`Message::PreferencesDevicePicked("<name>")`. `RodioOutput::set_output_device`
sends `Command::SetDevice` over the worker channel and returns `Ok` as soon as the
send succeeds; the worker then logs `set_device_failure_report` and leaves
`device_name` and the player untouched. The handler's `Ok` arm stores
`player.audio_device = Some(name)` and the settings snapshot saves it.

**Suspected cause:** `SetDevice` is the one device command with no reply channel,
while `OutputDevices` already answers over one. The UI therefore cannot tell a
worker-side refusal from acceptance, so the documented "refused pick keeps the old
device and shows the backend's error as the row's note" only holds for the
test fake that fails the synchronous send. The plan expected `set_output_device`
to return the refusal.

**Fix direction:** Give `SetDevice` a bounded reply (as `OutputDevices` has) and
have the Preference pick store and save the device only on acceptance, showing the
refusal in `preferences_device_note`; boot-time adoption should keep logging the
refusal without blocking startup longer than the device bound.

**Validation gap:** no-fake — the synchronous `set_output_device` fake could not model a worker-side refusal, so no test could see the discarded error until a worker-reply fake was added.

### A failed preloaded install stalls the UI on a track that never plays (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom:** A preloaded advance whose fresh-player swap cannot open the output device
leaves no player for the committed selection, but the worker records it as playing. The
finished query then answers `None` forever, so the UI neither advances nor stops: the LCD
keeps showing the new track as playing with no position, duration, or spectrum.

**Reproduce:** Play `A`, preload `B`, then `Play` `B` while `A` is still sounding, with a
player factory whose second call returns an error (a device that has gone away). Before the
fix the finished query answered `None` and `A`'s player was dropped without a `stop`; after
the fix it answers `Some(true)` and `A` is stopped.

**Cause:** `install_preloaded` reported nothing to its caller. Its refused-device arm logged
the error and set the player to `None`, but `serve_commands`' `Play` arm treated every
matching preload as a success, so `current_url` stayed set and `failed_fetches` reset to 0
even though no player existed. `Command::Finished` answers `None` for that state.

**Fix:** `install_preloaded` now returns whether a player accepted the preview; its refusal
arm stops the previous player before dropping it, and the `Play` arm treats a refused install
like a failed download (counts it in `failed_fetches`, clears `current_url`), so the finished
query reports the selection as ended and the UI advances. Pinned by
`a_failed_preload_install_reports_the_selection_as_ended` (in `src/audio/tests/worker.rs`);
the Preview preload and natural-end sections of `docs/invariants.md` record the guarantee.

**Validation gap:** unclear-invariant — the finished-state guarantee named failed `Play`
downloads but not a failed preload install, so the intended "advance, don't stall" behavior
had to be reconstructed and added to `docs/invariants.md` before it could be pinned.

### A legacy group-writable settings directory also lets a planted browse-cache.json symlink overwrite a user file (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom:** The settings save now refuses a group- or world-writable settings
directory, but the offline browse cache beside `settings.ini` still writes into
that directory: a `browse-cache.json` symlink planted there is followed, and the
cache JSON replaces the link's target, a user-owned file outside the directory.

**Reproduce:** Pre-create the settings directory with mode `0775`, put a
`browse-cache.json` symlink inside it pointing at a user-owned `0644` file outside
the directory, and write a level through `BrowseCache::write_level`; the target
file now holds the cache JSON.

**Cause:** `settings::cache::write_cache` calls `create_owner_only_dir`, which
leaves an existing directory's mode alone, then `write_atomically`, which resolves
a symlink and writes through it. The settings-save guards
(`settings_directory_is_private` and `settings_symlink_is_foreign`) run only in
`FileStore::save`, not on this sibling write path.

**Validation gap:** none — closest tag: the existing cache tests did not exercise this write path, but the new direct write-level regression test reproduced the planted link overwriting its target deterministically, so no missing harness or real run was needed.

### A legacy group-writable settings directory lets a planted settings.ini symlink publish the token into a readable file (found by the security role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom:** On an install whose settings directory already exists with group or world
write (for example a directory created by an earlier build under umask `002`, before the
owner-only creation fix), another account with those rights can replace `settings.ini`
with a symlink to a user-owned, group-readable file such as `~/.bashrc`. The next settings
save follows the link and publishes the token-bearing settings over that file, where the
attacker can read the `music_kit_user_token=` line.

**Reproduce:** Pre-create the settings directory with mode `0777` (or `0775`, as umask `002`
does) and put a `settings.ini` symlink inside it pointing at a user-owned `0644` file
outside the directory; save settings containing `music_kit_user_token=x.y.z` through
`FileStore`; the target file now holds the token. The existing-target mode fix republishes
that file `0600`, but it cannot stop an already-planted link from redirecting the write.

**Cause:** `FileStore::save` calls `create_owner_only_dir`, which deliberately leaves an
existing directory's mode alone, and `atomic_write::write_atomically_syncing` resolves the
settings symlink and writes through it. Nothing rejects a settings directory another
account can write, or a symlink planted in one.

**Fix:** `FileStore::save` now refuses to save when its existing parent directory is
group- or world-writable on Unix, or when the settings path is a symlink owned by an
account other than that directory's owner, printing one stderr line naming the
directory or link, the reason, and the recovery, before any temp file is staged or the
settings symlink is followed. A directory the save creates is still `0o700`, and a
symlink the settings directory's owner created is still followed to its target.

**Validation gap:** unclear-invariant — the recorded invariant only said an existing
settings directory's mode is left untouched, without saying what a group- or
world-writable one should do; the reconstructed guarantee (refuse the save before
staging) is recorded in `docs/invariants.md`.

### Play URL does not cancel a running fade-out, so the new URL fades and stops (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom:** Starting a fade-out with Shift+V and then submitting a URL through
OPTIONS → `Play URL...` leaves the fade running. The new URL plays at the saved
volume only on its first tick, then each remaining `MarqueeTick` lowers the
volume, and the final tick stops playback — the URL is silenced and stopped by
the fade the user has already moved past.

**Reproduce:** While a preview plays, fire `Message::FadeOutAndStop`, one
`MarqueeTick` (leaving seven ticks on the countdown), then open `Play URL...`,
type an `https://` URL, and submit it. Before the fix `fade_out_ticks` stayed
at 7 and eight more ticks drove the countdown to its Stop; after the fix the
submit leaves `fade_out_ticks` at 0 and the ticks make no backend calls.

**Cause:** `handlers::play_url::play_url_submitted` took the position-readout
steps a row selection takes but not its fade cancellation. Every other play
entry point — Play, Pause, the Play/Pause toggle, and `begin_play`'s track
selection — calls `fade::cancel_fade_out`, and the Fade-out stop invariant
listed those but not a direct URL play.

**Fix:** `play_url_submitted` calls `fade::cancel_fade_out` on a non-blank
submit (after the blank-box refusal, so a blank Enter does not interrupt a
fade), restoring the saved volume before the URL starts. Pinned by
`play_url_mid_fade_restores_the_volume_and_cancels_the_rest` (in
`src/ui/tests/fade_tests.rs`); the Fade-out stop and Play URL sections of
`docs/invariants.md` record the guarantee.

**Validation gap:** unclear-invariant — the fade guarantee named the other
play paths but not a direct URL play, so the intended behavior had to be
reconstructed and added to `docs/invariants.md` before it could be pinned.

### A direct URL play's natural end advances into the showing list's first song (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom:** Playing a finite URL through OPTIONS → `Play URL...` and letting it
play to its end silently starts the showing list's first song. A URL is a plain
play, not a row, so it should stop and leave itself queued for Play.

**Reproduce:** Open `Play URL...`, submit an `https://` URL that reaches its
end, and drive the one-second poll's finished reply. `playback_finished` reads
the synthetic current track `url:<url>`, which is absent from the showing list;
`transport::next_track_id` treats an unknown current track as "start at the
first song", so the reply schedules `TrackSelected { index: 0 }`.

**Cause:** `handlers::playback::preview::playback_finished` shared Next's
unknown-current fallback with a direct URL play. The preview-end invariant
described only list selections, so the URL case had no stated guarantee.

**Fix:** `playback_finished` takes the Stop path for a `url:` synthetic current
track before picking a successor, so the URL's end clears the readout and
leaves the URL named for Play. Pinned by
`a_finished_url_stops_instead_of_playing_the_showing_lists_first_song` (in
`src/ui/tests/play_url_tests.rs`), and the Preview end section of
`docs/invariants.md` records the reconstructed guarantee.

**Validation gap:** unclear-invariant — the existing suite covered only list
selections, so the URL end's intended behavior had to be reconstructed and
recorded in `docs/invariants.md` before the failure could be pinned.

### Playing a URL keeps the previous song's elapsed/total, status row, and seek bar for the whole URL playback (found by the bugfix role 2026-12-11) — fixed 2026-12-11 by the bugfix role

**Symptom.** With a song playing, opening the OPTIONS menu's `Play URL...` panel and submitting
an `https://` URL switches the audio to the URL but leaves the Now Playing readout holding the
previous song's data: the large elapsed readout keeps the old song's position until the next
one-second poll, the seek bar and the `elapsed/total` readout span the old song's length for the
entire URL playback, and the LCD's status row shows the old preview's sample rate, channels, and
bitrate. The poll only re-queries format and duration while they read `None`
(`handlers::playback::preview::position_tick`), and a URL play cleared neither, so the stale
values never refresh; in-flight poll replies from the old source could also land, since the
submit never bumped the readout's epoch.

**Reproduce.** From a clean checkout, open the Play URL panel while a sample-library song is
playing, submit `https://example.com/song.mp3`, and watch the readout: the total stays the
song's length and the status row stays the song's format while the URL plays. Pinned by the
`a_played_url_resets_the_position_readout_the_previous_song_filled` test (in
`src/ui/tests/play_url_tests.rs`), which failed on the unfixed code (`position_epoch` stayed 3,
readout values stayed filled, no transition hold).

**Cause.** `handlers::play_url::play_url_submitted` issued `AppleMusicService::play_url` without
the readout steps every row selection takes in `begin_play` (`reset_position_readout` +
`begin_position_transition`, ended by the play's completion). The URL path had no counterpart,
so the readout the previous source's poll filled survived the source switch.

**Fix.** A non-blank submit now resets the readout and begins the poll hold before scheduling
the play, and `play_url_settled` ends the hold unconditionally — refusal, success, or superseded
panel — so a refusal's readout re-fills from whatever the backend still plays within one tick.
A blank submit still touches nothing.

**Validation gap:** unclear-invariant — the readout-reset guarantee lived in the selection path
(`begin_play`) and nothing stated that a URL play follows it; the reconstructed guarantee is now
pinned in the Play URL panel section of `docs/invariants.md` in this same change.

### The Shuffle button's label is wider than its chrome, so its final letter draws outside the button at 1:1 (found by the qa role 2026-12-05) — fixed 2026-12-05 by the bugfix role

**Symptom.** Following README.md's Usage section literally — `cargo run`, then look at the transport
row — the Shuffle toggle's engraved word does not fit its button: six letters sit inside the chrome
and the seventh (the final `E`) is drawn over the button's 1 px shadow column and the panel
background beyond it. The project's own mockup and the real base skin both put the whole word
inside the button, so the row does not match the reference it is measured against. The stray letter is
all but invisible — its ink `theme::BUTTON_TEXT` (57,57,90) against panel navy (53,53,84) — so the
word reads `SHUFFL`.

**Reproduce.** From a clean checkout at main, under X11 at 1:1 (`WAYLAND_DISPLAY` unset,
`WINIT_X11_SCALE_FACTOR=1`; `import -window <wid>` works there, unlike under Wayland):

```
cargo build --locked
S=$(mktemp -d "$TMPDIR/qa-shuffle.XXXX")
printf 'volume=0.5\nbalance=0\nrepeat=false\nshuffle=false\nshade=false\n' > "$S/settings.ini"
env -u WAYLAND_DISPLAY DISPLAY=:1 WINIT_X11_SCALE_FACTOR=1 \
  XDG_CONFIG_HOME="$S/config" NOSTALGIA_SETTINGS_PATH="$S/settings.ini" \
  timeout 90 ./target/debug/nostalgia > "$S/out.log" 2>&1 &   # kill the nostalgia pid when done
WID=$(DISPLAY=:1 xdotool search --name nostalgia | head -1)    # window is 1024x768
DISPLAY=:1 import -window $WID "$S/shot.png"
convert "$S/shot.png" -crop 130x44+316+104 +repage -scale 1040x352 "$S/shuffle.png"
convert "$S/shot.png" -crop 160x16+318+128 -depth 8 txt:      # pixel dump of the button face
```

**Expected** (`docs/screenshots/player.png`, cited by `src/ui/views/transport.rs:96-99` as the face
this button is matched to, and `winamp-screenshots/winamp-2.05-main.jpg`): the seven letters all
render on the button's face. In `docs/screenshots/player.png` the Shuffle button's top light edge
(239,255,255) spans x 330..419, its dark LED square (16,20,15) spans x 336..341, and its seven label
letter groups land at x 350..354, 360..364, 370..374, 380..383, 389..392, 398..401, 407..410 — the
last letter ends 9 px inside the button's own right edge.

**Actual:** in the built app the Shuffle button occupies x 323..414 (top light edge (239,255,255)
x 323..414 = 92 px, matching `SHUFFLE_WIDTH`; interior face (185,196,209) x 324..413; light bevel
pixel at x 414, 1 px shadow (49,57,74) at x 415, panel navy (53,53,84) from x 416). Its LED square
spans x 333..340, and the `theme::BUTTON_TEXT` (57,57,90) ink of the label comes out as seven column
groups — 349..356, 361..368, 373..380, 385..390, 395..400, 405..410, **415..420** — so the seventh
letter (the final `E`, y 130..139) is drawn over the button's shadow column and the panel behind it,
not on its face. Repeat, the other LED toggle, is unaffected: its light edges sit at x 259 and x 302 (44 px,
`REPEAT_WIDTH`), its face is x 260..301, and its LED plus `↻` ink occupy x 269..276 and x 284..294 —
all inside. The render is deterministic: two separate launches of this binary produced byte-identical
1024x768 window captures (md5 `a3866fd1bc9200c745512efc3dd443e5`), and the checkout they came from
(`07344fdd`) matches main's tip for everything that draws this button — `git diff --stat 07344fdd main
-- src/ui/views/transport.rs src/ui/theme.rs src/ui/style.rs src/ui/views/mod.rs src/ui/message.rs
assets/fonts` prints nothing.

**Suspected cause.** `SHUFFLE_WIDTH: f32 = 92.0` (`src/ui/views/transport.rs:87`) was pinned when the
toggles traded their `Shuffle: On/Off` text for the base skin's LED marker (commit `0c37c545f`), and
the chrome's text was moved onto the vendored Silkscreen face later (commit `5ce598c92`, the
pixel-font split README.md's Screenshots section describes). The capture sizes it: the face interior
is x 324..413 (90 px) and the content runs from the LED's left edge (x 333, i.e. 9 px of side
padding) to the last ink column (x 420) — about 97 px against the 90 px the 92 px chrome leaves.
Nothing catches it: the pin test
`transport_buttons_keep_their_measured_face_widths` (`src/ui/views/tests/transport.rs`) asserts the
literal `Length::Fixed(92.0)` and its comment claims "Each is the width of that button's widest
face" — a claim this capture contradicts, since 92 px is narrower than the label's own face.

**Fix.** `SHUFFLE_WIDTH` is now `110.0` (`src/ui/views/transport.rs`): iced's default button padding
is 10 px per side, and the laid-out label's own advance is 76 px, so `10 + 8` LED `+ 6` gap
`+ 76 + 10 = 110` px is the narrowest pin that holds the whole word on the face. A re-run of the
repro above on the fixed binary puts the chrome's light edges at x 323..432 (110 px, matching the
pin) and the seven label ink groups at 349..356, 361..368, 373..380, 385..390, 395..400, 405..410,
415..420 — the last letter ends 11 px inside the face's right edge, against the 9 px the reference
keeps it (`docs/screenshots/player.png`, `winamp-screenshots/winamp-2.05-main.jpg`). The pin test's
`92.0` literal and its comment, and `docs/invariants.md`'s "pinned to 44 and 92 px", now read 110.

**Root cause of the missed catch.** `shuffle_led_toggle_label_fits_its_pinned_face`
(`src/ui/views/tests/transport.rs`) claimed to pin the fit but compared the captured text fragment
against `58.0` — the leftover box the 92 px pin handed the label (`92 − 24 − 10`), which is what the
fragment reports regardless of how wide the word actually paints. The test measured the budget, not
the overrun, so it stayed green while iced drew the word at its 76 px advance. It now asserts the
fragment is the label's full 76 px advance and that the run ends inside the pin's right padding;
with the 92 px pin it fails ("pin 92, measured 58"), with 110 px it passes.

**Validation gap:** real-run-needed — the offline layout test passed through the bug because the text fragment it measured is the button's leftover box, not the word's advance, so confirming the overrun needed the bounded X11 pixel capture.

### Seven doc comments start mid-sentence after the browse-handler split (found by the steward role 2026-12-04) — fixed 2026-12-04 by the bugfix role

**Symptom.** Seven `///` doc blocks in the browse handlers began mid-sentence: their
first line was dropped, so the sentence that names the handler is gone and the rest
reads as a fragment. The class left no failing trace when it first appeared — the
balance-drag entry fixed 2026-10-26 records the same gap, "no check reads private
doc prose" — and `make check` still passes with these seven in place.

**Where.** As of this writing, from the top of each block:

| File:line of the first `///` | First line now begins |
| --- | --- |
| `src/ui/handlers/browse.rs:22` (`switch_view`) | "active search behind, and closes Jump to File." |
| `src/ui/handlers/browse/selection.rs:23` (`fetch_context`) | "human-readable name, and the id the request used." |
| `src/ui/handlers/browse/lists.rs:24` (`back`) | "ways — `ArtistSelected`, `AlbumSelected`…" |
| `src/ui/handlers/browse/lists.rs:240` (`reload_library`) | "it under the Artists view." |
| `src/ui/handlers/browse/lists.rs:251` (`restore_view`) | "handler, or nothing for Artists…" |
| `src/ui/handlers/browse/lists.rs:266` (`session_ready`) | "list showing now, so both replace…" |
| `src/ui/handlers/browse/ordering.rs:18` (`sort_browse`) | "list alphabetically by each row's rendered text…" |

**Reproduce.** This scans every `///` block in `src` and prints each one whose first
line starts with a lowercase letter; it printed exactly the six lines above that were
still truncated and nothing else tree-wide:

```sh
awk '
/^[[:space:]]*\/\/\/[^/]/ {
  if (!indoc) { b=$0; sub(/^[[:space:]]*\/\/\/[[:space:]]*/,"",b);
    if (substr(b,1,1) ~ /[a-z]/) print FILENAME":"FNR": "substr(b,1,40) }
}
/^[[:space:]]*\/\// { indoc = ($0 ~ /\/\//); next }
{ indoc=0 }
' $(find src -name '*.rs')
```

**Cause.** `adfc5b8fd` (2026-10-29, "organize: Split `ui/handlers/browse.rs` into
`selection`, `lists`, and `ordering` submodules") rewrote each moved item's doc
block one line shorter. The parent file carries the missing first line at lines 27,
37, 329, 546, 666, 686 and 702 — plus line 678 for `fetch_at_top` — of
`git show adfc5b8fd^:src/ui/handlers/browse.rs` — for `switch_view`, "`/// Switches
the browse view from a navigation action: shows \`view\`, leaves any\``" sits above
the line that block now starts with. `git show adfc5b8fd` drops those eight first
lines and adds no replacement, so one commit is responsible for all eight.

**Fix.** Restored each first line from the parent blob cited above (every one is
still recoverable from git) so each block reads as a sentence again. Six of the
seven listed blocks were restored; the seventh, `sort_browse`, had already been
rewritten whole by the SORT panel commit `d06b6a38`, so its block opens
"Ctrl+1 or the Sort panel's Title/Name rows: reorder the showing list…" and needed
nothing. The same parent comparison also caught `fetch_at_top`'s dropped first line
(parent line 678), which the lowercase scan missed because its surviving line starts
with a capital; it is restored too. This is prose only: no behavior changes, and no
test can cover it — the class has been fixed once before (a truncated `set_balance`
doc comment, fixed 2026-10-26) and the plan role already ruled an automatable prose
checker dishonest, so the check is the one-liner in Reproduce, worth running after
any module split.

**Validation gap:** no-observability (closest fit) — the entry's own scan reproduces
the truncation, but nothing in `make check` reads private doc prose, so the truncated
blocks left no failing trace in the suite; comparing the current source against
`git show adfc5b8fd^` confirmed each missing line. No behavior changed, so no
behavior regression test applies.

### The README says the `O` and `I` letters are decorative, but clicking them opens the Options menu and File info (found by the qa role 2026-12-04) — fixed 2026-12-04 by the bugfix role

**Symptom.** Following the README's `## Usage` section literally, a first-time user is told the
`O`, `I`, and `D` letters on the LCD strip "stay decorative" (README.md:76), so they never learn
that clicking `O` opens the OPTIONS menu and clicking `I` opens the File info panel. README.md
never mentions a menu anywhere (`grep -c -i menu README.md` prints 0), while `docs/usage.md:9-11`
says the strip's "`O` opens the options menu" and its "`I` opens the File info panel (like Alt+3:
for the selected song row, or the current track without one)" — and the menu is built in
`src/ui/views/options.rs` (`Text::new("OPTIONS")` at :193, with a `File info` row at :158).

**Reproduce.** From a clean checkout at main, under X11/Xwayland at 1:1 scale
(`WINIT_X11_SCALE_FACTOR=1`), with a scratch-dir settings file that leaves the app signed in with a
library showing so the strip is drawn (the same file my run used had `apple_music_signed_in=true`,
`library_source=fixture`, a one-song fixture library, `library_view=artists`):

```
cargo build --locked
S=$(mktemp -d "$TMPDIR/qa-letters.XXXX")
env -u WAYLAND_DISPLAY WAYLAND_DISPLAY= WINIT_X11_SCALE_FACTOR=1 \
  NOSTALGIA_SETTINGS_PATH="$S/lit.ini" timeout 60 ./target/debug/nostalgia > "$S/lit.log" 2>&1 &
WID=$(xdotool search --name nostalgia | head -1)     # after the window appears; sleep ~12s
xdotool windowactivate --sync $WID
xwd -id $WID -silent > "$S/base.xwd"; convert "$S/base.xwd" "$S/base.png"
xdotool mousemove --window $WID 8 22 click 1         # the O letter (lit pixels at x 6..10, y 20..24)
xwd -id $WID -silent > "$S/menu.xwd"; convert "$S/menu.xwd" "$S/menu.png"
compare -metric AE "$S/base.png" "$S/menu.png" null: 2>&1
convert "$S/menu.png" -format "%[pixel:p{7,20}] %[pixel:p{9,22}]" info:-
```

In a second run, after `Ctrl+Z` makes a song current (the title then read
`1. The Sample Band - Opening - nostalgia`), click the `I` letter
instead (`xdotool mousemove --window $WID 7 42 click 1`) and capture; in a third run, click `I`
with no song loaded or selected.

**Expected** (README.md:76): clicking those letters does nothing — they are decoration.

**Actual:** the `O` click changes 632893 pixels of the 1024x768 capture, opening the OPTIONS menu
over the main window, and the `O` letter itself turns lit green (`srgb(0,89,0)` at both sampled
pixels, from dim in the base capture) — exactly the lit-while-open behavior `docs/usage.md:13`
describes. The `I` click, with a song current, opens the File info panel showing `FILE INFO`,
`TITLE: OPENING`, `ARTIST: THE SAMPLE BAND`, `ALBUM: FIRST RECORD`, `YEAR: 2001`, `GENRE: ROCK`,
`TRACK #: 1`, `DISC #: 1`, `COMPOSER: SAM AMPLE`, `LENGTH: 3:30` (493085 pixels differ from that
run's base capture); with no song loaded or selected the same click changes 0 pixels, as
`docs/usage.md:10` implies. `D` was never clicked, so its claim is untested here.

**Suspected cause.** The menus shipped after README's `## Usage` prose was written, and the README
paragraph was never re-synced; `docs/usage.md` was. The same paragraph family has drifted in the
same way: README.md:172-175 says the window title reads just `nostalgia` when nothing is current
and never mentions the ` [Paused]` / ` [Stopped]` suffix `docs/usage.md:228` documents (measured:
after `Ctrl+Z` with a song loaded the title was `1. The Sample Band - Opening - nostalgia`, with
no suffix there — the suffix claim needs a Stop (`V`) to test, so this entry does not settle it);
README.md:147 lists only `All Songs`, `All Albums`, and `Playlists` for the Artists list, while
the shipped list also draws `Genres`, `Years`, `Composers`, `Recently Added`, `Recently Played`
and `Save list` buttons (`labeled_button("Genres"…` / `"Years"` / `"Composers"` / `"Recently
Added"` / `"Recently Played"` / `"Save list"` in `src/ui/views/browse.rs`, and as
`docs/usage.md:113` describes); README.md:109 describes the equalizer panel without the `AUTO`
button `docs/usage.md:57` documents.

**Resolution.** The prose this entry quotes is no longer in README.md. The readme role's trim
(`6ab8f88c6`, an ancestor of the commit that filed this entry) cut README's `## Usage` section to
the brief summary it is now — 117 lines instead of 256, pointing at `docs/usage.md` — so
`grep -c 'decorative' README.md` and each of `'O A I D V'`, `'[Paused]'`, `'[Stopped]'` and
`'AUTO'` print 0. The sibling claims this entry names at README.md:172-175, :147 and :109 went with
that same paragraph family, and `docs/usage.md:9-13` already states what every letter does, so
nothing was left to re-sync. What was missing is a guard against README growing a second copy of the
control reference back, which is how it re-drifted:
`the_readme_stays_a_summary_of_the_usage_reference` in `src/repo_hygiene.rs` fails the check when
README.md carries that per-control prose again, and
`the_usage_prose_scan_flags_a_control_reference_in_the_readme` pins the scan against the pre-trim
wording itself.

**Validation gap:** unclear-invariant — the offline suite had no README/`docs/usage.md` division of
authority to check against, so confirming the claim meant reconstructing which file is authoritative
for control prose (now `docs/invariants.md`'s `## Usage documentation`) before the quoted lines
could even be found absent; qa's symptom itself had needed a real X11 run.

### The loopback HTTP parser accepts unsupported Transfer-Encoding with Content-Length — fixed 2026-11-21 by the bugfix role

A request carrying `Transfer-Encoding: chunked` and `Content-Length: 4` was accepted, with the parser treating the chunk framing as the request body. Since the parser does not decode transfer codings, this leaves the body boundary ambiguous.

**Validation gap:** unclear-invariant — the parser's framing guarantee needed to be reconstructed; it is recorded in `docs/invariants.md`.

### The README still says there are no CLI flags, but `--version` and `--help` work (found by the qa role 2026-12-04) — fixed 2026-12-04 by the bugfix role

**Symptom.** Following the README's `## Usage` section literally, a first-time user is told the
program takes no command-line arguments, so they never discover the flags that exist. The
sentence is stale: the flags shipped on 2026-10-29 in `def10c5a2` ("Add --version/--help flags
via new `src/cli.rs`"), and the last edit to that README sentence predates them (`bee0cd333`,
2026-10-26). `docs/usage.md:390` already documents the flags, but README.md's Usage section never
mentions `docs/usage.md` (`grep -n 'docs/usage.md' README.md` finds nothing), so the README is the
only thing a first-time user reads and it contradicts the built binary.

**Reproduce.** From a clean checkout at main:

```
cargo build --locked
./target/debug/nostalgia --version   # also -V
./target/debug/nostalgia --help      # also -h
./target/debug/nostalgia --bogus
```

**Expected** (README.md:228, "There are no CLI flags yet."): no argument is accepted, so the
flag forms are not usable.

**Actual:** `--version` and `-V` print `nostalgia 0.1.0` and exit 0 without opening a window;
`--help` and `-h` print the `Usage: nostalgia [--help | --version]` block — the two short options
plus the `APPLE_MUSIC_DEVELOPER_TOKEN` and `NOSTALGIA_SETTINGS_PATH` environment variables and a
pointer to `docs/usage.md` — and exit 0; `--bogus` prints
`nostalgia: unrecognized argument "--bogus"` / `Try 'nostalgia --help' for more information.` on
stderr and exits 2. All four match what `docs/usage.md:390-392` promises; only README.md
contradicts them.

**Suspected cause.** The flag plan updated `docs/usage.md` but not README.md's own copy of the
usage prose; no later readme pass re-synced it.

**Fix belongs to the readme role** (QA writes no docs): README.md:228 should state the two flags
and the exit-2 behavior for any other argument, or point at `docs/usage.md`, which already says
this correctly.

**Validation gap:** real-run-needed — nothing offline covered the README's prose, so
confirming it meant building the binary and comparing its flag behavior to README.md's sentence
by hand; the new `the_readme_documents_the_cli_flags` test makes that check offline.

### The loopback sign-in parser accepts conflicting Host headers — fixed 2026-11-21 by the bugfix role

**Symptom.** A request with `Host: attacker.example` followed by `Host: 127.0.0.1` is parsed as a request for the loopback host because the parser overwrites the first value. The sign-in server uses Host as its guard for serving a page that embeds the developer token.

**Reproduce.** `parse_http_request_rejects_conflicting_host_headers` supplies the contradictory headers and expects an invalid-data error. Before the fix it failed because the parser returned a request.

**Cause.** Repeated Host fields were stored by overwriting the prior value, unlike conflicting Content-Length fields.

**Validation gap:** unclear-invariant — the need to preserve Host guard semantics across repeated headers was not recorded; captured in the Sign-in server invariant and pinned by `parse_http_request_rejects_conflicting_host_headers`.

### The loopback HTTP parser accepts conflicting Content-Length headers (found by the bugfix role 2026-11-21) — fixed 2026-11-21 by the bugfix role

Two `Content-Length` headers with different values are accepted, and the later value silently
chooses the callback body boundary. Reproduce with a POST request containing lengths 4 then 5 and
body `hello`; the parser returns a request instead of rejecting the ambiguous boundary. The parser
now rejects conflicting lengths, and the regression test pins the error.

**Validation gap:** none — the regression test reproduced the acceptance before the fix and
confirmed rejection after it.

### The display well is a flat near-black field; the base skin's display area is face-colored with black insets (found by the reference-comparison pass 2026-10-29) — fixed 2026-10-30 by the bugfix role

**Symptom.** The app paints one uniform `#0D0D0D` (13,13,13) field behind the whole
display area (indicator letters, elapsed readout, title, status row, visualizer). The base
skin's display area is the window face color (24,24,41) with black (0,0,0) inset regions
(the visualizer and time blocks) and (0,0,16) dark edging, so its display reads as
insets cut into the face rather than one black panel.

**How to reproduce.** Sample the app's display area: (300,30), (300,60) and (300,100) all
read (13,13,13). In `winamp-2.x-stack.png` the same area reads the face color —
(16,20) and (30,40) read (24,24,41) — with (0,0,0) appearing only inside the visualizer
and readout blocks.

**Suspected cause.** `theme.rs`'s `LCD_BACKGROUND = Color::from_rgb(0.05, 0.05, 0.05)`
used as the single well fill behind the whole display area. The browse list's well reuses
the same fill: its rows sit on (13,13,13) where the base skin's playlist editor sits on
pure black — `winamp-2.x-stack.png` (200,300) reads (0,0,0).

**Fix.** `bevel::lcd_well` now fills the display recess with the window
face color, and the display's pure-black blocks are new `bevel::lcd_inset` insets broken
into it — a `Length::Shrink` inset behind the elapsed readout (the time block) and a
`Length::Fill` inset around the visualizer row (the visualizer block) — both filled with the
new `theme::LCD_INSET_BLACK` (pure black). The browse list's well
(`style::playlist_scrollable_style`) paints pure black too. The neutral `LCD_BACKGROUND`
groove stays behind the seek bar, the equalizer preamp, and the equalizer response curve;
the well's sunken bevel edging and every readout color are unchanged. The reconstructed
guarantee is recorded as the "Display well" section of `docs/invariants.md`.

**Validation gap:** unclear-invariant — the suite had pinned the flat `#0D0D0D` field itself
as the recess contract (`LCD_BACKGROUND` darker than the window face), so confirming the fix
required reconstructing which app rows are the base skin's display surface, blocks, and
playlist well; the reconstructed guarantee is recorded as the "Display well" section in
`docs/invariants.md`.

### The rolled-up shade strip renders 52 px tall; the base skin's is 14 px (found by the reference-comparison pass 2026-10-29) — fixed 2026-10-30 by the bugfix role

**Symptom.** `Ctrl+W` (or the title bar's shade button) rolls the window into a 52 px
tall strip that keeps the full-height blue title band (23 px) plus a second blue row
(y 24..51). The base skin's rolled-up strip is a single 14 px bar
(`winamp-2.05-windowshade.gif`, whose two docked strips are each 275×14).

**How to reproduce.** Launch the app, press Ctrl+W, and measure the window: it is
1024×52 (captured as such for this pass). In `winamp-2.05-windowshade.gif` each rolled-up
window is 14 px tall, with the marquee, time, and volume controls all inside that height.

**Suspected cause.** `src/ui/views/shade.rs`'s `SHADED_HEIGHT = TITLE_BAR_HEIGHT +
SHADE_STRIP_HEIGHT` (24 + 28 px) and its strip's `style::title_bar_style()` chrome: the
strip was built at the app's own chrome scale — roughly twice the base skin's — rather
than the base skin's single 14 px bar, and it paints a full 28 px blue band where the base
skin keeps its controls on the one bar.

**Fix.** Shade mode no longer stacks a second 28 px strip row under the title bar.
`views::shade::view_shade_strip` now draws the title bar's own 12px chrome row with the
compact transport's controls re-laid onto it — the shared compact spec's five buttons
(`title_bar_glyph_button` at the title bar's 8px glyph size), an 8px elapsed-over-total
readout, the seek slider riding inside a `WindowDragged`/`ToggleWindowShade` drag region,
and the volume slider (`MINI_VOLUME_WIDTH`, pinned `SHADE_VOLUME_RIGHT_INSET` px in from
the edge) — beside the `M`, shade, minimize, and close buttons. `SHADED_HEIGHT` is now
`TITLE_BAR_HEIGHT + 2.0` = 14, the bar `winamp-2.05-windowshade.gif` draws; the drag
region gains the window move the title bar had (pressed slider captures its drag, so the
window does not move with it), and the app name/tape band makes way for the controls as
the reference strip does.
**Validation gap:** unclear-invariant — the pin held `SHADED_HEIGHT`'s old 24+28+2
composition rather than the base skin's 14px bar (and nothing pinned that the compact
controls must fit the bar), so the reconstructed guarantee — the rolled-up window is the
title bar row framed by the two window-edge rings, with every strip control on it — is
now in `docs/invariants.md`'s shade-mode section.

### The title band is 23 px tall, bright blue, with long tan tapes; the base skin's title bar is 12 px, dark navy, with white text (found by the reference-comparison pass 2026-10-29) — fixed 2026-10-30 by the bugfix role

**Symptom.** Each section's band is 23 px tall (y 0..22 in the player section), filled
`#00008C` (0,0,140), with a 7 px gold tape `#EDCE7A` (237,206,122) running x 24..442 and
x 533..951 and a light-gray (222,222,222) label drawn on the blue between the tapes. The
base skin's title bar is 12 px tall (y 0..11), filled (24,24,41)/(33,33,49), with a 5 px
gold tape (225,222,117) running x 21..110 and x 159..238 and **white** (255,255,255) text
between them; the tape's yellow is greener than the app's tan.

**How to reproduce.** Sample the running app's band: (600,5) reads (0,0,140), (600,12)
reads (237,206,122), and the band's last row is y=22. In `winamp-2.x-stack.png` the title
bar ends at y=11, (60,3) reads (33,33,49), the tape at (40,6) reads (225,222,117), and the
title text at (120,6) reads (255,255,255).

**Suspected cause.** `theme.rs`'s `TITLE_BLUE = Color::from_rgb(0.0, 0.0, 0.55)`,
`TITLE_TAPE = Color::from_rgb(0.93, 0.81, 0.48)`, `TITLE_TAPE_SHADOW`, and
`src/ui/views/title_bar.rs`'s `TITLE_BAR_HEIGHT` (24 px, of which the band's own pixels are
23) with `title_tape()`'s 8 px tape: the band was drawn from the mockups' proportions
rather than the base skin's 12 px bar, and its label uses `TEXT` rather than the base
skin's white.

**Fix.** `src/ui/views/title_bar.rs` builds `TITLE_BAR_HEIGHT` = 12 px around a new
5-row `title_tape()` sampled straight from `winamp-2.x-stack.png` rows 5..9 of the bar —
gold (225,222,117), a white shine slat, the olive groove (47,44,33), the brushed-gold
face (142,143,72), gold again — and draws the label at 8 px (the letterform face's crisp
8px stock fits a 12px bar) in a new white `theme::TITLE_TEXT`; the band's fill is a new
`theme::TITLE_BAR_FILL` (33,33,49), the navy `winamp-2.x-stack.png` (60,3) samples, not
`TITLE_BLUE` — selection chrome keeps `TITLE_BLUE` untouched. The section bands share
both changes, and the bar's window-button glyphs drop to an explicit 8px so the raised
chrome buttons fit inside the shorter bar. A note on the tapes' length: the base skin's
tapes are short because its window is 275 px wide; on this app's 1024 px window the same
fill-width tapes stay long around an equally short label, unchanged by this fix.
`docs/usage.md`'s app-bar and title-band wording now carries the 12px height, navy
fill, and white label.

**Validation gap:** real-run-needed — confirming the rendered band took the pass's 1:1
X11 capture plus reference pixel sampling; the offline suite only pinned the old literal
values, so it now pins the 12 px bar, the 5 px ribbon, the navy fill, the white label,
and every new tape literal, and the existing layout-capture band test checks its height
against `TITLE_BAR_HEIGHT` so a further drift fails without a run.

### The browse-list selection bar is light sky blue; the playlist editor's is a deep saturated blue (found by the reference-comparison pass 2026-10-29) — fixed 2026-10-30 by the bugfix role

**Symptom.** A clicked row's bar is `#4080FF` (64,128,255) — a bright sky blue with the
row's text turned white. The base skin's playlist selection bar is `#0000BC` (0,0,188),
a deep blue; the repo's mockup (`docs/screenshots/library.png`) uses (0,0,198), agreeing
with the reference. The app's bar is visibly lighter and more saturated than both.

**How to reproduce.** Open All Songs in the running app, click any row, and sample the
bar: (300,563) reads (64,128,255). In `winamp-2.x-stack.png` the playlist's selection bar
(100,261) reads (0,0,188); in `docs/screenshots/library.png` the selection pixels are
(0,0,198).

**Suspected cause.** `theme.rs`'s `ROW_HIGHLIGHT = Color::from_rgb(0.25, 0.5, 1.0)`,
documented as "echoing Winamp's playlist selection bar (a saturated blue)" — the value is
a light sky blue, not the bar's deep blue.

**Resolution.** `theme.rs`'s `ROW_HIGHLIGHT` is now `Color::from_rgb8(0, 0, 188)`, the
base skin's ground-truth value (re-sampled this run: `winamp-2.x-stack.png` (100,261)
reads srgb(0,0,188)); the mockup's (0,0,198) is ten levels off it in blue. `theme.rs` was
the only file holding the selection literal; every other test compares against the constant
symbolically, and the literal pin test
`panel_recess_and_row_highlight_keep_their_base_skin_colors` was updated first and
watched fail on (0.25,0.5,1.0) (0,0,188's float form differs in r/g/b on every channel),
then pass after the constant changed. `docs/usage.md`'s "blue bar" became "deep blue
(#0000BC) bar" in the same change; no pixel-capture test pinned the old sky blue.
Compared against `winamp-screenshots/winamp-2.x-stack.png` per the visible-change rule.

**Validation gap:** none — the literal pin test reproduced and confirmed it.

### The LCD and marquee green is pure `#00FF00`; the base skin's green is `#00C600` (found by the reference-comparison pass 2026-10-29) — fixed 2026-10-30 by the bugfix role

**Symptom.** The app's green — the Now Playing title, browse-list row text, footer
readouts — is `#00FF00` (0,255,0). The base skin's ordinary green is (0,198,0) with a
(0,214,0) lighter stop: in `winamp-2.x-stack.png` every playlist row glyph outside the
current track is (0,198,0), and only the currently playing row uses (0,255,0); the shade
strip's marquee glyphs in `winamp-2.05-windowshade.gif` are (0,198,0) as well. The app
uses the bright green everywhere instead of reserving it for the current row.

**How to reproduce.** Sample the app's Now Playing title (e.g. (57,45) of the player
window) or a song row (e.g. (100,563) with All Songs open): both read (0,255,0). In
`winamp-2.x-stack.png` a playlist row glyph (28,254) reads (0,198,0), as do the shade
strip's marquee glyphs in `winamp-2.05-windowshade.gif`.

**Suspected cause.** `theme.rs`'s `LCD_GREEN = Color::from_rgb(0.0, 1.0, 0.0)`; the
mockups' brighter green (0,248,0) was taken as the base skin's, which is a stop dimmer.

**Validation gap:** no-repro — the bug is a static color value with no runtime failure to reproduce; the pins `base_skin_colors_keep_their_documented_literal_values` (src/ui/theme.rs) and `channel_label_color_lights_only_the_reported_mode` (src/ui/views/tests/lcd_display.rs) were updated to the new literal and were run to fail on the old pure `(0,255,0)` value before the fix and to pass after it.

### The transport row's Repeat and Shuffle carry their on/off state in the label text; the base skin marks it with a square LED on each face (found by the reference-comparison pass 2026-10-29) — fixed 2026-10-30 by the bugfix role

**Symptom.** The two toggles render as ~216 px of text toggles: `Repeat: Off`/`Repeat: On`
(104 px) and `Shuffle: Off`/`Shuffle: On` (112 px), carrying the state in the label word, and
sinking into the pressed face while on (the EQ/PL rule). The base skin's row keeps both faces
raised at rest in either state and marks the state with a small square LED on each face:
`docs/screenshots/player.png` reads (16,20,15) inside the resting Shuffle button's LED, and
`docs/screenshots/transport.png` reads (0,232,0) inside the repeat button's lit LED in its
Repeat-on panel while the shuffle LED beside it stays dark.

**How to reproduce.** Press the Repeat or Shuffle button: the face's label swaps its On/Off
word and the chrome sinks while on. In the mockups neither changes: the label is fixed and the
LED square alone lights.

**Suspected cause.** `transport.rs`'s `repeat_toggle`/`shuffle_toggle` built through
`fixed_width_toggle_button` — the same sunken-while-on rule the EQ and PL panel toggles use —
with `repeat_label()`/`shuffle_label()` wording, so the state had no pixel-level presentation
at all.

**Fixed.** The two toggles build through one transport-module `led_toggle` builder: raised
`style::chrome_button_style` chrome at rest in either state, a solid fill square lit
`theme::LED_ON` (0,232,0) while its flag is on and `theme::LED_OFF` (16,20,15) while off, before
the repeat loop glyph (`↻`) for Repeat and the engraved `SHUFFLE` label for Shuffle, pinned to
48 and 102 px so the state swap cannot reflow the row. `theme.rs` pins both LED values and their
distinguishability bounds; `docs/usage.md`'s transport description and `docs/invariants.md`'s
layout guarantee were updated in the same change, and the options menu keeps its
`Repeat: On/Off`/`Shuffle: On/Off` text rows through the label helpers.

**Validation gap:** no-observability — the state surfaced only as label text and sunken chrome,
which no pixel-level test sampled; the pixel harness now reads the LED square and the raised
face directly.

### Transport buttons draw dark faces with light glyphs, inverting the base skin's light metal buttons (found by the reference-comparison pass 2026-10-29) — fixed 2026-10-30 by the bugfix role

**Symptom.** Every transport-row button (Previous, Play, Pause, Stop, Next, Repeat,
Shuffle, EQ, PL) is a dark `#4C4C4C` (76,76,76) tile with a light `#DEDEDE` (222,222,222)
glyph. The base skin's buttons are light metal — faces (189,198,198)/(173,181,181)/
(198,206,206) — with the glyph engraved dark and a white highlight; the repo's mockup
(`docs/screenshots/player.png`) draws them the same way (light face, dark glyph). The
app's rendering reads as the photographic negative of both.

**How to reproduce.** Run the app and sample the transport row: the Previous button's
face at (5,137) reads (76,76,76) and its glyph at (14,147) reads (222,222,222). In
`winamp-2.x-stack.png` the same button (x 16..40, y 88..103) has face pixels
(189,198,198)/(173,181,181) and near-black glyph pixels with (239,255,255) highlights.

**Suspected cause.** `theme.rs`'s `BUTTON_FACE = Color::from_rgb(0.30, 0.30, 0.30)`
(plus `BUTTON_FACE_HOVERED`/`BUTTON_FACE_PRESSED`) is the gray that every button style
fills with, and the button text/glyph styles use the light `TEXT`/`PLAYING_ROW_TEXT`
colors, so the light-face/dark-glyph convention was never encoded.

**Fixed by.** Re-sampled the mockup (`docs/screenshots/player.png`): resting transport
button face (185,196,209), engraved glyph (57,57,90), near-white top bevel (239,255,255).
`theme.rs` now carries that light metal ladder (`BUTTON_FACE`/`BUTTON_FACE_HOVERED`
(195,206,219)/`BUTTON_FACE_PRESSED` (167,178,191)), the new `BUTTON_TEXT` engraved-glyph
and `BUTTON_EDGE_LIGHT` highlight constants, and `style.rs`'s `chrome_button_style` paints
the shared chrome with them — covering the transport row's five glyph buttons, its
Repeat/Shuffle and EQ/PL toggles, and the dialog/Dock controls built from the same style.
Consequential flips for readability on the once-dark shared face: the search box value and
icon, the preset pick list's label, and the preset menu's options now draw `BUTTON_TEXT` on
the light face, and browse rows hover within the dark well (`PANEL_EDGE_LIGHT`/`PANEL_EDGE_DARK`)
instead of lifting to metal, whose face would swallow their green text. Regression tests:
`chrome_button_face_is_lighter_than_its_glyph_text`, `transport_button_face_renders_light_metal`,
and the palette pins.

**Validation gap:** none — the existing suite already had the headless pixel harness and
status-driven style builders that reproduced and confirmed the fix; only the
light-face/dark-glyph convention itself was untested before.

### The whole chrome renders neutral gray where the base skin — and the repo's own mockups — are steel blue (found by the reference-comparison pass 2026-10-29) — fixed 2026-10-30 by the bugfix role

**Symptom.** Every chrome surface the app paints is a neutral gray: the window face is
`#2E2E2E` (46,46,46), the wells are `#0D0D0D` (13,13,13), the button faces `#4C4C4C`
(76,76,76), and the bevels `#8C8C8C` (140,140,140) and `#0D0D0D`. The base skin's chrome
is steel blue: the face is `#181829` (24,24,41), the equalizer panel `#31315A` (49,49,90),
the bevel highlights are blue-tinted (66,82,90) and (140,156,181), and the outer edge is
a near-black (0,0,8) outline *outside* the light bevel. The repo's own mockups
(`docs/screenshots/player.png`) are steel blue too: face (53,53,84)/(56,56,88), bevel
highlight (98,98,118) — so the app matches neither the target nor its own design.

**How to reproduce.** Run the app (`cargo run`; the window opens 1024×768 at 1:1), capture
it with any screenshot tool, and sample: the window face at (600,120) reads (46,46,46);
the top bevel at (200,0) reads (140,140,140). Against the reference: `winamp-2.x-stack.png`
(3,30) reads (24,24,41), (0,30) reads (0,0,8), (1,30) reads (66,82,90), (271,13) reads
(140,156,181), and its equalizer panel (20,180) reads (49,49,90). `docs/screenshots/player.png`
(5,20) reads (53,53,84).

**Suspected cause.** `src/ui/theme.rs`'s palette constants are documented as the Winamp
2.x base skin (`WINDOW_BACKGROUND` "The dark gray window face", the module doc "The
Winamp 2.x base-skin palette") but hold neutral grays: `WINDOW_BACKGROUND =
Color::from_rgb(0.18, 0.18, 0.18)`, `LCD_BACKGROUND = Color::from_rgb(0.05, 0.05, 0.05)`,
`BUTTON_FACE = Color::from_rgb(0.30, 0.30, 0.30)`, `PANEL_EDGE_LIGHT =
Color::from_rgb(0.55, 0.55, 0.55)`, `PANEL_EDGE_DARK = Color::from_rgb(0.05, 0.05, 0.05)`.
No constant in the module carries the base skin's (24,24,41)/(49,49,74) blues, and the
window's outer edge is drawn as a light bevel only, with no dark outline outside it.

**Direction.** Re-sample the base-skin faces and bevels from `winamp-screenshots/` (or
from the mockups, which agree on hue) and replace the gray constants with them; keep the
two-part outer border (dark outline outside the light bevel).

**Fixed.** `src/ui/theme.rs` now carries the steel-blue chrome: `WINDOW_BACKGROUND` is the
mockup's face (53,53,84), `PANEL_EDGE_LIGHT` the mockup's blue-tinted bevel highlight
(98,98,118), `PANEL_EDGE_DARK` the base-skin capture's blue-tinted dark bevel (49,57,74),
and a new `WINDOW_EDGE_OUTLINE` (20,20,31) names the mockup's near-black edge ring. The
root view (`src/ui/view/mod.rs`) now wraps the whole scene in a 1px `WINDOW_EDGE_OUTLINE`
ring that insets the content 1px, so the panels' light bevel sits inside the dark outline
— the two-part outer border the entry named. The value chosen is the mockup's (face,
bevel, outline) at the mockup's flat-render brightness, which agrees with the base-skin
capture's hue on every surface; the capture's own pixels vary by region (JPEG-sourced),
so the flat mockup values are the ones a flat renderer can hold. The two 1px rings also
take two rows of the shaded window, so `SHADED_HEIGHT` grows by 2 (the entry's
Button-face/glyph and display-well recolors stay with their own entries). Compared
against `winamp-screenshots/winamp-2.x-stack.png` and `docs/screenshots/player.png`.

**Validation gap:** real-run-needed — the gray chrome was only visible as painted window
pixels; no offline test rendered the root view's pixels until this fix's
`root_view_keeps_the_dark_outline_outside_the_light_bevel` headless capture, and the
reference values themselves came from a bounded X11 capture run.

### A play committing while the signed-out Recently Played restore is in flight is persisted alone, erasing the saved list's rows until the reply lands (found by the bugfix role 2026-10-29) — fixed 2026-10-29 by the bugfix role

Found in the latent-bug hunt (there was no Open entry).

**Symptom.** While the boot resolve of `recently_played=` is in flight, a
play that commits makes `played_songs` non-empty, and
`persist_settings_if_changed` (which runs after every message) then writes
the snapshot's `recently_played=` line from those plays alone — replacing
the file's saved rows instead of keeping them, so a quit during the
answer's window persists a shrunken list; the reply re-composes the list
and the next save rewrites it whole, but the file's rows are gone in
between, and the invariant doc promised no pre-answer save could erase
that line.

**Reproduce.** Seed a player from a saved snapshot with
`recently_played=[song-3, song-1]`, send `Message::ResolveRecentlyPlayed`,
record `song-2` into `played_songs`, and let a message trigger a persist:
the saved snapshot carried `recently_played=song-2` only; see
`a_mid_restore_play_persists_the_seed_rows_with_the_play_on_top`
(`src/ui/tests/settings_tests.rs`), which failed this way before the fix.

**Cause.** `persist_settings_if_changed` chose between two snapshot
sources — `recently_played_seeded` (seed parity, rows empty) and
`played_songs.newest_first_ids` (rows non-empty) — with no notion that a
restore was still in flight: a mid-flight play was treated as the whole
answer before the resolve had answered.

**Fix.** `resolve_recently_played` sets a
`recently_played_restore_pending` flag when it issues the resolve task and
`recently_played_resolved` clears it whatever the reply holds; while it
stands, the pre-answer persist composes the seed's rows underneath the
mid-flight plays' ids (the composition the reply reproduces when every
seed id still answers), so no pre-answer save erases a row the file
already held; an id the answer drops falls out at the next save. The doc
paragraph in `WinampPlayer`'s `persist_settings_if_changed` comment names
the flag, and `docs/invariants.md`'s "Signed-out Recently Played" section
names the flag and its test.

**Validation gap:** unclear-invariant (closest tag) — the invariant doc
already asserted "a persisted line cannot be erased by any pre-answer
save" but the code only honored it while the rows stood empty, so the
actual persist-ordering guarantee had to be reconstructed against the
resolve's reply composition; the reconstructed guarantee is pinned in
docs/invariants.md's Signed-out Recently Played section in the same
commit.

### A line-break-bearing song id in a saved song list splits its `user_playlist=` settings row in two, injecting settings lines of its own — fixed 2026-10-29 by the bugfix role

Found in the latent-bug hunt (there was no Open entry; the same played-id
class was fixed for `recently_played=`/`current_track=` earlier today).

**Symptom.** A saved list's song ids come verbatim from the showing list
(`save_list.rs`), and an id is seam text like a played id: one carrying a
line break would split the list's `user_playlist=<name>:<ids>` row in two
in the settings file and let the id's tail be read as settings lines of
its own (`song-7\neq_auto=on` would even flip a visible setting).

**Reproduce.** Build a `Settings` with `SavedPlaylist { song_ids:
vec!["song-7\neq_auto=on"] }` and call `to_text()`: before the fix the
rendered text carries a bare `eq_auto=on` body line; see
`a_line_broken_playlist_song_id_writes_one_whole_settings_line`
(`src/settings.rs`).

**Cause.** `settings/text.rs`'s `user_playlist=` writer flattened the
list's name but pushed its song ids verbatim, unlike the sibling
`recently_played=`/`current_track=` id rows.

**Fix.** The writer flattens `\r`/`\n` to spaces in a saved list's song
ids too; regression test added, `docs/invariants.md`'s saved-lists
section names the id guard and its test.

**Validation gap:** none — the added codec test reproduced and confirmed
it before and after the fix.

### A played song id carrying a line break splits its `recently_played=`/`current_track=` settings rows in two, injecting settings lines of its own (found by the bugfix role 2026-10-29) — fixed 2026-10-29 by the bugfix role

**Symptom:** the two id rows the settings writer carries verbatim — `recently_played=` and
`current_track=`, both fed the played song's id — had no `\r`/`\n` flatten, unlike their
siblings `eq_custom_preset=` and `user_playlist=`, whose name writers flatten line breaks to
spaces. An id carrying a line break (a seam answering with one, or any future producer of ids)
split its row: the id's tail became a settings line of its own at the next load — an id like
`song-7\neq_auto=on` could flip a visible setting, matching the two pasted line-break bugs of
the same class already fixed this day (BUGS-FIXED.md's `user_playlist=` and `eq_custom_preset=`
entries); the play seams have no naming panel to refuse at, so the writer guard is the only
seam-side protection.

**Reproduce:** `make test-one TEST=a_line_broken_played_id_writes_one_whole_settings_line` —
before the fix the written text carried a body line starting `eq_auto=on` (also `shuffle=on`
and `volume=1` tails), and the round-trip equality to the flattened snapshot failed; both pass
after.

**Cause:** `settings::text::to_text` pushed both rows' id values raw into the line-based
`key=value` file. The fix flattens `\r`/`\n` to spaces in the `recently_played=` tokens and the
`current_track=` value, mirroring the existing name-writer guards.

**Validation gap:** none — the new codec test (`src/settings.rs`, written with the fix)
reproduced the split write before the fix and passes after, in the same manner as the
`user_playlist=` class fix's codec test; the class had no test in the existing suite.

### The Save list panel's `Delete` shows `No such playlist` for a pasted line-break name instead of the save flow's `Use one line` — fixed 2026-10-29 by the bugfix role

**Symptom.** With the Save list panel open, pasting a multi-line name into the box and pressing
`Delete` showed the inline `No such playlist` note and removed nothing — misleading, since a
saved list can hold that same name with the break flattened to a space; the Save preset panel's
`Delete` shows the correct inline `Use one line` note for the same input, and the save-list
delete's own contract casts it as mirroring `save_list_submitted`'s refusals.

**Reproduce.** Open the Save list panel, paste a name containing `\n` (e.g. `Morning\nDrive`),
press `Delete`: the note read `No such playlist` instead of `Use one line`.

**Cause.** `delete_list_submitted` (`src/ui/handlers/save_list.rs`) carried the empty and colon
refusals of the save flow but omitted its line-break refusal, so a break in the name fell through
to the saved-list lookup, matched nothing (the writer flattens line breaks, so no stored name can
contain one), and reported `No such playlist`.

**Validation gap:** none — the extended refusal test (`delete_list_submitted_refuses_blank_colon_line_break_and_unknown_names`)
failed before the fix (`No such playlist` vs `Use one line`) and passed after.

### A pasted line break in a save-list name splits its `user_playlist=` settings row in two, injecting settings lines of its own (found by the bugfix role 2026-10-29) — fixed 2026-10-29 by the bugfix role

The Save list naming panel's submit (`handlers::save_list::save_list_submitted`, landed after the
equalizer's identical fix) refused only an empty and a colon-bearing name, and the settings
writer wrote a `user_playlist=` name with no flatten — unlike its sibling `eq_custom_preset=`
name, which both refuse and flatten. A multi-line paste in the name box (typing cannot put one
in; the text input accepts pasted newlines) then split the row: `SaveListNameChanged("My
List\neq_auto=on")` + `SaveListSubmitted` wrote `user_playlist=My List` followed by
`eq_auto=on:<ids>` as a line of its own, so the tail was read as top-level settings text at the
next launch and the saved name was truncated (a tail that is itself a real settings line, such
as a pasted `eq_auto=true\n`, could also flip a visible setting).
Reproduced before the fix by a new codec test (the
written file carried 30 lines; the row's tail had become top-level settings text) and by a
new panel test (the save went through silently). The panel now refuses a name containing
`\n` or `\r` with the same `Use one line` note the Save preset panel shows, and the writer
flattens `\r`/`\n` to spaces in a saved list's name as defense in depth, matching the preset
name guard.

**Validation gap:** no-repro — nothing in the existing suite drove a line-broken save-list
name (its tests covered only empty and colon names), so it was confirmed only after writing
the new codec and panel tests here, the closest-fit tag.

### A pasted line break in a save-preset name splits its settings row in two, injecting settings lines of its own (found by the bugfix role 2026-10-29) — fixed 2026-10-29 by the bugfix role

**Symptom:** a preset name pasted into the equalizer's `Save preset…` naming panel could carry a
`\n` or `\r` (iced's text input inserts a multi-line paste verbatim). Saving it wrote the name
raw into the settings file's `eq_custom_preset=<name>:<curve>` line, so the row split at the
paste's line break: the preset silently vanished on the next load, and the name's tail became
fresh settings lines of its own — a name like `Fuzz\neq_auto=on` flipped a visible setting on
the next launch. The only free text the file carries and the writer did not guard.

**Reproduce:** `cargo test -- a_line_broken_preset_name_writes_one_whole_settings_line
save_preset_submitted_refuses_a_name_with_a_line_break` — before the fix the written file carried
`eq_custom_preset=Fuzz\nBass:…` (the round-trip test saw two lost presets and a broken file), and
the naming panel saved the flagged name instead of refusing it.

**Cause:** `to_text` pushed `preset.name` verbatim into a line-based `key=value` file, and
`save_preset_submitted` refused only empty, built-in, and colon names. The fix refuses a name
with a line break at the panel (`Use one line` note) and flattens line breaks to spaces in
`to_text` as defense in depth.

**Validation gap:** none — the added codec round-trip and handler-refusal tests reproduced the
broken write and the unmet refusal before the fix and pass after.

### A persist before a relaunch's sign-in lands erases the saved `music_kit_user_token=` line from the settings file — fixed 2026-10-29 by the bugfix role

**Symptom:** a launch that passes a saved token to `init_service` but whose session never arrives
(sign-in skipped with the variable unset, still in flight, or failed) loses that token on the next
persist: any changed knob rewrites the settings file with no `music_kit_user_token=` line, so the
next launch has to re-run the browser flow even though a valid saved token existed. The save path's
docs and docs/usage.md both promised the saved line is left alone until a fresh sign-in overwrites
it.

**Reproduce:** `make test-one TEST=a_sessionless_run_keeps_the_adopted_saved_token` — adopt a saved
snapshot carrying a token on a sessionless player and send one volume message: before the fix the
written snapshot's token was `None` instead of `Some("ey1.user.ey")`; after the fix it keeps the
adopted value. `the_landed_sessions_token_replaces_the_adopted_one` covers the rotation case: a
session that lands replaces an adopted stale token in the next write.

**Cause:** `persist_settings_if_changed` set the snapshot's token straight from the service session
(`session_user_token`), so a no-session run wrote `None` over the value the launch adopted. The fix
falls back to the adopted token while no session is stored.

**Validation gap:** unclear-invariant — the existing suite pinned the sessionless run's "stores
none" behavior (a fresh-start run correctly stores none), so the erasure of an adopted token was
green; the reconstructed guarantee (a sessionless persist keeps the adopted token until a session's
token replaces it) is recorded in docs/invariants.md's settings section in the same change.

### Play after a relaunch with a restored last-played track does nothing (found by the bugfix role 2026-10-29) — fixed 2026-10-29 by the bugfix role

**Symptom.** The last-played-track persistence feature promised that "Play starts it again from
the beginning" at the next launch (docs/usage.md), but the explicit Play (transport button, X key)
and the media-key Play/Pause only called the service's resume, which does nothing when the fresh
service has neither a loaded preview nor the URL `stop` remembers — exactly the state the boot
restore leaves. Reproduce: restore a saved `current_track` id into a player over a fresh service
and drive `Message::Play`; before the fix the transport stayed stopped and the audio backend saw
no call.

**Cause.** The replay needs the id resolved through a library seam the UI did not have, so the
feature's promise was documented without a code path to keep it.

**Fix.** `AppleMusicService::get_song_by_id` (REST aside: signed-in answers from the
whole-library songs collection, signed-out from the sample list) resolves the id; Play and the
stopped half of the media-key Play/Pause route through `replay_from_stopped`/`replay_candidate`,
which resume normally whenever the transport can answer, and otherwise resolve the saved id and
replay the returned song through `begin_play` — the row-press machinery, so the title is recorded
and AUTO applies. A reply a newer selection superseded (it carries the play generation current
when the resolve was issued, checked before the `try_lock` state read, so async test runtimes stay
lock-free) or a stale id is dropped, leaving the transport stopped.

**Validation gap:** no-observability — the broken Play left no test-visible trace (the service only
printed a stdout line), and no test or invariant pinned the docs' promise, so the gap had to be
closed by pinning the replay end-to-end, its superseded and stale-id drops, and the new seam
(signed-in, signed-out, and guard) rather than reproducing an observed failure.

### A stale `PLANS.md.bak` copy of PLANS.md ships in the repository root (found by the bugfix role 2026-10-29) — fixed 2026-10-29 by the bugfix role

- Symptom: `git ls-files` lists `PLANS.md.bak`, a stale snapshot of PLANS.md as it
  stood before the Manual playlist advance plan landed, committed at the root by
  a10c0361b. Nothing references it and its contents have already drifted from
  the real PLANS.md.
- Reproduce: `git ls-files | grep -Ei '\.(bak|orig|rej|sw[po])$|~$'` lists it.
- Cause: the edit that moved the plan entry left a backup file beside
  `PLANS.md` and the merge picked it up.
- Fix: delete the file and guard against a recurrence with
  `repo_hygiene::tests::no_backup_artifacts_ship_in_the_repository`
  (`src/repo_hygiene.rs`), which fails while any
  `*.bak`/`*.orig`/`*.rej`/`*.swp`/`*.swo`/`*~` artifact sits in the checkout
  (`.git` and `target` excluded).

**Validation gap:** no-observability — the stray file broke no build or test and
left no trace, so a tree-hygiene test was needed to surface it at all.

### A song tagged literally "Unknown" shows a second "Unknown" row in Genres or Composers, apart from the blank-field Unknown group (found by the bugfix role 2026-10-29) — fixed 2026-10-29 by the bugfix role

Song lists grouped by genre or composer name every group after its field's trimmed
spelling; only a blank or all-space field joins the sentinel `Unknown` group forced last.
A song spelled exactly `Unknown` (any case) got its own group sorted under "u": with songs
tagged `Unknown` and others left blank, the Genres or Composers list showed two rows both
named `Unknown`, the spelled one (say) fourth in a mixed list and the sentinel last.
Reproduce: group songs with genres `Unknown`, `Rock`, blank — the list read Rock, Unknown,
Unknown. Cause: `trimmed_text_key` in `src/ui/song_groups.rs` returned a key for any
non-blank text. Fix: it now returns `None` for text spelling `unknown` case-insensitively,
merging it with blank text into the one sentinel group (tests in `src/ui/genres.rs`,
`src/ui/composers.rs`, and `src/ui/song_groups.rs`).
**Validation gap:** unclear-invariant — the grouping never pinned what a field value spelled
`unknown` should do; the reconstructed invariant (a literally spelled "unknown" field joins
the blank-field Unknown group, so a grouped list shows at most one row named "Unknown") is
recorded in docs/invariants.md in the same commit.

### A `releaseDate` of `0000…` maps to a displayable year 0 instead of no year (found by the bugfix role 2026-10-29) — fixed 2026-10-29 by the bugfix role

`release_year` in `src/apple_music/rest/wire/mapping.rs` accepted any four
ASCII digits as a year, so a `releaseDate` of `"0000"` or `"0000-00-00"`
mapped to `Some(0)` rather than the `None` "malformed" sentinel that
`Song::year` documents. `Some(0)` is user-visible: the File info panel drew
"Year: 0" and the Years browse list showed a group named "0".

**Reproduce:** run `make test-one
TEST=release_date_absent_or_malformed_maps_to_no_year` with
`{"name":"Opening","releaseDate":"0000"}` in its case list; before the fix it
failed with `left: Some(0)`, `right: None`.

**Fix:** `release_year` now parses the leading four digits and maps a parsed
`0` to `None`, like a non-numeric date.

**Validation gap:** none — `release_date_absent_or_malformed_maps_to_no_year`
reproduced it once the `"0000"` cases were added, and confirmed the fix.

### A balance-drag doc comment starts mid-sentence after its first line was dropped (found by the bugfix role 2026-10-26) — fixed 2026-10-26 by the bugfix role

`balance_change`'s doc comment in `src/ui/handlers/mixer.rs` began with
"`/// that lands near it snaps to exactly center`", a sentence fragment: the
handler reordering in `2b684add9` dropped the first line, "The balance
slider's drag: sets the stereo balance. A move toward center". Rustdoc
rendered the handler's documentation starting mid-sentence, so the comment no
longer said what the drag does.

**Reproduce:** compare `git show de72c2e95:src/ui/handlers/mixer.rs` (the full
comment) with the file before this fix
(`git show 4ff029ee^:src/ui/handlers/mixer.rs`); it opens at `that` instead.

**Fix:** restored the dropped line above the existing fragment.

**Validation gap:** no-observability (closest fit) — no check reads private
doc prose, so the truncated comment left no failing trace; comparing the
current source with the commit history confirmed it. No behavior changed, so
no behavior regression test applies.

### A NaN settings value starts the player muted instead of at its default (found by the bugfix role 2026-10-26) — fixed 2026-10-26 by the bugfix role

A settings file line such as `volume=NaN` was accepted: `f32::from_str` reads
`NaN`, so `Settings::from_text` stored it, and `apply_to`'s NaN-safe
`clamp_volume` then mapped it to silence (`0.0`) instead of the documented
per-key default (`0.5`). A hand-edited or corrupted line therefore muted
playback silently. The same line for balance, preamp, or a band gain happened
to match its field's neutral default, hiding the gap there.

**Reproduce:** `Settings::from_text("volume=NaN\n")` held a NaN volume, and
`settings.apply_to(&mut AppState::default())` left `state.volume()` at `0.0`
rather than `0.5`.

**Fix:** the float fields and `eq_band_*` now parse through
`parse_number_into`, which ignores a NaN and keeps the field's default;
infinities are still out-of-range values that the state setters clamp.

**Validation gap:** none — the existing suite reproduced and confirmed it;
the regression test `from_text_ignores_nan_numbers` failed before the fix and
passes after.

### A UTF-8 BOM in the settings file drops the first setting (found by the bugfix role 2026-10-26) — fixed 2026-10-26 by the bugfix role

`FileStore::load` decodes the settings file with `String::from_utf8_lossy`, which
keeps a leading UTF-8 BOM as U+FEFF. `Settings::from_text` trimmed each key but
not that marker, so the first line's key became `\u{feff}volume` and was treated
as unknown: that setting silently fell back to its default. A file saved by an
editor that writes a BOM therefore lost its first setting with no diagnostic.
`from_text` now strips one leading U+FEFF before splitting lines. The new
`from_text_ignores_a_leading_utf8_bom` test read the default 0.5 for `volume`
before the fix and reads the file's 0.25 after it.

**Validation gap:** none — a unit test over `Settings::from_text` reproduced it
directly; the parser's silent fallback left no failing behavior to observe
elsewhere.

### IPv4-translated and ISATAP preview addresses slip past the guard (found by the bugfix role 2026-10-26) — fixed 2026-10-26 by the bugfix role

`ip_is_internal` refused the IPv4 address embedded in 6to4, NAT64, and Teredo
addresses, but not the other two fixed forms a preview host can resolve to:
IPv4-translated (`::ffff:0:0:0/96`, IPv4 in the last 32 bits) and ISATAP (any
prefix with interface identifier `0:5efe` or `200:5efe` before the IPv4 in the
last 32 bits). `Ipv6Addr::to_ipv4` decodes neither, so `::ffff:0:10.0.0.1` and
`2001:4860::5efe:127.0.0.1` passed both `preview_url_problem` and
`PublicAddressResolver`. Both forms now decode the last 32 bits, and a public
translated or ISATAP address is still allowed. An ISATAP marker inside a 6to4,
NAT64, or Teredo address does not bypass that prefix's own check, so a prefix
with a public embedded IPv4 stays public even when its last 32 bits look
internal. The new IPv4-translated and ISATAP internal rows in
`ip_is_internal_refuses_every_internal_range_and_allows_public_addresses`
failed before the fix and pass after; the rows that overlap a 6to4, NAT64, or
Teredo prefix already passed before it and pin that the prefix's own check
wins over the ISATAP marker. The new public rows pin that the guard does not
reject the forms wholesale.

**Validation gap:** unclear-invariant — the guard's documented "transition
address embedding an internal IPv4" guarantee did not say which transition
forms count, so the missing fixed-layout forms had to be reconstructed and are
now recorded in `docs/invariants.md`.

### A Teredo preview address with an internal server slips past the guard (found by the bugfix role 2026-10-26) — fixed 2026-10-26 by the bugfix role

`ip_is_internal` treated Teredo's server IPv4 (bytes 4..8 of
`2001:0000::/32`) as bitwise-complemented like the client field, but RFC 4380
stores the server in plain form and obfuscates only the client. A preview
hostname resolving to `2001:0:7f00:1:0:0:f7f7:f7f7` (server 127.0.0.1, client
8.8.8.8) therefore passed `PublicAddressResolver`, and a public Teredo server
whose complement lands in an internal block (128.255.255.254 complements to the
loopback 127.0.0.1) was wrongly refused. The server field is now read plain and
only the client field complemented. The new row
`("2001:0:7f00:1:0:0:f7f7:f7f7", true)` in
`ip_is_internal_refuses_every_internal_range_and_allows_public_addresses`
failed before the fix and passes after, and the new row
`("2001:0:80ff:fffe:0:0:f7f7:fbfb", false)` pins the public-server case the
old complement read would have refused.

**Validation gap:** none — the existing range table reproduced it directly; no
other infrastructure was missing.

### A deprecated site-local IPv6 preview address slips past the guard (found by the bugfix role 2026-10-26) — fixed 2026-10-26 by the bugfix role

`ip_is_internal` refused IPv6 unique-local (`fc00::/7`) and link-local
(`fe80::/10`) addresses but not the deprecated site-local block (`fec0::/10`),
so a preview hostname that resolved to a site-local address passed
`PublicAddressResolver` and could reach a host routed inside the local site.
The guard now refuses `fec0::/10` as well. The new table row
`("fec0::1", true)` in
`ip_is_internal_refuses_every_internal_range_and_allows_public_addresses`
failed before the fix and passes after, and
`preview_url_problem_unwraps_a_disguised_internal_host` now pins the URL
spelling `https://[fec0::1]:443/preview.m4a` too.

**Validation gap:** none — the existing range table reproduced it directly; no
other infrastructure was missing.

### A scoped IPv6 preview URL slips past the preview host guard (found by the bugfix role 2026-10-26) — fixed 2026-10-26 by the bugfix role

A preview URL whose host is a scoped IPv6 literal — `https://[fe80::1%lo]/...`,
including RFC 6874's `%25` spelling — was accepted by `preview_url_problem`:
`std::net::IpAddr::parse` rejects the zone suffix, so the host fell through the
"ordinary DNS name" branch and never reached `ip_is_internal`, even though the
literal is link-local. The guard now refuses any host carrying `%` with the
reason "must not carry a zone identifier"; the new test
`preview_url_problem_rejects_a_scoped_ipv6_literal` failed before the fix and
passes after.

**Validation gap:** none — a unit test on the pure guard reproduced it; no
other infrastructure was missing.

### A negative duration fails the whole album fetch (found by the bugfix role 2026-10-26) — fixed 2026-10-26 by the bugfix role

A song resource whose `attributes.durationInMillis` was negative failed the
whole collection parse (`invalid value: integer \`-1\`, expected u64`), so
loading the album returned an error instead of its songs, and the album
running-time request failed the same way. The wire field now parses the
duration as a JSON number and maps a non-positive, fractional, or above-`u64`
value to the model's `0` "no duration supplied" sentinel through
`duration_millis`; the new tests
`songs_from_album_maps_an_unusable_duration_to_zero` and
`get_album_durations_counts_an_unusable_duration_as_zero` failed before the fix
and pass after.

**Validation gap:** none — a direct unit test reproduced it; the existing
mapping tests covered only an absent duration.

### A negative track number fails the whole album fetch (found by the bugfix role 2026-10-26) — fixed 2026-10-26 by the bugfix role

A song resource whose `attributes.trackNumber` was negative failed the whole
collection parse (`invalid value: integer \`-1\`, expected u32`), so loading
the album returned an error instead of the songs, and the File info panel's
documented "`None` for a non-positive number" rule never applied. The wire
field now parses the track number as a JSON number and maps non-positive,
above-`u32::MAX`, fractional or exponent values to `Song::track_number`'s
`None` sentinel; the new tests
`songs_from_album_maps_a_negative_track_number_to_none`,
`songs_from_album_maps_an_oversized_track_number_to_none` and
`songs_from_album_maps_a_fractional_or_exponent_track_number_to_none` failed
before the fix and pass after.

**Validation gap:** none — a direct unit test reproduced it; the existing
mapping tests covered only absent, `null`, and `0`.

### A duration reply with no length leaves the Jump to time panel open but invisible (found by the bugfix role 2026-10-25) — fixed 2026-10-25 by the bugfix role

With the panel open, a current `PlaybackDuration` reply of `None` cleared
`playback_duration` but left `jump_time_visible` set; the view hides the panel
without a length, so it stayed open unseen (the same symptom as the Stop case).
Fixed in `playback_duration` (handlers/playback/preview.rs), which now closes
the panel when the reply carries no length; test
`a_duration_reply_without_a_length_closes_the_panel` failed before the fix.

**Validation gap:** none — a unit test reproduced it directly.

### Stop leaves the Jump to time panel open but invisible (found by the bugfix role 2026-10-25) — fixed 2026-10-25 by the bugfix role

Stop (or a new selection) cleared `playback_duration`, which the view needs to draw the Jump to time panel, but left `jump_time_visible` set. The panel vanished while the flag stayed true, so the next Ctrl+J only closed the invisible panel, and the panel reappeared with its old query once a later preview reported a length. `reset_position_readout` now clears the flag; regression test `stop_closes_the_panel_whose_preview_length_it_clears` in `src/ui/tests/jump_time_tests.rs` failed before the fix.

**Validation gap:** none — a unit test on the existing player fixture reproduced it.

### The largest test modules are flat files, so a failure's fixtures are far from the test (found by the steward role 2026-10-24) — fixed 2026-10-24 by the bugfix role

**Symptom.** Four test modules are still single flat files with no inner `mod` splits: `src/ui/tests.rs`
(9,087 lines), `src/ui/views/tests.rs` (3,613), `src/apple_music/tests.rs` (3,185), and
`src/music_kit_auth/tests.rs` (1,840). A test in
`src/ui/tests.rs` can sit thousands of lines from the fixture it uses, so finding that fixture means
grepping or scanning the whole file, and a full read costs most of a role's reading budget. Concurrent
worktrees also keep adding tests to the same file, so their merges collide there. This is a
maintainability risk, not a runtime defect: nothing fails because of it today.

**How to reproduce.** `wc -l` on the paths above reports those lengths, and
`grep -c '^\s*mod '` reports 0 for each of the four, so none is split by concern (re-measured 2026-10-24).

**Suspected cause.** Each `tests.rs` grew by appending tests for every feature that landed in its module;
nothing divides it into submodules the way the production code is divided, so the file keeps growing
without a boundary that prompts a split.

**Direction.** When a bug is next hard to locate inside one of these files, split that module by concern
(for example browse, playback, settings, and layout tests) into sibling submodules or a `tests/`
directory, keeping shared fixtures in `test_support`. Split the file that is being worked in rather than
all four at once, and move tests without changing their assertions.

**Progress.** `src/audio/tests.rs`, `src/apple_music/rest/tests.rs`, and `src/music_kit_auth/tests.rs` are now split into `tests/` directories by concern (the last into `bootstrap`, `tokens`, `authorize`, `http_request`, `server`, and `opener`, with shared helpers in `mod.rs`), tests moved without changing assertions. Also `src/apple_music/tests.rs`, now `tests/` (`validation`, `browse_sample`, `browse_rest`, `play_track`, `audio_forwarding`, `transport`, `threads_and_session`, shared helpers in `mod.rs`). Also `src/ui/views/tests.rs`, now `tests/` (`browse`, `now_playing`, `lcd_display`, `transport`, `equalizer`, `shade`, `chrome`, `seek_wheel`, shared helpers in `mod.rs`). Finally `src/ui/tests.rs`, now `tests/` (one `*_tests.rs` file per concern: `settings`, `loading`, `transport`, `shortcuts`, `mixer`, `browse`, `scroll`, `flat_lists`, `search`, `view`, `stepping`, `window`, `sort`, `readouts`, `timers`, `panels`; shared helpers in `mod.rs`). All four modules are split.

**Validation gap:** none — the failure was structural (file size), and `wc -l` plus the unchanged test run confirmed the split.

### Preview download rejects a body of exactly the 10 MiB cap (found by the bugfix role 2026-10-23) — fixed 2026-10-23 by the bugfix role

Symptom: a preview response whose body is exactly `MAX_PREVIEW_BYTES` (10 MiB) fails with
`reading the preview failed: the response body is larger than request limit: 10485760`, even
though the download's documented cap accepts a body of the cap.

How to reproduce: `a_preview_of_exactly_the_cap_reaches_the_decoder` in `src/audio/tests.rs`
serves a `Content-Length: 10485760` body and calls `download_and_decode`; before the fix it
returned that read error instead of reaching the decoder.

Suspected cause: `download_and_decode` set `ureq`'s wire limit to exactly `MAX_PREVIEW_BYTES`,
so reading the last byte of an exactly-at-cap body tripped the limiter. The REST transport had
the same boundary and was fixed to `MAX_PREVIEW_BYTES + 1`; this preview call kept the old
limit. The wire limit now sits one byte above the cap, and the decoded-length check still
rejects anything over the cap.

**Validation gap:** unclear-invariant — the preview section stated a cap but not whether a body
of exactly the cap is legal; that accepted boundary was carried over from the REST transport's
reconstructed section and is now stated in `docs/invariants.md` under "Preview download".

### Preview URL guard accepts IPv4 multicast and reserved ranges (found by the bugfix role 2026-10-23) — fixed 2026-10-23 by the bugfix role

Symptom: `ip_is_internal` — the preview fetch's SSRF guard — returned `false` for IPv4
multicast addresses such as `224.0.0.1`, `224.0.0.251` (mDNS), and `239.255.255.250` (SSDP), and
for the reserved `240.0.0.0/4`, benchmarking `198.18.0.0/15`, IETF protocol-assignment
`192.0.0.0/24`, and deprecated 6to4 relay anycast `192.88.99.0/24` ranges. IPv6 multicast was
already refused, so a preview URL whose host was an address literal in one of those IPv4 ranges
passed `preview_url_problem` and the audio agent's resolver and would be fetched, reaching a
link-local service.

How to reproduce: the table test
`ip_is_internal_refuses_every_internal_range_and_allows_public_addresses` in
`src/apple_music/tests.rs`; before the fix `ip_is_internal(224.0.0.1)` was `false` and the test
failed with `ip_is_internal(224.0.0.1) should be true`.

Suspected cause: the IPv4 branch enumerated `is_private`, `is_loopback`, `is_link_local`,
`is_unspecified`, `is_broadcast`, `is_documentation`, `0.0.0.0/8`, and CGNAT, but omitted the
non-public ranges above; the IPv6 branch did call `is_multicast`.

**Validation gap:** unclear-invariant — the guard's written contract named only "private,
loopback, link-local, or unspecified" while the code also rejected documentation, `0.0.0.0/8`,
and CGNAT, so the intended "public unicast only" rule had to be reconstructed; it now lives in
`docs/invariants.md` under "Preview host guard".

### Shuffle's Previous skips a play paused before its completion (found by the bugfix role 2026-10-23) — fixed 2026-10-23 by the bugfix role

Symptom: with Shuffle on, Previous retraces past a track the user paused, so the step lands on an
older song than the one actually played before the current one. `README.md` says Shuffle's Previous
retraces "the tracks actually played before the current one".

How to reproduce: select a song, then press Pause after the selection's play has committed but
before its `TrackPlayed` completion reaches `update` (the Pause's `TransportSettled` can be
processed first). The play committed, but `update` sees `is_playing == false`. Deterministically,
the regression test `track_played_records_a_play_paused_before_its_completion` in
`src/ui/tests.rs` drives that state order: record song-1 and song-2, set `current_track` to song-3
and call `AppState::pause`, then feed `TrackPlayed`, record song-4, and ask
`play_history.previous` from song-4. Before the fix it returned song-2, skipping the paused song-3.

Suspected cause: `handlers::playback::track_played` inferred the play's outcome from the shared
`is_playing` flag (`if state.is_playing && let Some(current) ...`), but Pause and Stop clear that
flag after a play has committed, and Pause's `paused` flag is gone again after a Stop. The
completion now carries its own `committed` outcome from `play_into` (`true` only for `Ok`), so the
handler never reads mutable transport state to decide whether the play happened.

**Validation gap:** unclear-invariant — the rule for a play paused before its completion was not
written down, and the handler inferred it from mutable shared state; the reconstructed guarantee
now lives in `docs/invariants.md` under "Play history".

### Equalizer frequency labels run together at the default window size (found by qa 2026-10-23) — fixed 2026-10-23 by the bugfix role

Symptom: the equalizer's ten band labels are unreadable as separate frequencies. The row reads
`60 1703106001K 3K 6K 12K14K16K`: `170`, `310`, `600`, and `1K` touch, and so do `12K`, `14K`,
and `16K`. `docs/screenshots/player.png` shows the same ten labels separated under their own
sliders.

How to reproduce (X11/Xwayland, `DISPLAY=:1`, `WAYLAND_DISPLAY` unset):

1. `cargo build --locked` and run `target/debug/nostalgia` from a scratch directory. The app
   opens one window titled `nostalgia`; at this machine's 1.5x scale it is 1536x1152 at root
   +1152+471.
2. Capture the window (`DISPLAY=:1 import -window <id> app.png`; `xwd` also works but its
   frames can lag several seconds behind the app, so use `import` and re-capture before
   measuring).
3. Crop the band-label row, roughly x 0-420, y 458-503 in image pixels:
   `convert app.png -crop 420x45+0+458 +repage -resize 200% labels.png`.

Expected: ten separated labels, `60`, `170`, `310`, `600`, `1K`, `3K`, `6K`, `12K`, `14K`,
`16K`, each readable under its own slider as in `docs/screenshots/player.png`.

Actual: adjacent three-character labels have no visible gap and read as one string,
`1703106001K` and `12K14K16K`.

Suspected cause: `view_equalizer` in `src/ui/views/equalizer.rs` pushes each band as a
`Column` holding a `VerticalSlider` and a size-12 `Text` label into a `Row` with the default
zero spacing and no label width, so the labels touch wherever the text is wider than the
slider column.

**Validation gap:** none — at fix time the suite had no layout assertion for the equalizer
labels, so qa confirmed the collision only from the captured window; the shared
`src/ui/layout_capture.rs` harness now lays the band row out with iced's headless tiny-skia
renderer and asserts a gap between every pair of neighbouring labels.

### Sort renders below Top instead of beside it, contradicting the documented layout (found by qa 2026-10-23) — fixed 2026-10-23 by the bugfix role

Symptom: the README's Usage section says "A `Sort` button beside `Top` reorders the showing
list", and the Sort invariant in `docs/invariants.md` says `views::view_sort_button` "draws
the button beside Top", but on the Artists list the two buttons render in consecutive rows at
the left edge, one above the other. `src/ui/mod.rs` pushes each button into the root `Column`
separately (`view_top_button()` around line 737, `view_sort_button()` around line 739), so no
width ever places them side by side. This is a layout-only divergence: the buttons are both
visible and labelled.

How to reproduce (X11/Xwayland, `DISPLAY=:1`, `WAYLAND_DISPLAY` unset):

1. `cargo build --locked` and run `target/debug/nostalgia` from a scratch directory, with the
   display exported. The app opens one window titled `nostalgia`; at the 1.5x scale of this
   machine it is 1536x1152 at root +1152+471 (window id `0x1600002` in this run).
2. Capture it: `DISPLAY=:1 xwd -id 0x1600002 -out app.xwd && convert app.xwd app.png`.
3. Inspect the left edge above the `Search library` box: `Top` and `Sort` occupy the same
   narrow x range at the far left (roughly x 0-73 image pixels) in consecutive ~40-pixel-tall
   rows, Top roughly y 440-480 and Sort roughly y 480-520 (image pixels; divide by 1.5 for
   logical layout pixels). Both share the same left edge because each is its own row.

Expected: `Top` and `Sort` on the same row, Sort immediately to the right of Top, as the README
and the invariant's "beside Top" wording promise.

Actual: Sort is the next row below Top, and `All Songs` is the row below that; every browse
control stacks vertically at the left edge.

Suspected cause: the root `Column` in `src/ui/mod.rs` gets the two buttons as two separate
`.push()` calls, and a `Column` stacks its children. Wrapping `view_top_button()` and
`view_sort_button()` in one `Row` before pushing it would render them beside each other.

**Validation gap:** none — at fix time the existing suite had no layout assertion, so qa could confirm the divergence only by running the app and measuring the captured window; the shared `src/ui/layout_capture.rs` harness now lays the root `view` out offline and `browse_nav_buttons_place_sort_beside_top` pins their laid-out bounds.

### Sorted browse lists stay sorted after Back, contradicting the one-shot guarantee (found by the bugfix role 2026-10-23) — fixed 2026-10-23 by the bugfix role

**Symptom.** Pressing Sort, opening a child list, then pressing Back showed the parent list still in
sorted order. `docs/invariants.md` ("Browse row order") and the README both promise the reorder is
one-shot, so navigating away and back restores the library's order.

**Reproduce.** Seed `player.artists` with rows out of library order, press `Message::SortBrowse`,
switch to `CurrentView::Albums` (what opening an artist leaves behind), then press
`Message::Back`. The artists came back sorted instead of in their seeded order.
`back_restores_a_sorted_artists_list_to_library_order` and
`back_from_songs_restores_a_sorted_albums_list_to_library_order` fail without the fix.

**Cause.** `browse::back` only switched `current_view` and scrolled, so a parent list that stayed
in memory kept the order Sort put it in. Back cannot refetch cheaply (it has no artist id for the
Albums list), so `BrowseList` now records the cumulative permutation back to library order when
Sort runs, composes it on a second Sort, and `restore_library_order` inverts it on Back for the
list being returned to. Any transition that replaces the rows drops the saved permutation, since a
fresh fetch is already in library order.

**Validation gap:** unclear-invariant — the guarantee was written in `docs/invariants.md` and the
README but no test pinned Back, so I first had to confirm the documented one-shot rule (not Back's
no-refetch behavior) was the intended contract; the two new tests now pin it.

### Sort reorders a loading browse list instead of ignoring the press (found by the bugfix role 2026-10-23) — fixed 2026-10-23 by the bugfix role

**Symptom.** Pressing the browse `Sort` button while a list is marked `loading` but still holds
rows reorders those rows and bumps the list's epoch. The documented guarantee
(`docs/invariants.md`, "Browse row order") and the sort plan's acceptance criteria both say a
loading list is a no-op: no reorder, no epoch bump.

**Reproduce.** The app's own transitions always empty a list in `clear` before setting `loading`,
so the state is constructed: give `player.artists` two out-of-order rows and set
`player.artists.loading = true`, then drive `Message::SortBrowse`. The rows came back sorted
(`["Apple", "banana"]`) and the epoch advanced, instead of staying `["banana", "Apple"]` with
the epoch unchanged. `sort_with_an_empty_or_loading_list_is_a_noop` now seeds this state and
fails without the fix.

**Cause.** `BrowseList::sort_rows_by` guarded only `self.items.len() < 2`. It relied on every
loading list also being empty, so the documented loading rule held by accident of transition
order rather than by the guard itself. The guard now returns early when `self.loading` too, and
the two artist sort tests (which seeded rows into the startup list that is still marked loading)
now mark their list loaded, as a list with rows really is.

**Validation gap:** no-repro — the app cannot leave a loading list holding rows, so the failure
had to be reproduced with a crafted list state rather than a real run; the closest tag fits
because no transition reaches the state, and the regression test now pins it anyway.

### A stalled connection is served for its whole budget before the next one, so repeated stalls starve the sign-in callback (found by security 2026-10-22) — fixed 2026-10-22 by the bugfix role

Symptom: the loopback sign-in server serves accepted connections one at a
time, and a connection that never finishes its request is held for the whole
per-connection budget (`CONNECTION_READ_TIMEOUT`, five seconds in production)
before the next connection is accepted. One stalled connection therefore delays
the browser's callback by five seconds; the existing test
`authorize_serves_the_callback_after_a_stalled_connection_is_dropped`
(`src/music_kit_auth/tests.rs`) pins that a single stall is dropped and the
callback that follows is served. The repeated case is not bounded, because the
cost of each hostile connection is *serialized* behind the previous one: N
stalled connections cost N × the budget of the flow's own deadline. With the
production constants (`CONNECTION_READ_TIMEOUT` = 5 s, `AUTH_TIMEOUT` = 300 s)
sixty stalled connections consume the whole five-minute sign-in window, the
browser's `POST /token` callback is never served, and the flow fails with
"timed out waiting for the Apple Music sign-in callback after 300s" — the
owner cannot sign in while the stalls are held open.

Source: any local process that can open TCP connections to the sign-in port.
The port is ephemeral but enumerable from `/proc/net/tcp`, which every local
user can read, and the attacker never has to present the `state` nonce: the
stall happens before any request is routed.

Sink: the single-threaded accept loop in `authorize_with_bounds`
(`src/music_kit_auth.rs`). It calls `listener.accept()` and then serves that
connection inline through `serve_connection`, which blocks in
`read_http_request` until the connection's deadline expires
(`arm_read_timeout` arms `CONNECTION_READ_TIMEOUT`). Only then is the next
connection accepted, so the browser's callback waits in the kernel's accept
backlog behind every hostile connection queued before it.

Path: `authorize_with_bounds` -> `listener.accept()` -> `serve_connection` ->
`read_http_request` -> `read_or_none` -> `arm_read_timeout` (the five-second
per-connection budget) -> the stalled connection is dropped -> the next
`accept()` happens only then -> the browser's `POST /token` is served last.

Missing check: the per-connection budget bounds one connection, not the queue
behind it. There is no aggregate bound on the time hostile connections may
consume and no parallelism, so the budget multiplies by the number of
stalls.

How to reproduce:
- Code path: `src/music_kit_auth.rs`, `authorize_with_bounds` serves each
  accepted connection inline (`serve_connection(&mut stream, ...)`), so the
  next `accept()` happens only after the current connection's deadline.
- Measured (temporary test, since removed): ten connections that each sent
  `POST /token HTTP/1.1\r\nHost: 127.0.0.1\r\n` and then stalled, followed by
  the real callback, with a 100 ms per-connection budget and a 600 ms flow
  deadline. The flow returned `Err("timed out waiting for the Apple Music
  sign-in callback after 600ms")` after 607 ms, and the callback connection
  read an empty response — the callback was never served. The same run with a
  single stalled connection serves the callback (the existing test's case).
- Manual: run with `APPLE_MUSIC_DEVELOPER_TOKEN` set, find the sign-in port
  (`ss -ltnp`), open sixty connections that send nothing, then complete the
  sign-in in the browser. The browser's callback waits behind the queued
  connections and the flow times out.

Suspected cause: the accept loop is single-threaded by design ("Connections
are served one at a time, so each is bounded by `CONNECTION_READ_TIMEOUT` from
the moment it is accepted"), and the module doc draws from that
single-connection bound the conclusion that a local client "cannot starve the
browser's callback until the flow gives up". The bound holds for one
connection; the queue behind it is unbounded, so repeated stalls do starve the
callback. Fixing it means changing how the accept loop dispatches work —
serving accepted connections concurrently, or multiplexing the pending ones —
and the obvious form of that change (a thread per connection) hands the
attacker control of the thread count, so the choice between the options needs
a maintainer rather than a one-line guard.

Fix: the sign-in server now reads the connections it has accepted together instead of one after
another. `authorize_with_bounds` keeps the accepted connections in a pending list, and each pass
polls every one of them without blocking: `http::RequestReader` owns a non-blocking socket and
parses the request from the bytes received so far, so a connection that never finishes its request
no longer holds the accept loop while it waits. Each connection is still dropped when its own
budget (`CONNECTION_READ_TIMEOUT`) is spent from the moment it was accepted, the flow's deadline
stays the outer bound, and the pending list is capped (`MAX_PENDING_CONNECTIONS`) so a flood of
connections cannot grow the server's share of the process's file descriptors without bound — the
oldest pending connection makes way for the newest when the cap is reached. One pass takes on at
most `MAX_ACCEPTS_PER_PASS` connections, so a callback queued behind N connections is served
within `ceil((N + 1) / MAX_ACCEPTS_PER_PASS) + 1` poll intervals (`ACCEPT_POLL_INTERVAL`, 25 ms).
The
incremental parse keeps the `MAX_REQUEST_BYTES` cap, the `Content-Length` overflow guard, and the
malformed-request refusals.

Verification: `make check` green, including the new
`music_kit_auth::tests::authorize_serves_the_callback_after_repeated_stalled_connections`, which
holds ten stalled connections open and then sends the browser's callback. Before the fix it failed
with "timed out waiting for the Apple Music sign-in callback after 600ms" — the callback was never
served — and after the fix the callback is served in milliseconds. The new bounds are pinned too:
`a_stalled_connection_is_dropped_when_its_budget_is_spent` (the stalled connection is closed when
its own budget is spent, not when the flow gives up),
`the_pending_list_is_capped_and_the_oldest_connection_makes_way` (the pending list never grows
past `MAX_PENDING_CONNECTIONS`, and the oldest connection makes way for the newest) and
`one_pass_takes_on_a_bounded_number_of_connections` (one pass takes on at most
`MAX_ACCEPTS_PER_PASS` connections). Each of the three fails when the behavior it names is
removed from the server.

**Validation gap:** unclear-invariant — the existing test covered only a single stalled connection, which the sequential server already handled, so the guarantee the code was meant to keep (the callback is served however many connections are held open) had to be reconstructed before the repeated case could be pinned (closest fit).

### The preview-URL resolver guard is bypassed when an HTTP(S) proxy is configured (found by security 2026-10-09, fixed 2026-10-09)

Symptom: the 2026-10-09 fix added `PublicAddressResolver` (`src/audio.rs`) so a
preview URL whose hostname resolves to an internal address is refused. That
guard only runs when `ureq` resolves the target locally. `http::config_with_timeout`
builds on `ureq::Agent::config_builder()`, which starts from `Config::default()`
and therefore takes `proxy: Proxy::try_from_env()` — `ALL_PROXY`, `HTTPS_PROXY`,
`HTTP_PROXY`, or their lowercase spellings. For an HTTP/HTTPS CONNECT proxy
(not SOCKS) `ureq` does not resolve the target: `run.rs` passes
`agent.resolver.empty()` for the target and `connect.rs` sends the target
hostname to the proxy. So with any of those variables set and the preview host
not matching `NO_PROXY`, `PublicAddressResolver` is never asked about the
preview host, and a hostile or compromised Apple Music reply whose
`attributes.previews[].url` names an internal hostname (`metadata.google.internal`,
`ip6-localhost`, or an attacker-controlled name resolving internally) is fetched
by the proxy instead of being refused. The result is blind SSRF (GET only, no
redirects) against hosts the proxy can reach.

Source: the `attributes.previews[].url` string in the Apple Music REST response
(`src/apple_music/rest.rs`, `Resource::preview_url`).

Path: `Resource::preview_url` -> `Song.preview_url` -> `ui/mod.rs`
`TrackSelected` -> `AppleMusicService::play_track` -> `ensure_preview_url_is_valid`
-> `preview_url_problem` (host-text only, so a non-literal name passes) ->
`audio.play` -> worker `download_and_decode` -> `preview_agent()` ->
`agent.get(url).call()` (`src/audio.rs`). `config_with_timeout` (`src/http.rs`)
-> `ureq::Agent::config_builder()` -> `ureq` `Config::default()` sets
`proxy: Proxy::try_from_env()`.

How to reproduce:
- Code path: `src/http.rs` (`config_with_timeout`) -> `ureq::Agent::config_builder()`
  -> `ureq` `Config::default()` (`proxy: Proxy::try_from_env()`). With a proxy
  configured, `ureq` `run.rs` takes the `agent.resolver.empty()` branch for the
  target, and `unversioned/transport/connect.rs` resolves only the proxy before
  sending the target hostname to it.
- Manual: run with `HTTPS_PROXY=http://127.0.0.1:<port>` and a proxy listening
  there; have the REST stub (or a MITM) return
  `attributes.previews[0].url = "https://internal.example/preview.m4a"`. The
  proxy receives `CONNECT internal.example:443`, and `PublicAddressResolver` is
  never consulted. Without the proxy variable the same URL is refused with
  `HostNotFound` (the existing
  `audio::tests::the_preview_agent_refuses_a_hostname_that_resolves_to_loopback`
  covers the direct path).

Suspected cause: the guard is attached to `ureq`'s resolver, which only sees the
target on a direct connection (or a SOCKS proxy, where `resolve_target()` is
true). An HTTP/HTTPS proxy resolves the target itself, so a resolver-level guard
cannot hold under it.

Fix: the production preview agent is built on a configuration with `proxy(None)`
(`preview_agent_with_timeout`, `src/audio.rs`), so `ureq` always resolves the
target locally and `PublicAddressResolver` always sees it; an environment proxy
no longer routes the preview fetch. `src/http.rs` grew
`config_builder_with_timeout`, so the guarded agent shares the REST agent's
global timeout, zero-redirect, and status-as-error choices while overriding the
proxy. The REST agent keeps `Proxy::try_from_env()`, so library browsing still
honors a proxy; only preview playback goes direct. This closes the guard bypass
completely rather than pre-resolving the target locally, which would leave the
proxy free to resolve it differently (DNS rebinding).

Verification: `make check` green, including the new
`audio::tests::the_preview_agent_ignores_a_configured_proxy`, which spawns a
child test process with `HTTPS_PROXY`/`ALL_PROXY` set; the child asserts the
REST agent's config sees the proxy while the preview agent's config has none.
The pre-fix code fails that child assertion (`preview_agent` inherited the
environment proxy).

**Validation gap:** no-fake — the suite had no proxy-configured environment, so confirming the bypass needed a child-process harness (a shim) that sets `HTTPS_PROXY`/`ALL_PROXY` and reads the built agent's config.

### The preview-URL guard never resolves the host, so a hostname that resolves to an internal address bypasses the SSRF check (found by security 2026-10-09, fixed 2026-10-09)

Symptom: `preview_url_problem` (`src/apple_music.rs`) rejected internal
*address literals* and the legacy numeric IPv4 spellings, but it only inspected
the URL's host text — it never resolved the name, so any non-literal hostname
passed. A hostile or compromised Apple Music API reply whose
`attributes.previews[].url` named a hostname that resolves to an internal
address (a cloud metadata name such as `metadata.google.internal`, an
`/etc/hosts` alias such as `ip6-localhost` -> `::1`, or an attacker-controlled
name whose DNS answers `127.0.0.1`) was accepted and fetched by the audio
worker.

Source: the `attributes.previews[].url` string in the Apple Music REST response
(`src/apple_music/rest.rs`, `Resource::preview_url`).

Path: `Resource::preview_url` -> `Song.preview_url` -> `ui/mod.rs`
`TrackSelected` -> `AppleMusicService::play_track` -> `ensure_preview_url_is_valid`
-> `preview_url_problem` (one-time host-text check) -> `audio.play` -> worker
`download_and_decode` -> `agent.get(url).call()` (`src/audio.rs`), which
resolved the name and connected.

Fix: the production preview agent now resolves through `PublicAddressResolver`
(`src/audio.rs`), a `ureq::unversioned::resolver::Resolver` that wraps
`DefaultResolver` and returns `ureq::Error::HostNotFound` when any address the
name resolves to is internal, using `ip_is_internal` shared out of
`apple_music`. The connector therefore connects only to an address the guard
approved, so on the direct path (no proxy configured, the app's default) both
the static internally-resolving name and the rebinding variant are refused
before a connection. The REST agent and the test agents
keep the default resolver, so their deliberate loopback fetches are unaffected.
`src/http.rs` grew `config_with_timeout` so the guarded agent shares the same
transport config as `agent_with_timeout`.

Verification: `make check` green, including the new
`audio::tests::the_preview_agent_refuses_a_hostname_that_resolves_to_loopback`,
which asserts the guarded agent reports `HostNotFound` for
`http://localhost:<port>/preview.m4a` while the unguarded agent reaches the
connect stage — so the refusal comes from the resolver, not from `localhost`
failing to resolve.

### A failed preview start leaves shared state claiming playback (found by improve 2026-10-09, fixed 2026-10-09)

Symptom: `AppleMusicService::play_track` commits the shared-state transition
(`current_track` and `is_playing = true`) before it hands the preview URL to
the injected `audio::AudioOutput`. When the backend rejects the request the
error propagates, but `AppState::is_playing` stays `true`, so the Now Playing
bar and the Play/Pause button report playback that never started. In
production `RodioOutput::play` only sends a worker command, so the window is
narrow, but the seam is public and a real backend can report a rejection.

How to reproduce: play a track with a preview URL through a failing
`AudioOutput` (`test_support::FailingAudio`); the returned error is "the audio
device is gone" while `AppState::is_playing` is still `true`.

Fix: on an audio failure, re-lock the shared state and clear `is_playing`
(leaving `current_track` set, as `stop` does) before returning the error. The
rollback re-checks the play's `is_current` guard under the lock, so a play a
newer one has superseded leaves the newer play's flag alone. `play_track`'s
`is_current` parameter is now `Fn` rather than `FnOnce` so it can be consulted
at both points.

### A browse reply is stored after a newer request was issued, so a navigation shows the previous level's rows (found by robustness 2026-10-08, fixed 2026-10-08)

Symptom: `loading::fetch_into` checks `RequestGeneration::is_current()` inside
the `Task::perform` completion closure, which iced runs on its executor thread,
and then returns the `*Loaded`/`*LoadFailed` message. The message carries no
generation, and `update` runs on the UI thread. If the user presses an artist
row (or the Retry button) after that check but before `update` processes the
reply, `update` first runs the navigation arm — `albums.clear()` then
`albums.begin_fetch()`, which bumps the generation and shows "Loading…" — and
then runs the stale `Message::AlbumsLoaded`, whose arm calls
`player.albums.store(albums)` with the *previous* artist's albums. The panel
shows the wrong artist's albums (and a press on one fetches that album's
songs, not the selected artist's) until the newer fetch lands or its 30s
timeout expires. The same window affects `ArtistsLoaded`/`SongsLoaded` and the
three `*LoadFailed` arms, which store a stale error over a newer in-flight
fetch.

How to reproduce:
- Code path: the completion closure's `generation.is_current()` check is in
  `fetch_into` (`src/ui/loading.rs:247`); the `loaded`/`failed` closures build
  the messages there. The six variants (`src/ui/mod.rs:103-112`) carry no
  generation, and their `update` arms (`src/ui/mod.rs:538-560`) call
  `store`/`fail` unconditionally. The navigation and Retry arms call `clear()`
  then `begin_fetch()` (`src/ui/mod.rs:470`, `:496`, `:526`), bumping the
  counter after a reply may already have passed its `is_current` check.
- Deterministic test: drive a `fetch_into` task to completion to obtain its
  `ArtistsLoaded` message; then call `update` with `Message::LoadArtists`
  (which clears the list and issues a newer generation); then call `update`
  with the saved message. The stale message repopulates the list and clears
  `loading`; the fixed code must reject it.

Suspected cause: the generation guard is evaluated at reply time on the
executor thread, not at store time on the UI thread, and the reply does not
carry its generation, so the check cannot be re-evaluated once the message is
dispatched.

**Fix:** `fetch_into` now wraps each `*Loaded`/`*LoadFailed` reply in a new
`Message::BrowseReply { issued, reply }` that carries the producing
`RequestGeneration`'s `issued` value, and `BrowseList::is_current(issued)`
re-checks that stamp against the target list on the UI thread. The new
`BrowseReply` arm in `update` dispatches the inner message only when the stamp
is still current and otherwise returns `Task::none()`, so a reply that a
navigation or Retry superseded after the executor-thread check is dropped
instead of overwriting the newer list (or its error). Wrapping the existing
replies avoided changing the six `*Loaded`/`*LoadFailed` variants and their
construction sites.

**Validation gap:** unclear-invariant — the existing stale-reply tests exercised only the executor-thread check, so the store-time invariant had to be reconstructed before the UI-thread window could be pinned (closest fit).

### The boot-time artists fetch races the async sign-in, so a signed-in user sees the sample library (found by robustness 2026-10-08, fixed 2026-10-08)

Symptom: with `APPLE_MUSIC_DEVELOPER_TOKEN` set, `init_service` starts the
MusicKit sign-in on a background thread and returns immediately, so the UI's
boot task fetches favorite artists while `AppleMusicService::session()` is
still `None`. The Artists view is populated from `sample_library()`. When the
sign-in later stores the session, nothing re-issues the fetch, so the Artists
view keeps showing the sample artists for the rest of the process. The sample
fetch succeeded, so `can_retry_artists` is false and the Retry button never
appears; the sample artist ids do not exist in the signed-in library, so
drilling into them yields empty or failed album fetches. A completed sign-in,
a failed sign-in, and the unset-token fallback are indistinguishable in the
UI.

How to reproduce:
- Run the app with a valid `APPLE_MUSIC_DEVELOPER_TOKEN` and complete the
  browser sign-in. The Artists list still shows `sample_library()`'s artists
  and no Retry button appears.
- Code path: `init_service` (`src/apple_music.rs:94`) spawns
  `sign_in_service.sign_in(...)` on a `std::thread` and returns the service;
  `boot` (`src/ui/mod.rs:256`) schedules `Message::LoadArtists` immediately
  (`src/ui/mod.rs:263`); `browse` (`src/apple_music.rs:339`) answers from
  `sample()` when `self.session()` is `None` (`src/apple_music.rs:346`);
  `authenticate_with` (`src/apple_music.rs:183`) stores the session under the
  mutex with no notification. `Message::LoadArtists` is scheduled only by
  `boot` (`src/ui/mod.rs:521`) and the Retry button (`src/ui/views.rs:343`),
  which is gated on a failed fetch.

Suspected cause: the service stores the session asynchronously but exposes no
completion signal, so the UI cannot learn that the external sign-in finished
and re-fetch. A fix needs a session-ready notification (a `Notify`/`watch` on
the service) plus a UI arm that re-issues `LoadArtists` on it — a change to
the service API, `boot`, and the `Message` set, larger than one robustness
tick. The same notification would let the UI distinguish the sample fallback
from the signed-in library.

**Fix:** `AppleMusicService` now holds a `tokio::sync::Notify` (`session_ready`)
that `authenticate_with` fires after it stores a session, and exposes
`wait_for_session`, which resolves once a session is stored (immediately when
one is already there). `boot` adds `Task::perform(service.wait_for_session(),
|()| Message::LoadArtists)`, so the artists fetch runs again when the background
sign-in completes and replaces the sample list with the signed-in library. The
signal only re-issues the fetch; it does not yet make the sample fallback and
the signed-in library visually distinguishable.

**Validation gap:** real-run-needed — the user-visible symptom (a signed-in
user still seeing the sample artists) has no offline reproduction, so
confirming it required running the app with a valid developer token and
completing the browser sign-in; the regression tests stand in a session through
the injectable sign-in seam instead.

### The sign-in nonce travels in the browser opener's command line, so another local user can read it and fetch the page's developer token (found by security 2026-10-08, fixed 2026-10-08)

Symptom: the sign-in server's only authenticator is the per-flow `state`
nonce, and that nonce is delivered to the browser inside the URL passed to the
opener. `authorize_with_bounds` builds `let url =
format!("http://127.0.0.1:{port}/?state={nonce}")` (`src/music_kit_auth.rs:175`)
and hands it to `open_in_browser` (`:234`), which spawns `xdg-open` (or `open`,
or `cmd /C start`) with the URL as a command-line argument (`:240`). Process
arguments are world-readable on Linux: `/proc/<pid>/cmdline` is mode
`-r--r--r--` (verified here by reading root's `/proc/1/cmdline`) and this host
mounts `/proc` without `hidepid` (no `hidepid` option in `/proc/mounts`). While
the opener (or a freshly launched browser) is alive, any other local account can
read the nonce out of its command line. The page route in `serve_connection`
(`:309`-`:338`) checks only the `Host` header and the nonce, then serves
`render_auth_page`, which embeds the owner-side developer token; the same nonce
also lets the attacker POST a forged callback to `/token`. The module's stated
guarantee that "another local client ... does not know the nonce" therefore
holds only against a client that cannot read `/proc`, not against another user
on the same multi-user host. (The prior security note called the reader
"same-user"; `/proc/<pid>/cmdline` is world-readable, so the reader need not
share the UID.)

How to reproduce:
- On a host without `hidepid`, with `APPLE_MUSIC_DEVELOPER_TOKEN` set, start the
  app and let it open the sign-in page.
- From another local account, read the opener's or browser's command line, e.g.
  `tr '\0' ' ' < /proc/<pid>/cmdline`; it carries
  `http://127.0.0.1:<port>/?state=<nonce>`.
- Fetch the page with that state: `curl 'http://127.0.0.1:<port>/?state=<nonce>'`.
  The returned HTML contains `var developerToken = "..."` with the owner's
  developer token.
- Or POST `state=<nonce>&userToken=<any JWT-shaped value>` to `/token`; the flow
  stores the attacker's user token as the session.

Suspected cause: the nonce is the sole authenticator for both the page and the
callback route, yet it reaches the browser through a world-readable channel
(the opener's argv). The `Host` check does not constrain which local user
connects, and the server has no peer-credential check. A TCP loopback listener
cannot cheaply distinguish the browser's connection from another user's in std
Rust, so the robust fix is to serve the flow over a Unix-domain socket inside a
mode-0700 directory and verify the connecting process's UID (`SO_PEERCRED` on
Linux, `getpeereid` on the BSDs), or otherwise keep the nonce out of every
world-readable channel. Both are larger than one security tick.

**Fix:** `authorize_with_bounds` now writes the sign-in URL into a fresh
owner-only temp directory (`BootstrapPage`: mode-0700 directory, mode-0600
page) and hands the opener only that file's path, so the URL — and with it the
`state` nonce — is not passed as a command-line argument to the opener or the
browser it launches. The page's `<meta refresh>` sends the browser to the
loopback URL, and the file and directory are removed when the flow returns.
This keeps the nonce out of the world-readable channel the report named; it
does not add a peer-credential check, so the loopback server still cannot tell
the browser from another local client that has somehow learned the nonce.

**Validation gap:** real-run-needed — the leak lived in a spawned process's
command line, which the in-process fake-opener test seam did not observe, so the
security role read `/proc/<pid>/cmdline` on a real host to confirm it.

### Transport buttons resize to their label text, so pressing Play/Pause reflows the whole control row (found by qa 2026-10-07, fixed 2026-10-07)

Symptom: the Play/Pause, Repeat, and EQ on/off buttons size to their text
(`labeled_button` builds `Button::new(Text::new(label))` with no width), so a
label change resizes its button and shifts everything after it. Pressing Play
swaps "Play" for the wider "Pause": the button grows 15px and Stop, Previous,
Next, Repeat, and the volume slider all jump 14-15px right. Pressing it again
swaps back and the row returns to its rest layout exactly. Repeat ("Repeat:
Off" ↔ "Repeat: On") and EQ ("EQ: Off" ↔ "EQ: On") change their labels too,
but each moves its button only ~1px, so Play/Pause is the visible case.

How to reproduce (Xwayland, `DISPLAY=:1`, `WAYLAND_DISPLAY` unset; the window
is 1024x768 at root (1408, 683); the transport row's rest baseline is window
y=45, i.e. root y=728):
- Build and run the binary, capture the window with
  `xwd -display :1 -id <wid> -out w.xwd && convert w.xwd w.png`, then click the
  Play button (root ~1432,728) and capture again.
- Rest state, button face x-ranges at y=45: Play 0..49, Stop 71..124,
  Previous 145..228, Next 250..303, Repeat 325..428, volume slider groove
  starts at 496.
- After the Play click (label "Pause"): Play/Pause 0..64, Stop 85..138,
  Previous 159..243, Next 264..319, Repeat 340..443, slider groove starts at
  510.
- Clicking Play/Pause again restores the rest-state x-ranges (transport-row
  pixel diff 0).

Suspected cause: `labeled_button` (`src/ui/views.rs`) gives every text-labelled
chrome button no explicit width, so iced sizes it to its label;
`view_transport_controls` and `view_equalizer` place those buttons in a `Row`,
so one label's width change reflows the row. A fixed-width transport/EQ button
(or a fixed-width icon) would keep the row stable, as a pixel-perfect Winamp
transport expects.

Fixed by pinning each transport button to the fixed face width of its widest
label (`transport_buttons` + `fixed_width_button` in `src/ui/views.rs`):
Play/Pause is 65px and Repeat is 104px in both states, so swapping a label
leaves the button's footprint, and the row after it, in place. The EQ on/off
button is left text-sized — it sits alone in a column, so its ~1px label change
moves nothing after it. The regression test
`transport_buttons_keep_a_fixed_width_across_label_changes` pins that every
transport button requests a fixed width and that the widths are equal across
play and repeat states.

**Validation gap:** none — at fix time the reflow was only observable by running
the GUI and diffing screenshots; the shared `src/ui/layout_capture.rs` harness now
lays the root `view` out in both playback states and
`transport_row_does_not_reflow_when_the_play_label_changes` asserts the Stop and Repeat labels
keep their absolute x.

### Main's test target stopped compiling after perf changed `TrackSelected` to a struct variant (found 2026-10-06, fixed 2026-10-06)

Found by perf 2026-10-06.

Perf #4 (`65cb262`) changed `Message::TrackSelected` from a tuple variant
carrying a `String` id to a struct variant carrying `{ epoch, index }`, and
updated most of the suite — but left three tuple-form calls in
`track_selected_ignores_an_id_no_longer_in_the_songs_buffer` in
`src/ui/tests.rs`. The test target then failed to compile with three
`E0533: expected value, found struct variant` errors, so `cargo clippy
--all-targets` and `make check` failed on main even though that commit's
VERIFIED line claimed `make check` exit 0.

Reproduce: run `make check` on `65cb262`; the clippy stage fails to build the
test target with the three errors above, before any test runs.

Fixed by rewriting that test for the index-carrying message:
`track_selected_with_an_out_of_range_index_leaves_known_titles_unchanged`
loads `stepping_songs`, plays index 0, then sends an in-epoch index past the
list's end and asserts `known_titles` still holds exactly the played title.
The stale-epoch case is covered by
`selection_messages_with_a_stale_epoch_or_index_do_nothing`, added by the same
perf #4 commit.

### Organize's ui-test-suite extraction burned 5 ticks / 0.6 h on a disproven "byte-identical" VERIFIED claim before it landed (found by telemetry 2026-10-06, fixed 2026-10-06)

Found by telemetry 2026-10-06; fixed by the bugfix loop 2026-10-06.

The day's top loss cause: 5 ticks, 0.6 h · $0.04 of review-rejected authoring
on one organize task — moving ui's embedded 730-line test suite out of
`src/ui/mod.rs` into `src/ui/tests.rs` — with no landed result. The rejected
authoring commit `51e87bc` (unmerged; not on main) claimed in VERIFIED that
`cargo fmt --check` was clean on both ui files and that the extracted
`tests.rs` was byte-identical to the removed module; the reviewer disproved
that — `tests.rs` was not byte-identical, three rustfmt-required re-wraps,
+181 chars — and `make check` (which runs `cargo fmt --check`) would have
shown them immediately. The same cluster also drew two other rejections (a
duplicate `#[cfg(test)] mod tests` block in `src/ui/views.rs` and a branch
based on stale main) before the task was abandoned, unlanded.

Fix: the extraction now lands on this tree. The 764-line suite lives in
`src/ui/tests.rs` (a child module of `crate::ui`), declared from
`src/ui/mod.rs` by `#[cfg(test)] mod tests;`, and `src/ui/mod.rs` is back to
373 lines of app code. `make check` is green: `cargo fmt --check` clean,
`cargo clippy --all-targets -- -D warnings` clean, and the full test suite
passes with the moved tests running under `ui::tests`.

**Validation gap:** none — `make check` (fmt --check, clippy, and the test
suite) confirmed the extraction end to end; nothing was missing.

### Now Playing bar falls back to the raw track id after browsing to a different album (fixed 2026-10-06)

Found by bugfix 2026-10-06.

The 2026-10-05 fix resolves the Now Playing bar's label against the
currently-browsed album's songs (`player.songs`), and that buffer is replaced
every time `SongsLoaded` lands. So play song-1 from "First Record" (album-1),
then browse away to "Second Record" (album-2): `player.songs` is now album-2's
list, song-1 is no longer "known", and the bar — which is meant to name the
song for the user — falls back to the raw internal id "song-1".

Fixed by resolving the bar's label through a `known_tracks` id→track index
instead of the replaceable `songs` buffer: `view` calls
`WinampPlayer::now_playing_label`, which looks the current track up in
`known_tracks`, and the `TrackSelected` arm records the played song's
id→track pair there before scheduling the play (the `SongsLoaded` arm only
stores into `player.songs`). Because the index is written when a track is
played, its entry survives a later browse to a different album (which
replaces `songs`), and the browse-away case names the playing track. The
regression test (`now_playing_label_keeps_the_track_name_after_browsing_to_another_album`)
asserts the bar's label through the same `WinampPlayer::now_playing_label`
path that `view` renders, after playing a song and browsing to another album —
it fails with the raw id both when `known_tracks` is not populated and when
the resolution is reverted to `songs`. `cargo build`, `cargo test`, and
`cargo fmt --check` all pass. A later same-day perf change moved the index
population from every loaded album to each played track, so the index stays
proportional to songs played rather than every album browsed.

**Validation gap:** none — the browse-away regression is covered by
`now_playing_label_keeps_the_track_name_after_browsing_to_another_album`,
which asserts the same `WinampPlayer::now_playing_label` path that `view`
renders.

### Browse view can only move forward — no way back from Albums/Songs, a dead end (fixed 2026-10-06)

Found by bugfix 2026-10-06.

The browse hierarchy is a one-way corridor: `Message::ArtistSelected` moves the
view Artists → Albums and `Message::AlbumSelected` moves Albums → Songs, but
no message ever steps the other way, so once you leave the artist list you
cannot return. With the sample data the sharpest case is clicking "Mono Tones"
(artist-3, which has no albums): you land on an empty Albums screen with no
escape short of restarting the app. Every browsing session past the first
click-through hits the dead end.

Fixed by adding `Message::Back`, handled in the update loop by stepping
`current_view` up one level (Songs → Albums → Artists, a no-op at Artists), and
a Back button in `src/ui/views.rs` (`view_back_button`, shown only below the
artist list via the `can_go_back` predicate). The three update arms and the
visibility predicate are unit-tested; `cargo build`, `cargo test`, and
`cargo fmt --check` all pass.

**Validation gap:** unclear-invariant — nothing specified that the browse
hierarchy must be navigable back to a higher level, so the bidirectional-browse
contract had to be reconstructed before the dead end could be confirmed.

### Now Playing bar shows the track id instead of the song title (fixed 2026-10-05)

Found by bugfix 2026-10-05.

Playing a song sets `state.current_track` to the track **id** (`"song-1"`), and
`WinampPlayer::view` rendered that raw id directly
(`state.current_track.clone().unwrap_or_else(|| "Nothing".to_string())`), so
clicking "Opening" in the Songs view made the Now Playing bar read
"Now Playing: song-1". The id is an internal key; the bar is meant to name the
song for the user.

Fixed by resolving `current_track` in a pure `now_playing_label` helper that
`view` calls — originally against the loaded `player.songs`, since 2026-10-06
against the player's accumulated id→track `known_tracks` index: a known id
maps to the song's title, an id not in the index falls back to the id itself,
and no current track yields "Nothing". The helper and its four cases (no
current track, known track, unknown id, no songs loaded) are unit-tested in
`src/ui/views.rs` (the helper, its tests, and the Now Playing bar and
transport row construction moved there from `src/ui/mod.rs` on 2026-10-06);
`cargo build`, `cargo test`, and `cargo fmt --check` all pass.

**Validation gap:** unclear-invariant — the Now Playing bar's contract (show a
human-readable song title, not the internal id) was never specified or tested,
so that invariant had to be reconstructed before the fix.

### Crate does not compile — `cargo check` fails with 5 errors (4 root causes); no test can run (fixed 2026-10-04)

Fixed by the iced 0.14 port (PLANS.md "Make the app build on iced 0.14 and
render a browsable sample library", done 2026-10-04). The four root causes:
1. `Artist`/`Album`/`Song` types now live in `src/library.rs`, and the
   `get_favorite_artists` / `get_albums_by_artist` / `get_songs_from_album`
   methods exist on `AppleMusicService` in `src/apple_music.rs`, backed by
   an in-memory sample library.
2. The UI was ported from the pre-0.14 `Application` trait to the
   `iced::application(boot, update, view)` builder with a synchronous
   `update` returning `Task`; `iced_native` was dropped from Cargo.toml.
3. `#[tokio::main]` was removed: `main` is a plain synchronous
   `fn main() -> iced::Result`, so tokio's `rt` feature is not needed at
   runtime (it is enabled only for the `#[tokio::test]` suite); the `macros`
   feature is still a runtime need, for `ui::loading`'s `tokio::select!`.
4. `apple_music::init_service` is a module-level free function again, so the
   call in `main.rs` resolves.

`cargo build`, `cargo test` (the new sample-library tests included), and
`cargo fmt --check` all pass.

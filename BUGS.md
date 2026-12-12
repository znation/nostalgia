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

### `settings::cache::tests::a_write_racing_another_cache_keeps_both_levels` can fail under full-suite load when the racing writer's cache-lock wait expires (found by the ci role 2026-12-12)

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

### The OPTIONS menu is clipped to the unshaded content height, losing its last three rows on first launch and ten after the equalizer is hidden (found by the qa role 2026-12-12)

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

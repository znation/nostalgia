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

### First launch's Artists view clips two artist rows, the list footer, and the docked library's transport strip below the 1024×768 window (found by the qa role 2026-12-11)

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

## Fixed

# Bugs

Known bugs, found by any loop or the review gate. Each bug: symptom, how to
reproduce, suspected cause. Move fixed bugs to Fixed.

Each fix records its **Validation gap** in its Fixed entry. When that gap is
`unclear-invariant`, the reconstructed guarantee belongs in `docs/invariants.md`
(see its "How to use" note) as a named section with its enforcing code and tests,
not only in the Fixed entry.

## Open

Entries below come from a reference-comparison pass (2026-10-29) that captured the
running app under X11/Xwayland at 1:1 scale (`WINIT_X11_SCALE_FACTOR=1`, so the
default 1024×768 window's pixels are logical pixels) and sampled it against the
ground-truth captures in `winamp-screenshots/`. Each entry names the app pixel, the
reference file and pixel, and the measured values on both sides. Reference sample
coordinates in `winamp-screenshots/winamp-2.x-stack.png` are relative to that file:
its main window occupies y 0..115, the equalizer y 116..231, and the playlist
y 232..347.

### The README says the `O` and `I` letters are decorative, but clicking them opens the Options menu and File info (found by the qa role 2026-12-04)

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

**Fix belongs to the readme role** (QA writes no docs): re-sync README.md:76 to say what the
letters do, and re-check README.md:147 and :109 against the same paragraph family in
`docs/usage.md`.

**Validation gap:** real-run-needed — nothing offline compares README's prose with the running
app's pixels; confirming it meant launching the app under X11, clicking each letter, and diffing
screenshots by hand.

## Fixed

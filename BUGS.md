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

### The Shuffle button's label is wider than its chrome, so its final letter draws outside the button at 1:1 (found by the qa role 2026-12-05)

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

**Fix belongs to the bugfix role** (QA writes no source). Widening `SHUFFLE_WIDTH` until all seven
letters land on the face — the overrunning ink (x 420) ends 6 px past the button's own right edge
(x 414), so a few pixels' slack is the size of the change — must also update that pin's `92.0`
literal and `docs/invariants.md:1030` ("pinned to 44 and 92 px"), and per the project's reference
rule the change names the capture it was compared against (`docs/screenshots/player.png`,
`winamp-screenshots/winamp-2.05-main.jpg`).

## Fixed

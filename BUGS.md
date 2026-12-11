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

### Settings file: a malformed duplicate keeps the earlier value while stderr says it keeps its default (found by the qa role 2026-12-11)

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

## Fixed

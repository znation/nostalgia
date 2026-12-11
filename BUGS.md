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

### A device pick that times out is shown as refused and left unsaved although the worker may switch later (found by the bugfix role 2026-12-11)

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

## Fixed

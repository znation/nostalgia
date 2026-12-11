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

### A refused output-device pick is saved and shown as selected although the worker kept the old device (found by the bugfix role 2026-12-11)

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

## Fixed

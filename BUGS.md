# Bugs

Known bugs, found by any loop or the review gate. Each bug: symptom, how to
reproduce, suspected cause. Move fixed bugs to Fixed.

Each fix records its **Validation gap** in its Fixed entry. When that gap is
`unclear-invariant`, the reconstructed guarantee belongs in `docs/invariants.md`
(see its "How to use" note) as a named section with its enforcing code and tests,
not only in the Fixed entry.

## Open

### A legacy group-writable settings directory lets a planted settings.ini symlink publish the token into a readable file (found by the security role 2026-12-11)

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

The reference-comparison pass of 2026-10-29 captured the running app under
X11/Xwayland at 1:1 scale (`WINIT_X11_SCALE_FACTOR=1`, so the default 1024×768
window's pixels are logical pixels) and sampled it against the ground-truth
captures in `winamp-screenshots/`. Its entries name the app pixel, the reference
file and pixel, and the measured values on both sides; reference sample coordinates
in `winamp-screenshots/winamp-2.x-stack.png` are relative to that file: its main
window occupies y 0..115, the equalizer y 116..231, and the playlist y 232..347.
All eight entries from that pass are in Fixed, so this preamble describes no entry
now open here.

## Fixed

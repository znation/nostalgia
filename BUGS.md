# Bugs

Known bugs, found by any loop or the review gate. Each bug: symptom, how to
reproduce, suspected cause. Move fixed bugs to Fixed.

Each fix records its **Validation gap** in its Fixed entry. When that gap is
`unclear-invariant`, the reconstructed guarantee belongs in `docs/invariants.md`
(see its "How to use" note) as a named section with its enforcing code and tests,
not only in the Fixed entry.

## Open

### A legacy group-writable settings directory also lets a planted browse-cache.json symlink overwrite a user file (found by the bugfix role 2026-12-11)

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

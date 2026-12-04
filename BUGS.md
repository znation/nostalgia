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

### The README still says there are no CLI flags, but `--version` and `--help` work (found by the qa role 2026-12-04)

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

## Fixed

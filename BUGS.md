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

### Seven doc comments start mid-sentence after the browse-handler split (found by the steward role 2026-12-04)

**Symptom.** Seven `///` doc blocks in the browse handlers begin mid-sentence: their
first line was dropped, so the sentence that names the handler is gone and the rest
reads as a fragment. The class left no failing trace when it first appeared — the
balance-drag entry fixed 2026-10-26 records the same gap, "no check reads private
doc prose" — and `make check` still passes with these seven in place.

**Where.** As of this writing, from the top of each block:

| File:line of the first `///` | First line now begins |
| --- | --- |
| `src/ui/handlers/browse.rs:22` (`switch_view`) | "active search behind, and closes Jump to File." |
| `src/ui/handlers/browse/selection.rs:23` (`fetch_context`) | "human-readable name, and the id the request used." |
| `src/ui/handlers/browse/lists.rs:24` (`back`) | "ways — `ArtistSelected`, `AlbumSelected`…" |
| `src/ui/handlers/browse/lists.rs:240` (`reload_library`) | "it under the Artists view." |
| `src/ui/handlers/browse/lists.rs:251` (`restore_view`) | "handler, or nothing for Artists…" |
| `src/ui/handlers/browse/lists.rs:266` (`session_ready`) | "list showing now, so both replace…" |
| `src/ui/handlers/browse/ordering.rs:18` (`sort_browse`) | "list alphabetically by each row's rendered text…" |

**Reproduce.** This scans every `///` block in `src` and prints each one whose first
line starts with a lowercase letter; it prints exactly the seven lines above and
nothing else tree-wide:

```sh
awk '
/^[[:space:]]*\/\/\/[^/]/ {
  if (!indoc) { b=$0; sub(/^[[:space:]]*\/\/\/[[:space:]]*/,"",b);
    if (substr(b,1,1) ~ /[a-z]/) print FILENAME":"FNR": "substr(b,1,40) }
}
/^[[:space:]]*\/\// { indoc = ($0 ~ /\/\//); next }
{ indoc=0 }
' $(find src -name '*.rs')
```

**Cause.** `adfc5b8fd` (2026-10-29, "organize: Split `ui/handlers/browse.rs` into
`selection`, `lists`, and `ordering` submodules") rewrote each moved item's doc
block one line shorter. The parent file carries the missing first line at lines 27,
37, 329, 546, 666, 686 and 702 of
`git show adfc5b8fd^:src/ui/handlers/browse.rs` — for `switch_view`, "`/// Switches
the browse view from a navigation action: shows \`view\`, leaves any\``" sits above
the line that block now starts with. `git show adfc5b8fd` drops those seven first
lines and adds no replacement, so one commit is responsible for all seven.

**Fix.** Restore each first line from the parent blob cited above (every one is
still recoverable from git) so each block reads as a sentence again. This is prose
only: no behavior changes, and no test can cover it — the class has been fixed once
before (a truncated `set_balance` doc comment, fixed 2026-10-26) and the plan role
already ruled an automatable prose checker dishonest, so the check is the one-liner
in Reproduce, worth running after any module split.

## Fixed

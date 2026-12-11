# Plans

## Planned

### Playlist editor as an independent window (planned 2026-12-04 by the plan role)

**Needs review 2026-12-11 by feature: too large for one run**

**Why:** Winamp 2.x's playlist editor is its own window (the
`winamp-2.x-stack.png` capture's bottom 116 rows); Nostalgia docks the library
panel inside the single main window, so `PL` trades main-window height instead
of opening the second surface the reference shows. iced 0.14 supports this:
`window::open(settings) -> (Id, Task<Id>)`, `close`, `resize`, and the
`open_events`/`close_events`/`resize_events`/`close_requests` subscriptions
(`iced_runtime-0.14.0/src/window.rs:227-309`).

**Approach:** Part 1 (plumbing): carry a second `iced::window::Id` on
`WinampPlayer`, route `view` by window id (the Program builder's closures
already receive it — `iced_program-0.14.0/src/lib.rs:124`), and keep the main
window's tree as-is. Part 2 (surface): the playlist window draws the
`play1_list.bmp` chrome geometry from the base-skin capture — title band, the
browse list, the footer transport — and `PL` opens/closes it instead of
toggling the docked panel; the docked panel stays available while unopened.
Part 3 (persistence): `playlist_window=on|off` plus a position line restored
through the existing `launch_position` clamp.

**Files touched:** `src/ui/mod.rs`, `src/ui/player.rs`, `src/ui/screen/`,
`src/ui/views/` (playlist chrome), `src/ui/handlers/window.rs`, `src/settings*`,
tests, `docs/usage.md`.

**Acceptance:** Part 1: the update loop routes a message tagged to the second
id without touching main-window state; Part 2: `PL` publishes the open task and
the playlist window's tree contains the browse list and footer transport
(null-renderer test); Part 3: a saved `playlist_window=on` opens both windows
at boot; `make check` passes.

### Visualization window (planned 2026-12-04 by the plan role)

**Needs review 2026-12-11 by feature: too large for one run**

**Why:** Winamp 2.x runs its visualization in a separate window (fullscreen on
double-click); Nostalgia's only visualizer is the 15 px LCD strip, so the
analyzer can never be more than ten-ish rows tall. This plan builds directly on
the multi-window plumbing of the playlist-window plan.

**Approach:** Part 1: a third window id on `WinampPlayer`, opened from an
OPTIONS row `Visualization`, sized 480×270, drawing the fine analyzer (from the
analyzer plan) or the oscilloscope waveform (from that plan) scaled to the
field, driven by the same spectrum poll subscription. Part 2: double-click
toggles fullscreen through `iced::window::change_mode`
(`Fullscreen { transparent: false }`); Escape leaves it. Part 3: persist
`visualization_window=on|off`.

**Files touched:** `src/ui/mod.rs`, `src/ui/player.rs`, `src/ui/views/`
(visualization view), `src/ui/message.rs`, `src/settings*`, tests.

**Acceptance:** the OPTIONS row opens the window and its tree draws the
analyzer columns scaled to 480×270; a double press publishes the fullscreen
mode change; the spectrum poll runs only while the window is open;
`make check` passes.

### Skins: load a .wsz skin pack (planned 2026-12-04 by the plan role)

**Needs review 2026-12-11 by feature: too large for one run**

**Why:** skins are Winamp 2.x's defining feature and the one surface where
Nostalgia has nothing: every color and bevel is hardcoded in `src/ui/theme.rs`
and `src/ui/bevel.rs` for the base skin. A `.wsz` is a zip of 8bpp indexed
BMPs (`main.bmp`, `eq.bmp`, `play1_list.bmp`) with a fixed region table.

**Approach:** Part 1 (loader seam): a `src/skin.rs` module that opens a `.wsz`
(zip container — add the `zip` crate, the one new dependency; Winamp's BMPs
are uncompressed 8bpp indexed, so decode them in std) and exposes the named
regions (`c_main`, `c_titlebar`, `c_titleres`, `c_text1`–`c_text3`, `c_button`,
`c_led`, `c_led_bg`, `c_trackbar`, `c_slider`, `c_exbutton`, `c_shade`) as
pixel buffers; a malformed pack reports through the existing error-report
style. Part 2 (theme): map the regions into the `theme.rs`/`bevel.rs` builders
so panel faces, buttons, and text colors paint from the loaded skin, with the
base skin as the fallback when no pack is set. Part 3 (picker): a Preferences
row + settings `skin=<path>`, loaded at boot, one stderr line on failure.

**Files touched:** a new `src/skin.rs` (+ tests), `Cargo.toml`,
`src/ui/theme.rs`, `src/ui/bevel.rs`, `src/ui/views/`, `src/settings*`,
`docs/usage.md`.

**Acceptance:** a fixture `.wsz` (built in-test from raw BMP bytes) parses and
its `c_main` region colors a panel style; a corrupt zip falls back to the base
skin with the report line; the base-skin tests stay green with no `skin=` line;
`make check` passes.

## Done

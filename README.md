# nostalgia

A (very close if not pixel-perfect) clone of the classic Winamp UI, built in Rust, using Apple
Music as the music library.

## Initial prompt

<!-- tumwater:prompt:start -->
Nostalgia is a (very close if not pixel-perfect) clone of the classic Winamp UI, but built in Rust, and using Apple Music as the music library.

The UI to clone is the classic Winamp 2.x base skin. Reference screenshots of the real thing —
Winamp 0.2a through 2.95 — live in `winamp-screenshots/`, indexed with their sources in
`winamp-screenshots/README.md`. When a change touches anything visible (a window, panel, button,
readout, color, or layout), compare the result against the closest reference screenshot and match
it; name the screenshot you compared against in the change's summary. `docs/screenshots/` holds
Nostalgia's own captures, not the target.
<!-- tumwater:prompt:end -->

## Status

<!-- tumwater:status:start -->
A 0.1.0 iced (0.14) desktop clone of the Winamp 2.x UI: a themed player (Now Playing LCD with
spectrum, oscilloscope, or blank visualizer; transport with Repeat and Shuffle; volume and balance;
equalizer presets; Preferences for fade-out, title format, output device, and .wsz skin pack;
window-shade mode) and an artist → album → song browser with search, sorts, context menus, saved
playlists mirrored to Apple Music when signed in, per-song notes, Play URL with saved stream
bookmarks, and flat views, plus
separate playlist editor and visualization windows (the latter live, fullscreen-capable, and
resizable) that remember their open state, screen positions, and sizes. A settings file persists
those preferences plus equalizer presets, played-track resume, lists, sign-in, notes, and keys;
cached rows serve failed fetches marked stale, and Apple Music and preview playback sit behind
injectable seams with sample-library and silence fallbacks.
Open work lives in PLANS.md, BUGS.md, and QUESTIONS.md.
<!-- tumwater:status:end -->

## Screenshots

Design mockups of the look Nostalgia is aiming for, matched against the classic Winamp 2.x base
skin and shown with the built-in sample library. The running app builds the transport controls
(Repeat included), the equalizer panel (preset curves included), and window-shade mode.

![Main window, equalizer and library window docked together](docs/screenshots/hero.png)

Transport states — playing, paused, stopped, and Repeat on:

![Main window in playing, paused, stopped and repeat states](docs/screenshots/transport.png)

The playlist editor as a library browser, drilling from Artists to Albums to Songs:

![Library window showing artists, albums and songs](docs/screenshots/library.png)

The equalizer with presets, plus window-shade mode:

![Equalizer with flat and rock presets, and windows rolled up into shade mode](docs/screenshots/equalizer.png)

The player on its own: [docs/screenshots/player.png](docs/screenshots/player.png).

Everything above is Nostalgia's own output. The target it is measured against is a set of
reference captures of the real thing in
[winamp-screenshots/](winamp-screenshots/README.md) — classic Winamp from 0.2a through 2.95,
indexed by window and version with their sources:

![Classic Winamp 2.95 with its main window, equalizer and playlist](winamp-screenshots/winamp-2.95-stack.png)

![Classic Winamp 2.05 main window](winamp-screenshots/winamp-2.05-main.jpg)

The chrome's text renders in two embedded pixel faces: [Silkscreen](https://fonts.google.com/specimen/Silkscreen)
for the letterforms and [Tiny5](https://fonts.google.com/specimen/Tiny5) for
shape-glyph markers such as ▶ and II. Both are SIL Open Font License 1.1 (the
full record — sources, copyright and the vendored bytes — lives in
[assets/fonts/README.md](assets/fonts/README.md)).

When a change touches anything visible, compare it against the closest of those captures (the
windowshade strip, the docked stack, the equalizer states) before calling it done.

## Usage

Build and run with `cargo run`; the player opens an iced window with the Winamp 2.x-style Now
Playing bar, transport with Repeat and Shuffle, volume and balance, an equalizer panel, and the
artist → album → song library browser with search, saved playlists, and the flat All Songs, All
Albums, Genres, Years, Composers, Recently Added, and Recently Played views. Window-shade mode
rolls the whole thing down to the title bar plus a compact transport strip.

[docs/usage.md](docs/usage.md) is the full reference — what each part of the window does, every
keyboard and mouse binding, the transient panels (`Sort`, `Alt+3` File info, `Edit note`, `Ctrl+J`
Jump to time, `J` Jump to File, `Play URL`, `Bookmarks`, `Preferences`, `Save list`, `Rename list`,
`ADD TO LIST`, `Save preset`, `Rename preset`, `Delete preset`, the `M` About panel), the right-click context menu on
browse rows, the options menu, and how settings, Apple Music sign-in, and playback behave.

Two environment variables change how a launch behaves: `APPLE_MUSIC_DEVELOPER_TOKEN` starts the
browser-based MusicKit sign-in, after which browse and search read your Apple Music library and
play its previews (unset, the app falls back to the built-in sample library and silence);
`NOSTALGIA_SETTINGS_PATH` overrides the settings file path, which is otherwise
`$XDG_CONFIG_HOME/nostalgia/settings.ini` (or `$HOME/.config/nostalgia/settings.ini`); when none
of those three variables gives a usable path, nothing is saved for that run and one line on
stderr says so.

`nostalgia --version` (or `-V`) prints the version, `nostalgia --help` (or `-h`) prints the
flags and those two variables, `nostalgia --settings-path` prints the resolved settings
file location, `nostalgia --print-lists` prints the saved playlist names,
`nostalgia --print-list <name>` prints one saved list's song ids,
`nostalgia --print-list-remotes` prints the saved lists' Apple Music remote
playlist ids,
`nostalgia --print-resume-positions` prints the saved whole-second resume
positions,
`nostalgia --print-bookmarks` prints the saved bookmark URLs,
`nostalgia --print-recently-played` prints the saved Recently Played song ids,
`nostalgia --print-notes` prints the saved song notes,
`nostalgia --print-keys` prints the saved keyboard overrides,
`nostalgia --print-actions` prints the action names `--set-key` accepts,
`nostalgia --print-title-format` prints the saved title-format string,
`nostalgia --print-skin` prints the saved skin pack path,
`nostalgia --print-eq` prints the saved equalizer state,
`nostalgia --print-eq-presets` prints every equalizer preset name the player would
accept, `nostalgia --print-preset <name>` prints one saved preset's curve,
`nostalgia --print-views` prints every word `--view` accepts,
`nostalgia --print-sort-fields` prints the words `--sort`/`--sort-desc`
accept, `nostalgia --print-visualizers` prints the visualizer mode words
`--visualizer` accepts, `nostalgia --print-devices` prints the host's
output device names, `nostalgia --print-fade-out` prints the saved fade-out
length, `nostalgia --print-volume` prints the saved volume level,
`nostalgia --print-balance` prints the saved balance level,
`nostalgia --print-repeat` prints the saved repeat toggle,
`nostalgia --print-shuffle` prints the saved shuffle toggle,
`nostalgia --print-always-on-top` prints the state of the
`--always-on-top` toggle,
`nostalgia --print-manual-advance` prints the saved manual-advance
flag,
`nostalgia --print-visualization-window` prints the saved
visualization-window open flag,
`nostalgia --print-visualizer-mode` prints the saved visualizer mode,
`nostalgia --print-autoscroll` prints the saved autoscroll state,
`nostalgia --print-time-display` prints the saved time-display
mode, `nostalgia --print-shade` prints the saved shade state,
`nostalgia --print-playlist-window` prints the saved playlist-window
state, `nostalgia --print-playlist-window-shade` prints the saved
playlist-window shade state,
`nostalgia --print-playlist-window-size` prints the saved playlist-window size,
`nostalgia --print-visualization-window-size` prints the saved visualization-window size,
`nostalgia --print-eq-panel` prints the saved equalizer-panel visibility,
`nostalgia --print-library-panel` prints the saved library-panel visibility,
`nostalgia --print-library-view` prints the saved library view,
`nostalgia --print-current-track` prints the saved last-played track id,
`nostalgia --print-last-play-url` prints the saved last-played stream URL,
`nostalgia --print-window-position` prints the saved main-window position,
`nostalgia --print-playlist-window-position` prints the saved
playlist-window position,
`nostalgia --print-visualization-window-position` prints the saved
visualization-window position,
`nostalgia --print-signed-in` prints whether a MusicKit sign-in is saved,
and
`nostalgia --print-output-device` prints the saved output device name, each exiting without opening a
window. A running player can also
be driven from the command line: `--play`, `--pause`, `--stop`, `--next`, `--prev`,
`--next-album`, `--prev-album`, `--first-track`, `--last-track`, `--back-10`, `--forward-10`,
`--back`, `--reload-library`, `--clear-cache`, `--now-playing`,
`--shade`, `--unshade`, `--playlist-window`, `--playlist-window-shade`, `--playlist-window-unshade`,
`--visualization-window`, `--visualization-fullscreen`, `--visualization-windowed`, `--equalizer`, `--library`,
`--eq-processing`, `--eq-auto`, `--eq-bands <db>`, `--eq-preset <name>`, `--rename-preset <name>`, `--delete-preset <name>`,
`--eq-preamp <-12..12>`, `--eq-band <1-10> <db>`,
`--options`, `--sort-menu`, `--sort <field>`, `--sort-desc <field>`, `--save-list`, `--save-list-as <name>`, `--save-preset`, `--save-preset-as <name>`, `--file-info`, `--set-note <text>`, `--clear-note`, `--set-title-format <format>`, `--clear-title-format`, `--set-output-device <name>`, `--clear-output-device`, `--set-skin <path>`, `--clear-skin`, `--preferences`, `--sign-out`,
`--remove-selected`, `--play-album`, `--play-artist`, `--play-group`, `--play-next`, `--remove-all`, `--remove-duplicates`, `--crop`, `--reverse-browse`, `--randomize-browse`,
`--move-row-up`, `--move-row-down`, `--move-row-to-top`, `--move-row-to-bottom`,
`--move-list-up`, `--move-list-down`, `--move-list-to-top`, `--move-list-to-bottom`, `--delete-list`,
`--move-selection-up`, `--move-selection-down`, `--select-row <row>`,
`--open-selected`, `--open-browse-context`, `--dismiss`,
`--scroll-top`, `--scroll-bottom`, `--scroll-page-up`, `--scroll-page-down`,
`--view <name>`, `--jump-time`, `--jump-file`, `--about`, `--bookmarks`,
`--clear-bookmarks`, `--reset-keys`, `--set-key <action>=<keysym>`,
`--repeat`, `--shuffle`, `--always-on-top`,
`--time-display`, `--autoscroll`, `--stop-after-current`, `--manual-advance`, `--fade-stop`,
`--volume <0-100>`, `--volume-up`, `--volume-down`,
`--balance <0-100>`, `--balance-left`, `--balance-right`,
`--seek <seconds>`, `--seek-back`, `--seek-forward`, `--fade-out <seconds>`,
`--visualizer <spectrum|scope|off>`,
`--play-url <url>`, `--bookmark <url>`, `--delete-bookmark <url>`, `--open-list <name>`,
`--play-list <name>`, `--export-list <path>`, `--import-list <path>`,
`--add-to-list <name>`, `--add-current-to-list <name>`, `--add-all-to-list <name>`, `--add-album-to-list <name>`,
`--add-artist-to-list <name>`, `--add-list-to-list <name>`, `--add-group-to-list <name>`, `--rename-list <name>`, `--search <query>`,
`--catalog-search <query>`, `--clear-search`, and `--quit` each send one command over a
local socket and exit 0 — `--now-playing` instead prints the current track and transport state
as one line — or print an error and exit 1 when no player answers. Any
other argument prints an error on stderr and exits with status 2, and a mistyped long flag
or `--view`, `--sort`/`--sort-desc`, `--visualizer`, `--delete-preset`, `--eq-preset`,
`--open-list`, `--play-list`, `--print-list`, `--print-preset`, `--set-output-device`,
`--set-key`, or any `--add-…-to-list` value also names the nearest accepted one.

## Development

`make check` runs the whole landing gate in one command — `cargo fmt --check`, `cargo clippy
--all-targets -- -D warnings`, a `cargo doc` build that fails on any rustdoc warning, the test
suite, and a self-check of `make test-one` — and is the fastest way to see whether a change is merge-ready. The individual stages are
available separately (`make fmt`, `make lint`, `make docs`, `make test`); `make test-one
TEST=<name>` runs only the tests whose names contain `<name>`, for a fast loop while iterating on
one behavior; `make fix` applies formatting and clippy's machine-applicable fixes in place, and
`make run` is the same as `cargo run`.

`docs/invariants.md` records each subsystem's guarantees, the code that enforces them, and the
tests that pin them; update a section when a change alters its guarantee.

`winamp-screenshots/` is the visual ground truth for UI work: real Winamp captures from 0.2a
through 2.95, indexed by window and version in
[winamp-screenshots/README.md](winamp-screenshots/README.md). Compare against them when
changing anything visible.

On Linux the build links against the system audio library, so install the ALSA
development headers first — `libasound2-dev` on Debian/Ubuntu, `alsa-lib-devel`
on Fedora — or `rodio`'s `cpal` backend fails to build. CI
(`.github/workflows/ci.yml`) installs them and runs `make check` on every push
and pull request.

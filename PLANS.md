# Plans

## Planned

### Play-a-URL, part 2/2: streaming decode so an open-ended stream plays (requires part 1/2 landed) (planned 2026-12-04 by the plan role; re-split and re-anchored 2026-12-11 by the plan role after a needs-review sizing)

**Why:** part 1/2 plays only finite bodies. The worker's play path
downloads and buffers the whole body under `MAX_PREVIEW_BYTES`
(`src/audio/preview.rs`, through `download_and_decode_cached` and
`read_capped_body`), so a Shoutcast-style live stream — chunked or
connection-close, no `Content-Length`, never ending — can never play: the
download waits on a body that never ends and the 10 MiB cap cuts what does.
And `rodio::Decoder` is generic over `R: Read + Seek` (rodio 0.22.2,
`src/decoder/mod.rs`), so a bare response reader cannot be a source; every
built-in decoder, including the `mp3` feature's, keeps that bound.

**Approach:** in `src/audio/preview.rs`, branch the worker's fetch on the
response: keep `download_and_decode_cached` when `Content-Length` is present,
and add a streaming path when it is not. The streaming path wraps the
response reader in a forward-buffering adapter implementing `Read + Seek`:
`Read` pulls from the network and keeps every consumed byte in an in-memory
buffer; `Seek` resolves only within already-read bytes and is refused beyond
them without touching the network (rodio's decoder probes by seeking at
open, which the buffer satisfies). Enable rodio's `mp3` feature in
`Cargo.toml` (minimp3-based decode, absent from `Cargo.lock` today) so the
adapter decodes as mp3 — the format a radio fixture serves. Build the
stream agent on `config_builder_with_timeout`'s choices but with
`.timeout_global(None)` and a bounded `.timeout_connect(...)`, because
`PREVIEW_TIMEOUT`'s 30 s global bound would cut an open-ended stream; it
keeps the redirect refusal and `PublicAddressResolver` guard. In
`src/audio/player/worker.rs` the play handler builds the player over the
streaming decoded source instead of a `DecodedPreview` when the stream path
was taken, widening the `WorkerPlayer` source seam; `duration` and
`playback_format` report `None` for a stream (no known length) and spectrum
flows from the appended source as today.

**Files touched:** `src/audio/preview.rs`, `src/audio/player/worker.rs`,
`src/audio/player/rodio_player.rs`, `Cargo.toml` (+ the `Cargo.lock` entry
the new feature adds), a fixture and tests in `src/audio/tests/`.

**Acceptance:**
- A loopback fixture (like `src/audio/tests/preview_download.rs`'s
  `loopback_listener`) serves a chunked mp3 body with no `Content-Length`
  and never closes the connection; driving the worker with it plays: the
  streaming path is taken (no `read_capped_body`/`MAX_PREVIEW_BYTES` cap on
  this response), decoded samples reach the test player, and playback is
  not ended by any 30 s global bound.
- The stream agent's config keeps `timeout_global` unset with
  `timeout_connect` bounded and the same redirect and internal-host guards —
  asserted through `ureq`'s `Config::timeouts()` in a unit test.
- A body with `Content-Length` still plays through the download path:
  the existing preview-download tests pass unchanged.
- A seek beyond the adapter's already-read bytes is refused without a
  network read (unit test on the adapter alone).
- `make check` passes.

**Plan note 2026-12-11 by the steward role:** the gapless-preload advance
landed (b3087430, after this entry was split) and fetches through the same
composite this plan branches. The worker's `fetch` closure
(`src/audio/player/worker.rs:177`, `download_and_decode_cached` over
`preview_agent`) serves both call sites: the play path (`worker.rs:526`) and
the `Command::Preload` arm (`worker.rs:336` — repeat with `grep -n 'fetch('
src/audio/player/worker.rs`). If the streaming branch lands only in the play
handler, a stream successor's `Preload` still runs the capped download
synchronously inside the command loop, stalling every queued command (Play,
Stop, Pause) until `MAX_PREVIEW_BYTES` cuts the body. Branch the shared
fetch — or cover the `Preload` arm explicitly — so a held streaming source
appends on the advance the way a decoded one does, and let the acceptance
bullet about a `Content-Length` body playing unchanged cover a preloaded
finite body too.

### Preferences panel, part 1/3: the panel and the fade-out length row (planned 2026-12-04 by the plan role; re-split 2026-12-11 by the plan role after a needs-review sizing)

**Why:** Winamp 2.x's Options menu opens a real Preferences dialog; Nostalgia's
OPTIONS menu only flips booleans, so a setting with no toggle has no surface.
This part builds the panel and its first row, and leaves the shell that part
2/3's title-format row and part 3/3's device pick plug into. The fade length is
fixed today: `FADE_OUT_TICKS` (`src/ui/player.rs`, 8) `MarqueeTick`s of 250 ms
(`MARQUEE_TICK`, `src/ui/subscriptions/marquee.rs`), about two seconds, on
every Shift+V and `Stop with fadeout`.

**Approach:**

- `src/settings.rs`: a player-owned `fade_out_secs: u8` field with
  `DEFAULT_FADE_OUT_SECS = 2`, `fade_out_secs()`/`set_fade_out_secs`, carried
  through `Settings::default`, `from_state`, and `scalars_match`; `apply_to`
  leaves it alone, like `title_format`.
- `src/settings/text/encode.rs` writes `fade_out_secs=<n>`;
  `src/settings/text/mod.rs` parses it with `parse_into` and keeps the default
  for anything outside 1..=10 (reported through `unusable_value` like the other
  scalar lines).
- `src/ui/player.rs`: `fade_out_secs: u8` plus `fade_out_total: u8` (the tick
  count a running fade started from), and layout-only `preferences_open: bool`,
  `preferences_note: Option<String>`, and `preferences_fade_text: String`; add
  `preferences_open` to `close_transient_panels` and `transient_panel_open`.
  Remove `FADE_OUT_TICKS`: `fade_out_and_stop` sets `fade_out_ticks` and
  `fade_out_total` from `fade_out_secs * 4` (the 250 ms tick), and
  `fade_out_tick` divides by `fade_out_total`, so a preference change mid-fade
  cannot retune the running steps.
- `src/ui/player/persist.rs`: `persist_settings_if_changed` sets
  `snapshot.set_fade_out_secs(self.fade_out_secs)`; `adopt_saved_settings`
  restores it.
- `src/ui/message.rs`, `src/ui/mod.rs`, and a new
  `src/ui/handlers/preferences.rs` (registered in `src/ui/handlers/mod.rs`):
  `TogglePreferences`, `PreferencesFadeChanged(String)`, and
  `PreferencesFadeSubmitted`. Opening mirrors
  `handlers::play_url::toggle_play_url` (close other panels, seed the box from
  `fade_out_secs`, clear the note, focus and select
  `PREFERENCES_FADE_INPUT_ID`, restore the window first when shaded); a submit
  trims the text, accepts a `u8` in 1..=10, and otherwise keeps the panel open
  with the inline note `Enter a whole number of seconds (1-10)`.
- `src/ui/views/preferences.rs`: `view_preferences_overlay` built from
  `views::modal::{modal_overlay, panel_column}`, heading `PREFERENCES`, the
  label `Fade out (seconds):`, `chrome_text_input` bound to the box, the note
  when present, and a `Close` button; export it from `src/ui/views/mod.rs` and
  draw it in `src/ui/screen/overlay.rs` after the Options menu and before File
  info.
- `src/ui/message/options.rs`: add `OptionsRow::Preferences` (label
  `Preferences...`) between `PlayUrl` and `FileInfo`, whose message is
  `Message::TogglePreferences`; `handlers::window::options_activate` gains the
  matching arm so Enter opens it as a click does.
- `src/ui/tests/panels_tests.rs`'s
  `escape_closes_each_transient_panel_without_touching_anything_else` gains
  `Message::TogglePreferences`; `src/ui/message/options/tests.rs` gains the new
  row in its expected message list.
- `docs/usage.md` (the OPTIONS row list and a Preferences paragraph) and
  `docs/invariants.md` (`## Fade-out stop` and `## Options panel`: the fade
  length is the saved setting and the row list names `Preferences...`).

**Files touched:** `src/settings.rs`, `src/settings/text/{encode,mod}.rs`,
`src/ui/player.rs`, `src/ui/player/persist.rs`, `src/ui/message.rs`,
`src/ui/message/options.rs`, `src/ui/mod.rs`,
`src/ui/handlers/{mod,window,preferences}.rs`,
`src/ui/views/{mod,preferences}.rs`, `src/ui/screen/overlay.rs`, tests
(`src/ui/tests/{fade_tests,panels_tests,options_menu_tests}.rs`, a new
`src/ui/tests/preferences_tests.rs`, `src/ui/views/tests/chrome.rs`,
`src/ui/message/options/tests.rs`, `src/settings/tests.rs`), `docs/usage.md`,
`docs/invariants.md`.

**Acceptance:**

- `Preferences...` shows in OPTIONS; a click or Enter on it opens `PREFERENCES`
  with `Fade out (seconds): 2`, and Close, the backdrop, or Escape closes it
  with nothing else changed.
- Entering `3` and submitting makes the next Shift+V take 12 `MarqueeTick`s,
  forwarding 11/12 … 1/12 of the saved volume and stopping on the twelfth; the
  slider and the settings `volume=` keep the pre-fade level.
- A saved `fade_out_secs=3` line restores `3` at boot and seeds the box with
  `3`; a saved value of `0`, `11`, or `abc` leaves `2` and is reported on
  stderr like the other unusable lines.
- Submitting a new value mid-fade leaves the running fade's step fractions
  unchanged.
- With no saved line the fade still takes 8 ticks.
- `make check` passes.

### Preferences panel, part 2/3: the title-format row (requires part 1/3 landed) (planned 2026-12-04 by the plan role; re-split 2026-12-11 by the plan role after a needs-review sizing)

**Why:** `title_format=` is rendered (the window title, the Now Playing label,
and the marquee all read it in `src/ui/player/presentation.rs`) and saved, but
it has no surface: `src/ui/tests/toggle_persist_tests.rs` records that the line
has no menu, so a user must hand-edit the settings file. Winamp's Preferences
is where the display format lives.

**Approach:** add a second row to `views::preferences`: the label
`Title format:`, a `chrome_text_input` (`PREFERENCES_TITLE_INPUT_ID`) seeded
when the panel opens from `player.title_format` (empty for the built-in
naming), the hint `%a artist  %t title  %n number  %l length  %% percent`, and
the panel's inline note for a refused submit. New player fields
`preferences_title_text` and `preferences_title_note`, and the messages
`PreferencesTitleChanged(String)`/`PreferencesTitleSubmitted` dispatched in
`handlers::preferences`. A submit stores the trimmed text as
`Some(format)`, or `None` when the box is empty so the presentation layer
falls back to its built-in `<number><artist> - <title>` naming; there is no
token validation, because the presentation ignores unknown tokens today and
the hint says which ones it reads. Persistence already flows through
`set_title_format` in `persist_settings_if_changed`, so no new settings line.

**Files touched:** `src/ui/views/preferences.rs`, `src/ui/player.rs`,
`src/ui/message.rs`, `src/ui/mod.rs`, `src/ui/handlers/preferences.rs`, tests
(`src/ui/tests/preferences_tests.rs`, `src/ui/views/tests/chrome.rs`),
`docs/usage.md`.

**Acceptance:**

- Opening Preferences seeds the title box with the saved format, or an empty
  box when none is saved.
- Submitting `%a - %t` changes the window title, the Now Playing label, and the
  marquee to the formatted text, and the next save writes
  `title_format=%a - %t`; a relaunch renders the same format and seeds the box
  with it.
- Submitting an empty box restores the built-in naming, and the next save drops
  the `title_format=` line.
- Submitting a format with an unknown token keeps the rest of the text and
  leaves the unknown token's slot empty, as the presentation layer already
  does.
- `make check` passes.

### Preferences panel, part 3/3: the output-device pick (requires part 1/3 landed) (planned 2026-12-04 by the plan role; re-split 2026-12-11 by the plan role after a needs-review sizing)

**Why:** the worker always opens the default output device
(`rodio::DeviceSinkBuilder::open_default_sink()` in
`src/audio/player/worker.rs`), so a machine with HDMI, a USB headset, and
on-board audio has no way to route playback. `AudioOutput` (`src/audio.rs`)
has no device query or selection, and the settings file has no
`audio_device=` line. A pick reopens the sink and restarts the current
preview from its beginning, the only reinstall the worker can do: it keeps no
decoded source to move between devices.

**Approach:**

- New `src/audio/player/device.rs` (worker-thread side):
  `output_device_names()` through `rodio::cpal::default_host().output_devices()`
  and `DeviceTrait::description().name()`, `open_named_device(name)` through
  `DeviceSinkBuilder::from_device(device)?.open_sink_or_fallback()`, and
  `open_default_device()` for today's path; a missing name returns an error
  naming it.
- `src/audio.rs`: `AudioOutput` gains
  `output_devices() -> Result<Vec<String>, AppleMusicError>` and
  `set_output_device(name: &str) -> Result<(), AppleMusicError>`, both
defaulting to the old behavior (`Ok(Vec::new())` / `Ok(())`); `SilentOutput`
  keeps those defaults and `RodioOutput` adds
  `Command::OutputDevices(Sender<Result<Vec<String>, String>>)` and
  `Command::SetDevice(String)`.
- `src/audio/player/worker.rs`: the worker remembers `device_name:
  Option<String>` and `current_url: Option<String>` (set by a successful Play
  or preload install, cleared by Stop and by a failed Play). `serve_commands`'s
  player factory becomes fallible and device-named
  (`FnMut(Option<&str>) -> Result<P, String>`), so `run_worker` passes
  `device::open_default_device`/`open_named_device` with
  `RodioPlayer::new(rodio::Player::connect_new(sink.mixer()))`. On
  `SetDevice(name)`: open the named device; on error log
  `set_device_failure_report(name, &error)` and keep the current player
  sounding; on success swap the new player in and, when `current_url` names a
  preview, re-fetch and install it through `handle_play`, so gain, balance,
  and equalizer carry over and the audio restarts from the beginning on the
  new device. Update the `install_preloaded`/`handle_play` factory parameters
  and the recording factories in `src/audio/tests/mod.rs` for the new shape.
- `src/apple_music/playback/output.rs`: forward `output_devices` and
  `set_output_device` from `AppleMusicService` like `set_output_volume`.
- `src/settings.rs` + `src/settings/text/{encode,mod}.rs`: a player-owned
  `audio_device: Option<String>` with `audio_device()`/`set_audio_device`,
  encoded as `audio_device=<name>` (no line when unset) and parsed verbatim
  with `non_empty` like `title_format`; persisted in
  `persist_settings_if_changed` and restored in `adopt_saved_settings`, which
  sends a saved name to the service once (a refused name logs and keeps the
  default, with the line left in place).
- UI row: `views::preferences` draws `Output device:` plus a `labeled_button`
  per enumerated name (a `Default` button when the list is empty), the current
  one highlighted like an OPTIONS row; opening the panel fills
  `player.preferences_devices` through
  `player.apple_music_service.output_devices()` (a failure shows
  `player.preferences_device_note`). A pick calls `set_output_device` and sets
  `player.audio_device` (or clears it for `Default`), and a refused pick keeps
  the old device with the returned error as the note.
- Tests: `src/audio/tests/worker.rs` with a recording factory (one device name
  per creation) for SetDevice success/reinstall and failure keeping the
  player, `src/apple_music/tests/audio_forwarding.rs` for the forwarding,
  `src/settings/tests.rs` for the round trip, `src/ui/tests/preferences_tests.rs`
  for the panel and the pick, and `src/ui/views/tests/chrome.rs` for the row.
- `docs/usage.md` (the row and what a pick does) and `docs/invariants.md`: keep
  `## Preview preload` accurate if the factory change alters it, and add an
  `## Output device` section naming the seam, the restart rule, and the pinned
  tests.

**Files touched:** `src/audio.rs`, `src/audio/silent.rs`,
`src/audio/player/{worker,device}.rs`, `src/audio/tests/{mod,worker}.rs`,
`src/apple_music/playback/output.rs`,
`src/apple_music/tests/audio_forwarding.rs`, `src/settings.rs`,
`src/settings/text/{encode,mod}.rs`, `src/settings/tests.rs`,
`src/ui/player.rs`, `src/ui/player/persist.rs`, `src/ui/message.rs`,
`src/ui/mod.rs`, `src/ui/handlers/preferences.rs`,
`src/ui/views/preferences.rs`, `src/ui/screen/overlay.rs`, UI tests,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- Opening Preferences lists the enumerated output names (a fixed fake list in
  tests) with the saved one selected, or the default device when none is
  saved.
- Picking a different name sends `SetDevice`; with a preview playing the audio
  restarts from its beginning on the new device and the old player is gone;
  picking the current device changes nothing.
- A saved `audio_device=Headphones` line is sent at boot; a name the backend
  refuses logs a report, keeps the default device playing, and leaves the saved
  line intact.
- A pick persists: the next save writes `audio_device=Headphones`, and a
  relaunch sends it again.
- `make check` passes.

### Configurable keymap (planned 2026-12-04 by the plan role)

**Why:** `src/ui/shortcuts.rs` hardcodes the classic Winamp table; a user on a
layout where those keys collide has no way to move a binding. (OS-level global
hotkeys — keys while the window is unfocused — need a platform key-grabber
dependency and stay out of reach; iced's media keys already work while the
window has focus.)

**Approach:** settings lines `key-<action>=<keysym>` for the actions
`message_for` maps (transport, seek, browse sort/move, panel toggles); a
`Keymap` struct built at boot from `Settings` defaults to today's table and
`shortcuts::message_for` consults it instead of the literal match arms. A
malformed or duplicate keysym line falls back to that action's default like a
bad settings value does elsewhere.

**Files touched:** `src/settings.rs`, `src/settings/text/`,
`src/ui/shortcuts.rs`, `src/ui/player.rs`, tests, `docs/usage.md`.

**Acceptance:** `key-next=` (empty) unbinds Next; `key-next=j` makes `j`
publish `NextTrack` and `N` stop answering; defaults unchanged when no lines
exist; `make check` passes.

### Oscilloscope visualizer mode (planned 2026-12-04 by the plan role)

**Why:** parked QUESTIONS.md option 3, now planned at the user's request. The
LCD strip shows only the spectrum; Winamp 2.x's analyzer surface cycles
spectrum and oscilloscope. `SpectrumMeter::recorded()`
(`src/audio/meter.rs:102`) already keeps the raw window, so the samples exist.

**Approach:** extend the spectrum reply with a decimated waveform (one
normalized sample per analyzer column, reusing the fine-analyzer width from the
analyzer plan); the visualizer row's click becomes a three-state cycle
spectrum → oscilloscope → hidden (`Message::CycleVisualizerMode` replacing the
toggle's role on the row; the strip's `V` letter keeps show/hide). Draw the
waveform as 1 px columns around the field's midline in the LCD green. Persist
the mode as `visualizer_mode=spectrum|scope|off` (replacing the
`visualizer_visible=` boolean's role, with a parse fallback from the old line).

**Files touched:** `src/audio/meter.rs`, `src/audio.rs`,
`src/ui/views/now_playing/visualizer.rs`, `src/ui/message.rs`,
`src/ui/handlers/window.rs`, `src/settings*`, tests, `docs/usage.md`.

**Acceptance:** one click cycles spectrum→scope→hidden→spectrum (view tests
assert the drawn shape per mode); the scope draws the seeded waveform's
columns; the persisted mode restores at boot; `make check` passes.

### CLI remote control of a running instance (planned 2026-12-04 by the plan role)

**Why:** Winamp 2.x's second `winamp.exe` invocation drives the running player
(`/PLAY`, `/NEXT`, …); Nostalgia's CLI answers only `--version`/`--help`
(`src/cli.rs`) and a second instance just opens a second player.

**Approach:** the running instance listens on a Unix socket at
`$XDG_RUNTIME_DIR/nostalgia.sock` (fallback: beside the settings file; skip
with one stderr line when no path resolves) on a named thread
(`threads::spawn_named`), accepting one-line commands — `play`, `pause`,
`stop`, `next`, `prev`, `next-album`, `prev-album`, `shade`, `unshade`,
`volume <0-100>` — and piping them to `Message`s through a channel
subscription (the timer-thread pattern in `src/ui/subscriptions/`). A second
invocation with a command flag connects, sends one line, and exits 0 (1 when
no instance answers). Update the hygiene pin: `src/repo_hygiene.rs:66-73`
asserts the README's flag claims against `["--version", "--help"]` — extend
that list and the README/`docs/usage.md` flag prose in the same change.

**Files touched:** `src/cli.rs`, a new `src/ipc.rs`, `src/ui/subscriptions/`,
`src/ui/player.rs`, `src/repo_hygiene.rs`, `README.md`, `docs/usage.md`, tests.

**Acceptance:** `ipc` unit tests cover the line grammar (each command maps to
its `Message`, garbage is refused); a socket round-trip test sends `next` and
the channel yields the mapped message; `nostalgia --next` with no listener
exits 1; the hygiene test and README agree on the flag list; `make check`
passes.

### Album artwork (planned 2026-12-04 by the plan role)

**Why:** parked QUESTIONS.md option 4, now planned at the user's request.
Apple's song and album resources carry `attributes.artwork.url` (a templated
`{w}x{h}` JPEG URL), but `rest/wire.rs`'s `Attributes` struct has no artwork
field and the model has nowhere to put one, so no surface can show cover art.

**Approach:** Part 1 (model + wire): add `Artwork { url, width, height }` to
the wire `Attributes`, map it in `into_song`/`into_album` into a new
`artwork_url: Option<String>` on `Song`/`Album` (`#[serde(default)]`, the
placeholder replaced with a fixed `300x300bb.jpg`); sample-library songs gain
the field as `None`. Part 2 (fetch + display): a small `src/artwork.rs` module
fetching through the bounded `http::read_capped_body` seam with an in-memory
cache keyed by URL; enable iced's `image` feature (this adds the `image` crate
as a dependency — the one new dependency this plan needs) and draw the cover
in the File info panel beside the metadata lines. Part 3 (optional, only if
the panel pass looks thin): the LCD thumbnail — skip unless asked.

**Files touched:** `src/apple_music/rest/wire.rs`,
`src/apple_music/rest/wire/mapping.rs`, `src/library.rs`, `Cargo.toml`,
a new `src/artwork.rs`, `src/ui/views/file_info.rs`, tests.

**Acceptance:** a wire fixture with an artwork URL lands in `Song::artwork_url`
with the placeholder resolved; a payload without artwork deserializes to
`None`; the File info test draws the image element when a fake fetch answers;
`make check` passes.

### Album library order (planned 2026-12-04 by the plan role)

**Why:** parked QUESTIONS.md option 5 — the user never named the desired
order, and the parked entry itself says "needs a named order". All Albums and
Albums-by-artist render whatever sequence the server returns, which is not
stable across responses. This plan picks the boring default; if the user names
another order, change the comparator and nothing else.

**Approach:** sort `RestLibrary::get_all_albums` (`src/apple_music/rest.rs:202`)
after mapping by `(title, artist)` case-insensitively — the same key the Sort
button uses — and leave Albums-by-artist in the server's track-listing order
(it is already an album-level sequence the user browses chronologically).
Document the choice in `docs/usage.md`.

**Files touched:** `src/apple_music/rest.rs`, its tests, `docs/usage.md`.

**Acceptance:** a fixture fed out of order comes back title-sorted; the
Recently Added level keeps its newest-first order untouched; `make check`
passes.

### Playlist editor as an independent window (planned 2026-12-04 by the plan role)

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

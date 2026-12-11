# Plans

## Planned

### Play-a-URL, part 1/2: the OPTIONS row and Play URL panel (planned 2026-12-04 by the plan role; re-split 2026-12-11 by the plan role after a needs-review sizing)

**Why:** the service entry point is already merged —
`AppleMusicService::play_url` (`src/apple_music/playback/url.rs`) validates
the URL through the preview seam, commits the synthetic current track
`url:<url>`, and plays it through the audio backend, rolling the playing flag
back on backend failure. Only the user-facing entry point is missing, so a
user cannot play anything the library does not name.

**Approach:** add an `OptionsRow::PlayUrl` variant to `src/ui/message/options.rs`,
between `JumpFile` and `FileInfo`, labeled `Play URL...`, publishing
`Message::TogglePlayUrl` so the row closes the options menu and opens the
panel. The panel is a new `src/ui/views/play_url.rs` on
`views::modal::view_naming_panel`: generalize the shared naming panel's
`delete` field and its `Delete` button in `src/ui/views/modal.rs` to
`Option<Message>` (drawn only when present), wrap the two Save panels'
existing values in `Some` (`src/ui/views/save_list.rs`,
`src/ui/views/save_preset.rs`), and give the Play URL panel none — heading
`PLAY URL`, placeholder `https:// URL`, on_input
`Message::PlayUrlChanged`, submit `Message::PlayUrlSubmitted`, close
`Message::TogglePlayUrl`. The panel's open flag and typed URL live beside the
save-list panel's in `src/ui/player.rs`; the overlay arm stacks
`view_play_url_overlay` like `view_save_list_overlay`. Submit: a blank box
shows the panel's inline note `Type a URL` and calls nothing; otherwise the
handler runs `play_url` through `Task::perform` mapped to a
`Message::PlayUrlSettled(Result<(), String>)` (the error's `Display` text) —
on `Ok` it closes the panel and clears the box, on `Err` it keeps the panel
open with that text as the note (the browse panel's show-the-report
behavior) and logs it to stderr in the shape the transport failures use
(`src/ui/loading.rs`).

**Files touched:** `src/ui/message/options.rs`, `src/ui/message.rs`,
`src/ui/views/options.rs`, `src/ui/views/modal.rs`, `src/ui/views/play_url.rs`
(new), `src/ui/views/mod.rs`, `src/ui/player.rs`, the message arms in
`src/ui/handlers/`, a focused `src/ui/tests/play_url_tests.rs` (registered in
`src/ui/tests/mod.rs`), `docs/usage.md`.

**Acceptance:**
- With the options menu open a `Play URL...` row sits between Jump file and
  File info; activating it closes the menu and opens the PLAY URL panel,
  and `docs/usage.md` names the row in the same change.
- A blank submit leaves the panel open showing `Type a URL` and the test
  service records no play call.
- An `https://` submit reaches `play_url` (test fake records the URL) and a
  success closes the panel with an empty box.
- An `http://` submit leaves the panel open with the same wording `play_url`
  reports for an invalid preview URL (the error's `Display` text as the note).
- The two Save panels still draw the Save / Delete / Close row (their
  `delete` messages are `Some`), and Close or the backdrop closes the Play
  URL panel without playing.
- `make check` passes.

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

### Re-authenticate without a restart after an auth failure (planned 2026-12-04 by the plan role) — done 2026-12-11 by the feature role

**Why:** `AppleMusicErrorKind::Auth` (`src/music_error.rs:46`) already names the
recovery as "signing in again", but the sign-in flow runs only at boot
(`apple_music::init_service`); when the user token expires mid-run every fetch
fails with a report and the only recovery is quitting. The failure report is
plain text (`views::browse::rows::text::browse_placeholder`), so it cannot even
offer the way out.

**Approach:** the `*LoadFailed` messages carry only the report string, so the
Auth kind is recognized at the one place that still knows it: the auth recovery
hint `fetch_failure_report` appends only for an `Auth` kind. The hint's wording
no longer says "restart the player" — it names the new way out — and
`loading::report_names_auth_failure` keys the view on that suffix (pinned both
directions, so no other report can conjure the button). The placeholder
`scrollable_list` draws a `Sign in again` button under the report when the
predicate matches. The button publishes `Message::SignInAgain`: the handler
marks `WinampPlayer.sign_in_pending` (a second press while pending schedules
nothing) and issues the blocking `music_kit_auth::authorize` flow through the
service's new `sign_in_again`, which repeats the stored session's developer
token on the named `nostalgia-signin` thread (`threads::sign_in_on_thread`, the
oneshot off-thread seam every REST fetch already awaits — no channel
subscription) and stores the fresh session with the existing `store_session`.
The `Message::SignInAgainFinished` reply clears the pending flag whatever the
outcome and, on success, refetches through `lists::session_ready` (the artists
list plus any flat list showing); a child level (Albums, Songs, a group's
songs) recovers by going Back and reopening it, which refetches against the
fresh session.

**Files touched:** `src/apple_music.rs` (new `sign_in_again` /
`sign_in_again_with` / shared `sign_in_failure_line`),
`src/apple_music/threads.rs` (`sign_in_on_thread`), `src/ui/message.rs`,
`src/ui/player.rs` (`sign_in_pending`), `src/ui/handlers/browse/sign_in.rs`
(new press and reply arms), `src/ui/handlers/browse/lists.rs` (generalized
`session_ready` doc), `src/ui/mod.rs` (dispatch), `src/ui/loading.rs` (hint
wording, visibility, predicate), `src/ui/views/browse/rows.rs` (the button),
tests, `docs/usage.md`, `docs/invariants.md`.

### Catalog search alongside library search (planned 2026-12-04 by the plan role)

**Why:** the search box only queries the user's library
(`RestLibrary::search_library`, `/v1/me/library/search`, `src/apple_music/rest.rs:318`),
so a song the user does not own is invisible. Apple's catalog endpoint
(`/v1/catalog/{store}/search`) returns the same song resources with playable
`previews`, so catalog hits play through the existing preview path.

**Approach:** add `RestLibrary::search_catalog(storefront, query)` reusing
`parse_search_envelope` and `into_song`; take the storefront from the user
token's JWT payload claim `storefront` (base64url-decode the middle segment —
`src/music_kit_auth.rs` already inspects the JWT shape at
`jwt_shape_problem`; a token without the claim reports a clear failure). UI:
a `Search catalog` button beside the search box's Clear button publishes the
same submitted-query path against the catalog endpoint; results replace the
songs buffer exactly like a library search (`fetch_at_top`/`fetch_level`).

**Files touched:** `src/apple_music/rest.rs`, `src/apple_music/rest/wire.rs`
(reuse), `src/music_kit_auth.rs` (claim decode), `src/ui/handlers/browse/search.rs`,
`src/ui/views/browse.rs`, tests, `docs/usage.md`.

**Acceptance:** with an injected transport fake, the catalog button issues
`/v1/catalog/us/search?term=…&types=songs` (storefront from a seeded token) and
renders the rows; a token without a storefront claim reports the failure
through the placeholder path; library search is unchanged; `make check` passes.

### Create a server playlist from Save list when signed in (planned 2026-12-04 by the plan role)

**Why:** Save list writes only to the settings file (`user_playlist=` lines),
so a saved list never reaches the user's Apple Music library. The REST layer is
read-only today — every method is a GET — while Apple's library playlist
endpoints accept `POST /v1/me/library/playlists`.

**Approach:** Part 1: give `rest/transport.rs` a POST verb (same signing, same
body caps) and add `RestLibrary::create_playlist(session, name, song_ids)`
building the `attributes.name` + `relationships.tracks.data` body; test through
the injected transport fake. Part 2: after `save_list_submitted` commits the
local save, when a session exists also POST the list and report the outcome on
the panel's line (the saved list stays local either way); a created playlist
appears in the Playlists level on Reload. Note: the POST needs a developer
token signed with the `u3` scope; a pre-signed `APPLE_MUSIC_DEVELOPER_TOKEN`
without it answers 401, which the `Auth` kind already reports as "sign in
again" — the plan reports that failure verbatim rather than retrying.

**Files touched:** `src/apple_music/rest/transport.rs`, `src/apple_music/rest.rs`,
`src/apple_music/rest/wire.rs`, `src/ui/handlers/save_list.rs`, tests,
`docs/usage.md`.

**Acceptance:** the fake transport sees one POST with the name and id list and
the panel reports success; a 401 fake reports the auth failure and the local
save still stands; signed-out runs issue no POST; `make check` passes.

### Resume position across restarts (planned 2026-12-04 by the plan role)

**Why:** parked QUESTIONS.md option 6, now planned at the user's request. A
relaunch always restarts a preview at zero; the position poll already reads the
backend's position every tick, and the settings file already persists
per-song-shaped lines (`note-`-style keys are planned below; `recently_played=`
shows the id-list pattern).

**Approach:** persist `resume-<song-id>=<seconds>` for the current track on
each settings persist (skip under one second and at the preview's end), parsed
by `settings/text.rs` into an `AppState` field. In the play path
(`src/apple_music/playback/play.rs`), after the backend starts a preview whose
id carries a saved position, issue the existing `AudioOutput::seek_to` seam to
it once and clear the line when the preview plays to its end naturally.

**Files touched:** `src/settings.rs`, `src/settings/text.rs`, `src/state.rs`,
`src/apple_music/playback/play.rs`, `src/ui/player/persist.rs`, tests,
`docs/usage.md`.

**Acceptance:** a saved `resume-song-1=12` line makes the next play of
`song-1` call `seek_to(12s)` on the fake backend exactly once; a natural end
clears the line; a fresh play (no line) seeks nothing; `make check` passes.

### Gapless preview advance (planned 2026-12-04 by the plan role)

**Why:** every advance pays a full download-and-decode gap: `handle_play`
(`src/audio/player/worker.rs:388`) fetches the URL after the previous preview
ends, so Next and the auto-advance both stall in silence. rodio 0.22's
`Player::append` (`rodio-0.22.2/src/player.rs:104`) queues a source on the live
player, and the preview cache (`preview::PreviewCache`) already holds bodies.

**Approach:** add `Command::Preload(url)` to the worker: download and decode
through the existing `download_and_decode_cached` path and hold the decoded
source. The UI issues Preload right after a `TrackPlayed` commit with the
successor's preview URL (`forward_track_id` in
`src/ui/handlers/playback/stepping.rs` already names it). On the next advance,
`Play` finds a matching preload and `append`s it to the live player instead of
stopping and swapping; a superseded or mismatched preload is dropped like a
superseded play. Gapless across separate AAC preview files is not sample-exact,
but the download/decode gap disappears.

**Files touched:** `src/audio/player/worker.rs`, `src/audio/player/rodio_player.rs`
(`WorkerPlayer::append`), `src/audio.rs` (seam `preload`),
`src/ui/handlers/playback/stepping.rs`, tests.

**Acceptance:** with a fake backend, playing A then advancing issues Preload(B)
after A commits and the advance appends B without a Stop; a Preload the user
superseded (Next twice) is dropped and the second advance downloads normally;
`make check` passes.

### Title formatting string (planned 2026-12-04 by the plan role)

**Why:** the window title (`src/ui/player/presentation.rs::window_title`) and
the LCD marquee both hardcode `<number><artist> - <title>`; Winamp 2.x lets the
user name the title pattern (`%a %t` style) in Preferences.

**Approach:** settings line `title_format=` with tokens `%a` artist, `%t`
title, `%n` track number, `%l` formatted length, `%%` literal percent; the
default (no line) reproduces today's exact strings. One formatter function in
`src/ui/player/presentation.rs` feeds both `window_title` and the marquee label
path; an unknown token renders verbatim rather than failing.

**Files touched:** `src/settings.rs`, `src/settings/text.rs`,
`src/ui/player/presentation.rs`, `src/ui/player.rs` (carry the format), tests,
`docs/usage.md`.

**Acceptance:** `title_format=%t [%l]` renders the window title and marquee
from the tokens; no line keeps the current strings byte-for-byte (existing
`window_tests` still pass); `make check` passes.

### Media notes (planned 2026-12-04 by the plan role)

**Why:** Winamp 2.x stores a per-song note (the ID3 comment) and shows it in
the file info dialog; Nostalgia's File info panel is read-only and Apple's
metadata cannot carry a user note, so the note has nowhere to live.

**Approach:** settings lines `note-<song-id>=<one line>` (the writer already
flattens line breaks; `Settings` gains a `BTreeMap<String, String>` and
`settings/text.rs` parses/renders the lines like `eq_custom_preset=`). The
File info overlay (`src/ui/views/file_info.rs::view_file_info_overlay`) takes
an optional note and draws a `Notes:` line when present, plus an `Edit note`
button opening the naming-panel text input; submitting publishes
`Message::SaveNote(id, text)` (empty text deletes the line).

**Files touched:** `src/settings.rs`, `src/settings/text.rs`,
`src/ui/views/file_info.rs`, `src/ui/handlers/` (file-info arm), `src/ui/message.rs`,
tests, `docs/usage.md`.

**Acceptance:** saving a note for the current track draws the `Notes:` line in
File info and persists it through a settings round-trip; empty text removes it;
a song with no note draws no line and no stale note; `make check` passes.

### Preferences panel (planned 2026-12-04 by the plan role)

**Why:** Winamp 2.x's Options menu opens a real Preferences dialog; Nostalgia's
OPTIONS overlay only flips booleans, so every non-toggle setting (title format,
fade length, output device) has no surface. This panel is the host for the
title-format plan and the natural home for the two settings that have no
control today.

**Approach:** a transient PREFERENCES overlay (`modal_overlay` + the OPTIONS
selection-list pattern) opened by an OPTIONS row `Preferences...`. Part 1:
rows for the title-format text input (the `title_format=` plan above) and fade
out length (`fade_out_secs=`, replacing the fixed `FADE_OUT_TICKS`/
`FADE_OUT_MS` in `src/ui/player.rs` and `handlers/playback/fade.rs` as the
source of truth). Part 2: an output-device pick — enumerate through the cpal
re-export (`rodio::cpal`, `rodio-0.22.2/src/lib.rs:186`;
`output_devices()` at `cpal-0.17.3/src/traits.rs:83`), persist
`audio_device=<name>`, and add `Command::SetDevice(name)` to the worker, which
reopens the sink via `DeviceSinkBuilder::with_device`
(`rodio-0.22.2/src/stream.rs:270`) and re-installs the current preview.

**Files touched:** `src/ui/views/` (new preferences panel), `src/ui/message.rs`,
`src/ui/handlers/window.rs` (options selection), `src/settings*`,
`src/ui/handlers/playback/fade.rs`, `src/audio/player/worker.rs`, tests,
`docs/usage.md`.

**Acceptance:** the OPTIONS row opens the panel; the fade row changes the fade
length the next Shift+Stop uses; Part 2: picking a device (fake enumeration)
issues `SetDevice` and the fake worker records the reopen; Escape closes;
`make check` passes.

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

**Files touched:** `src/settings.rs`, `src/settings/text.rs`,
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

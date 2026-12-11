# Plans

Planned features, written by the plan loop and implemented by the feature loop.
Each plan: goal, approach, files touched, acceptance criteria. Move finished plans to Done.

> **Steward drift note (2026-10-06; condensed 2026-10-23 by the steward role).** This note
> tracked the initial prompt's two commitments — a "very close if not pixel-perfect" classic
> Winamp UI and Apple Music as the library — while the build caught up. Both are now reflected
> in the shipped app and the usage reference: the Winamp chrome (base-skin palette,
> bevel layer, custom title bar, title bands, Now Playing LCD, browse selection and row
> styling, compact and mini transport strips) and the Apple Music library (REST browse and
> search behind the `AppleMusicService` seam with the sample library as fallback, and preview
> playback through the audio seam). The per-landing detail this note once carried is retired
> here; `PLANS-DONE.md` holds the individual entries, and no current brief-vs-build drift is
> known. Standing lesson: the chrome arrived piecemeal, so later changes should reuse the
> existing vocabulary — `bevel::lcd_well`, `bevel::raised_panel`, and the shared style
> helpers — rather than inventing new chrome. The README's detailed Usage reference moved to
> `docs/usage.md` on 2026-10-26, so plans that change usage prose edit that file, not the README.
> Record any new drift here rather than appending another note.

## Planned

_None yet._

### Rename a saved equalizer preset from the equalizer's preset pick list (planned 2026-12-11 by the plan role)

**Goal.** A saved custom preset can be applied, saved over, and deleted, but not renamed: a
mistyped or obsolete name can only be fixed by saving its curve again under a new name (leaving
the old row) or deleting and re-saving it. Add a `Rename preset…` row to the equalizer's preset
pick list, directly after `Save preset…`, shown only while a saved custom is the preset the list
last applied. Choosing it opens the existing naming-panel chrome headed `RENAME PRESET` with the
box prefilled and selected with that preset's stored name. Submitting renames the saved preset
in place — same stored position, same preamp and band gains — and its pick-list row shows the new
name. Renaming is local: it changes `custom_eq_presets` and the persisted `eq_custom_preset=`
lines, never the applied curve, the `Custom` label, or `eq_preset=`. Built-ins cannot be renamed,
and the row is absent when no saved custom is applied.

**Approach.**

- `src/equalizer.rs`: add `PresetChoice::Rename` after `PresetChoice::Save` and
  `pub const RENAME_PRESET_LABEL: &str = "Rename preset…";` beside `SAVE_PRESET_LABEL`; its
  `Display` writes the label, and its doc says the row opens the rename naming panel. Extend
  `preset_choices_render_their_own_labels` with the new label.
- `src/ui/views/equalizer.rs`: change `preset_choices(customs: &[CustomPreset])` to
  `preset_choices(customs: &[CustomPreset], has_applied_custom: bool)`, pushing
  `PresetChoice::Rename` immediately after `PresetChoice::Save` only when
  `has_applied_custom`; the built-ins and customs keep their present order. Add
  `has_applied_custom: bool` to `view_equalizer` after `customs`, pass it to `preset_choices`,
  and extend both doc comments. `src/ui/screen/player_panels.rs` passes
  `player.applied_custom_preset.is_some()` at its `view_equalizer` call.
- `src/ui/player.rs`: add `pub(in crate::ui) applied_custom_preset: Option<String>` (the stored
  name of the saved custom the pick list last applied, or `None`; layout state, not persisted)
  and `pub(in crate::ui) rename_preset_target: Option<String>` (the stored name the RENAME
  PRESET panel is renaming, or `None` while the panel saves a new preset), both documented and
  initialized `None`. `close_transient_panels` clears `rename_preset_target`; it leaves
  `applied_custom_preset` alone, since that describes the applied curve rather than an open
  panel.
- `src/ui/handlers/mixer.rs`: in `eq_preset_selected`, `PresetChoice::BuiltIn` clears
  `applied_custom_preset`, `PresetChoice::Custom` sets it to the chosen preset's name before
  applying the curve, `PresetChoice::Rename` calls `handlers::save_preset::open_rename_preset`,
  and `PresetChoice::Save` keeps opening the Save preset panel. `apply_auto_preset` applies a
  built-in curve, so it also clears `applied_custom_preset`. Extend the function docs.
- `src/ui/handlers/save_preset.rs`: add
  `pub(in crate::ui) fn open_rename_preset(player) -> Task<Message>`: a no-op unless
  `applied_custom_preset` names a preset still in `custom_eq_presets` (a stale name clears the
  field and does nothing); on success it reuses `toggle_save_preset`'s open path — closing every
  other transient panel, restoring a shaded window, focusing/selecting `SAVE_PRESET_INPUT_ID` —
  then sets `rename_preset_target` and `save_preset_name` to the stored name and clears the note.
  Add `pub(in crate::ui) fn rename_preset_submitted(player) -> Task<Message>`: a no-op unless
  `save_preset_open` and `rename_preset_target` are both set; trim the box and apply the save
  flow's refusals (empty → `EMPTY_NAME_NOTE`, `:` → `COLON_NAME_NOTE`, `\n`/`\r` →
  `LINE_BREAK_NAME_NOTE`, a built-in's name → `BUILT_IN_NAME_NOTE`, each keeping the panel open
  and changing nothing); if the target no longer exists, close and clear the panel instead; if
  the new name case-insensitively matches a *different* saved custom, show
  `PRESET_TAKEN_NAME_NOTE` and change nothing; otherwise set the target entry's name in place,
  keeping its preamp, bands, and stored position, update `applied_custom_preset` when it named
  the target, close the panel, and clear the target. Return `Task::none()`: the shared persist
  sweep stores the renamed `custom_eq_presets`, and no Apple Music request is scheduled.
  `toggle_save_preset` sets `rename_preset_target = None` in both its open and close branches so
  the pick list's `Save preset…` row always opens SAVE PRESET, and
  `save_preset_submitted`/`delete_preset_submitted` no-op while a rename target is set.
  `delete_preset_submitted` also clears `applied_custom_preset` when it deletes that preset, so
  the Rename row disappears. Extend the module doc comment to name rename mode beside save and
  delete.
- `src/ui/message.rs`: add `RenamePresetSubmitted` beside `DeletePresetSubmitted`, documented
  as the RENAME PRESET panel's Enter/`Save` action, acting only while that panel is open and not
  persisted; route it in `src/ui/mod.rs` beside `DeletePresetSubmitted`.
- `src/ui/views/save_preset.rs`: add a second `NamingPanel` (`heading: "RENAME PRESET"`,
  `placeholder: "New name"`, `input_id: SAVE_PRESET_INPUT_ID`,
  `on_input: Message::SavePresetNameChanged`, `submit: Message::RenamePresetSubmitted`,
  `delete: None`, `close: Message::ToggleSavePreset`) and
  `pub fn view_rename_preset_overlay<'a>(base, name, note)` beside
  `view_save_preset_overlay`; add
  `pub const PRESET_TAKEN_NAME_NOTE: &str = "A preset has that name";` beside the other notes.
  Export the view and constant from `src/ui/views/mod.rs`.
- `src/ui/screen/overlay.rs`: in the `save_preset_open` branch, draw
  `view_rename_preset_overlay` when `player.rename_preset_target.is_some()`, else
  `view_save_preset_overlay`.
- Tests:
  - `src/ui/tests/rename_preset_tests.rs` (registered in `src/ui/tests/mod.rs`): add
    `the_rename_row_opens_the_prefilled_panel_for_an_applied_custom` (apply a saved custom,
    dispatch `Message::EqPresetSelected(PresetChoice::Rename)`, and assert the panel is open
    with the stored name in the box, the target set, no note, and any other panel closed) and
    `the_rename_row_is_a_noop_without_an_applied_custom`.
  - The same module adds
    `rename_preset_submitted_renames_in_place_keeping_curve_and_order` (two saved customs,
    rename one, and assert the new name, its unchanged preamp/bands, its stored position, the
    closed panel, the cleared target, and the updated `applied_custom_preset`),
    `rename_preset_submitted_accepts_the_same_name_in_new_casing` (one row with the new casing),
    `rename_preset_submitted_refuses_blank_colon_line_break_builtin_and_taken_names` (each note
    keeps the panel open and changes neither the list nor the target), and
    `closing_or_reopening_the_panel_drops_the_rename_mode` (closing clears the target; a later
    `PresetChoice::Save` opens SAVE PRESET with an empty box; a stale target closes the panel
    without changing the list).
  - `src/ui/tests/delete_preset_tests.rs`: extend the applied-custom deletion test to assert the
    deleted preset's name is no longer in `applied_custom_preset`, and add a case where deleting
    a different custom leaves the applied name alone.
  - `src/ui/views/tests/equalizer.rs`: update every `preset_choices`/`view_equalizer` call for
    the new argument; add
    `preset_choices_offer_rename_only_with_an_applied_custom` (false → Save then built-ins;
    true → Save, Rename, built-ins, customs), and update
    `preset_choices_list_save_then_the_builtins_then_the_saved_customs` and
    `preset_choices_without_customs_is_just_save_then_the_builtins` to pass `false` and keep
    asserting today's order.
  - `src/ui/views/tests/chrome.rs`: add a `rename_preset_element` helper and tests that the
    overlay draws `RENAME PRESET`, the `New name` placeholder, the stored note when present,
    and only `Save`/`Close` (no `Delete` or `Rename`); `Save` publishes
    `Message::RenamePresetSubmitted`, and `Close`/the backdrop publish `ToggleSavePreset`. Add
    `RENAME PRESET` to `panel_headings_draw_in_tape_gold_not_the_chrome_text_color`.
- `docs/usage.md`: in the equalizer's Save preset paragraph, say the pick list also offers
  `Rename preset…` directly after `Save preset…` while a saved custom is applied; choosing it
  opens `RENAME PRESET` with the stored name in the box, and Enter/`Save` renames that saved
  preset in place, keeping its position and curve, refusing the same bad names plus a name
  another custom already uses (`A preset has that name`); renaming the applied preset keeps the
  playing curve and the `Custom` label and the new name survives relaunches.
- `docs/invariants.md` `## Save preset panel`: record the conditional Rename row, the
  `applied_custom_preset`/`rename_preset_target` state, the prefilled panel, the refusal set
  including the taken name, the in-place rename keeping the curve and stored order, the local
  persist path, and the cleared mode on close; extend `**Enforced by.**` and `**Pinned by.**`
  with the new symbols and test names.
- The visible change is one extra pick-list row and the existing naming-panel chrome: compare
  those against `winamp-screenshots/winamp-2.1-main-eq.gif` for palette, bevels, and layout; no
  new styling is introduced.

**Files touched.** `src/equalizer.rs`, `src/ui/views/equalizer.rs`,
`src/ui/screen/player_panels.rs`, `src/ui/player.rs`, `src/ui/handlers/mixer.rs`,
`src/ui/handlers/save_preset.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ui/views/save_preset.rs`, `src/ui/views/mod.rs`, `src/ui/screen/overlay.rs`,
`src/ui/tests/rename_preset_tests.rs`, `src/ui/tests/mod.rs`,
`src/ui/tests/delete_preset_tests.rs`, `src/ui/views/tests/equalizer.rs`,
`src/ui/views/tests/chrome.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With a saved custom applied, the pick list draws `Save preset…`, `Rename preset…`, the
  built-ins, then the saved customs; with no saved custom applied (fresh launch or after a
  built-in pick) it draws no `Rename preset…` row, and dispatching `EqPresetSelected(Rename)`
  then changes nothing.
- Choosing `Rename preset…` closes every other transient panel and opens `RENAME PRESET` over
  the equalizer with the applied custom's exact stored name in the box, selected so typing
  replaces it, and only `Save` and `Close` buttons (no `Delete`); a shaded window is restored
  first, like the other panel openers.
- Typing a different name and pressing Enter or `Save` renames exactly that saved custom: the
  pick list's row shows the new name, no row carries the old name, the preset keeps its stored
  position and its preamp and band gains (applying it after the rename yields the same curve),
  and the settings file's `eq_custom_preset=` line carries the new name in the same order after
  the next persist with no line carrying the old name. The panel closes with no note; the
  playing curve, the `Custom` label, `eq_preset=`, AUTO, and every other saved preset are
  untouched, and no Apple Music request or browse fetch is scheduled.
- A blank name shows `Type a name`, a name containing `:` shows `Use it without a colon`, a name
  carrying a line break shows `Use one line`, a built-in's name (any case) shows `Already a
  preset`, and a name case-insensitively matching a different saved custom shows `A preset has
  that name`; each keeps the panel open and changes neither `custom_eq_presets` nor the target.
  Renaming a preset to its own name in different casing is accepted and stores the new casing
  without creating a second entry.
- Deleting the applied custom removes `Rename preset…` from the pick list; applying a built-in
  does the same; deleting any other custom leaves the applied name and the row alone. Closing
  `RENAME PRESET` or opening any other panel drops rename mode, so a later `Save preset…` opens
  `SAVE PRESET` with an empty box, and submitting with the panel closed or a target that has
  disappeared changes nothing.
- `docs/usage.md` and `docs/invariants.md` carry the new row, panel, and local-only rename rule,
  and `make check` passes.

### Title format: name the composer, disc, and rating with `%c`, `%d`, and `%r` (planned 2026-12-11 by the plan role)

**Goal.** The `title_format=` editor names the artist, title, playlist number, length, album,
release year, and genre, and `KnownTrack` already carries the track's composer, disc number, and
content rating for the File info panel, but the formatter has no tokens for those three. Add
`%c` (composer), `%d` (disc number), and `%r` (rating, `Explicit` or `Clean`) to
`presentation::format_track_text`, so the window title, the scrolling Now Playing title, and the
Preferences preview can all name them. A track with no composer, disc number, or rating renders
those tokens as the empty string — never `None` and never `0` — matching how the album, year, and
genre tokens handle missing values. No new player state, settings-file shape, or panel layout is
introduced.

**Approach.**

- `src/ui/player/presentation.rs`: in `format_track_text`, add three match arms beside `%g`:
  `Some('c') => text.push_str(&track.composer)`, `Some('d') =>` pushing `track.disc_number`'s
  decimal text only when it is `Some`, and `Some('r') =>` pushing
  `track.content_rating.map(|rating| rating.label())` only when it is `Some` (the same
  `Explicit`/`Clean` words the File info panel uses). Extend the function's doc comment to list
  `%c`, `%d`, and `%r` and to say a missing composer, disc, or rating renders empty while a
  missing year, unknown token, and trailing `%` keep their present behavior. Add the composer's
  length to the output capacity estimate; the disc and rating strings are short.
- `src/ui/views/preferences.rs`: extend `PREFERENCES_TITLE_HINT` with
  `%c composer  %d disc  %r rating` after `%g genre`, and extend its doc comment's token list.
  The hint stays one `Text` row; no width, spacing, or color constant changes.
- `src/settings.rs`: extend the `title_format` field's doc comment token list with `%c`, `%d`,
  and `%r`; the codec still stores the value verbatim.
- `docs/usage.md`: in the Preferences `Title format:` paragraph, add `%c` (composer), `%d`
  (disc number), and `%r` (rating, `Explicit` or `Clean`) to the token list and say they render
  empty when the source supplies none. No other usage paragraph changes.
- `docs/invariants.md`: in the settings-persistence section's track-name-format guarantee, add
  the three tokens and their missing-value behavior to the token list and sentence; add the new
  test names to that section's `**Pinned by.**`; and append a sentence to the title-format
  history noting the composer, disc, and rating tokens.
- Tests:
  - `src/ui/tests/window_tests.rs`: extend `window_title_follows_the_title_format_tokens` — after
    setting `year` and `genre`, also set the known track's `composer` to `Jane Doe`,
    `disc_number` to `Some(2)`, and `content_rating` to `Some(ContentRating::Explicit)`, then
    assert the format `%c|%d|%r` renders `Jane Doe|2|Explicit` in the window title. Add
    `window_title_renders_missing_composer_disc_and_rating_empty`, using a `known_track` whose
    three fields are empty, asserting `[%c][%d][%r]` renders `[][][] - nostalgia` and that the
    existing `%a|%t|%n|%l|%%` tokens still render as before.
  - `src/ui/tests/preferences_tests.rs`: add
    `the_title_preview_renders_composer_disc_and_rating`: seed a known current track with
    composer `Sam Ample`, disc number `Some(2)`, and content rating `Some(ContentRating::Clean)`,
    open Preferences, type `%c|%d|%r`, and assert `title_format_preview()` is
    `Sam Ample|2|Clean` and the saved `title_format` is unchanged.
  - `src/ui/views/tests/chrome.rs`: add
    `the_title_token_hint_names_the_composer_disc_and_rating_tokens`, asserting
    `PREFERENCES_TITLE_HINT` contains the exact substrings `%c composer`, `%d disc`, and
    `%r rating`; the existing overlay test keeps drawing the whole hint.
- The only visible change is the existing Preferences hint row gaining three labels: compare the
  panel's text row against `winamp-screenshots/winamp-2.95-stack.png` for the base-skin font,
  palette, and bevel; no new styling is introduced.

**Files touched.** `src/ui/player/presentation.rs`, `src/ui/views/preferences.rs`,
`src/settings.rs`, `src/ui/tests/window_tests.rs`, `src/ui/tests/preferences_tests.rs`,
`src/ui/views/tests/chrome.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- A saved or typed format containing `%c`, `%d`, and `%r` renders the current track's composer,
  its 1-based disc number as decimal text, and its rating as `Explicit` or `Clean` in both the
  window title and the Now Playing title; for example a track with composer `Jane Doe`, disc 2,
  and an explicit rating renders `%c|%d|%r` as `Jane Doe|2|Explicit`.
- A track whose composer is empty and whose disc number and rating are `None` renders
  `[%c][%d][%r]` as `[][][]`, not `[None][None][None]` or `[][0][]`; `%a`, `%t`, `%n`, `%l`,
  `%b`, `%y`, `%g`, `%%`, an unknown token, and a trailing `%` render exactly as they do today.
- The Preferences `Preview:` line renders the same three tokens against the current track (or
  the sample song when none is playing), and the panel's hint text names `%c composer`,
  `%d disc`, and `%r rating`.
- `docs/usage.md`, `docs/invariants.md`, and the `settings.rs`/`preferences.rs` doc comments list
  the three tokens and their empty-when-missing behavior; the settings file's shape, the
  persisted `title_format=` value, and the built-in naming with an empty box are unchanged; and
  `make check` passes.

## Done

### Share one song-grouping module between the Genres and Years lists (planned 2026-10-29 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/genres.rs` (`Genre`, `group_by_genre`) and `src/ui/years.rs` (`Year`,
`group_by_year`) are near-line-for-line copies: the same `{ name, songs }` row struct, the same
find-or-push grouping loop, the same trailing `Unknown` group and the same `song_count_label`.
Extract the shared part into one module, so a further grouped list (Composers, say) becomes a
key function instead of a third copy. This is a refactor: nothing the player shows changes.

**Approach.**
- New `src/ui/song_groups.rs` (declare `mod song_groups;` in `src/ui/mod.rs`), holding:
  - `pub(in crate::ui) struct SongGroup { pub(in crate::ui) name: String, pub(in crate::ui) songs: Vec<Song> }`
    with the derives `Genre` has today (`Debug, Clone, PartialEq`).
  - `pub(in crate::ui) fn group_songs<K: Ord>(songs: Vec<Song>, key: impl Fn(&Song) -> Option<(K, String)>) -> Vec<SongGroup>`:
    `key` returns `None` for a song with no value (it goes in the `Unknown` group) or
    `Some((sort_key, display_name))`. Songs with equal sort keys share a group named after the
    first display name seen; groups are ordered by sort key, songs keep input order inside a
    group, and an `Unknown` group (the `"Unknown"` constant moves here) is appended last only
    when non-empty. Same algorithm as today's two loops.
  - `songs_label` (moved from `genres.rs`) and `song_count_label(group: &SongGroup)`.
- `src/ui/genres.rs`: `pub(in crate::ui) type Genre = SongGroup;`, and `group_by_genre` becomes
  `group_songs(songs, |song| …)` returning `Some((trimmed.to_lowercase(), trimmed.to_string()))`
  for a non-blank trimmed genre, else `None`. Re-export `song_count_label` (`pub(in crate::ui) use`)
  or update its one caller in `src/ui/handlers/browse/fetch.rs` `genres_loaded` to import it from
  `song_groups`. Its existing tests stay and must pass unchanged.
- `src/ui/years.rs`: `pub(in crate::ui) type Year = SongGroup;`, and `group_by_year` becomes
  `group_songs(songs, |song| song.year.map(|year| (year, year.to_string())))`. Drop its
  `song_count_label` and its `use super::genres::songs_label`; point `years_loaded` in
  `fetch.rs` at `song_groups::song_count_label`. Its existing tests stay and must pass unchanged.
- Callers that name `Genre`/`Year` (`src/ui/player.rs`, `src/ui/message.rs`,
  `src/ui/views/browse.rs`, `src/ui/tests/mod.rs`, `src/ui/tests/sort_tests.rs` struct literals)
  keep compiling through the aliases; no edit is needed there beyond what the compiler demands.
- No `docs/usage.md` change (nothing visible changes). No `docs/invariants.md` change: its
  browse sections name behaviors and test names, none of which move.

**Tests.** In `src/ui/song_groups.rs`'s own `#[cfg(test)]` module, with a key over `Song::id`
or `Song::genre` built from `crate::test_support::sample_song`:
- groups are ordered by sort key, not by display name or first appearance;
- two songs with equal keys but different display names share one group named after the first;
- `None`-keyed songs form a last `Unknown` group, and no `Unknown` group appears when every song
  has a key;
- `song_count_label` reads `1 song` / `2 songs`.
Move `genres.rs`'s `count_label_pluralizes` test here, or keep it there if
`song_count_label` stays re-exported from `genres`.

**Acceptance criteria.**
- `genres.rs` and `years.rs` each contain only their alias, their key function wrapper and their
  existing behavior tests; neither has its own grouping loop or `Unknown` constant.
- The pre-existing tests in `genres.rs`, `years.rs`, `src/ui/tests/flat_lists_tests.rs`,
  `src/ui/tests/years_tests.rs` and `src/ui/tests/sort_tests.rs` pass without edits to their
  assertions; the new `song_groups` tests pass; `make check` passes.
- Independent of "Reopen the library at the Years list across launches (part 2/2)": that plan
  touches settings, `library_view` and `restore_view`, not the grouping modules.

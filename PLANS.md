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

Four sub-plans, split 2026-10-30 from the single pixel-font plan after the feature
role's **too large for one run** note (16 view modules plus 17 test modules landing
together was one run's worth of re-derived assertions too many). They cross-reference;
parts 2–4 each scope whole controls — a control's face, size and glyphs never land in
different parts, so nothing is left half-converted between merges.

### Drive the Playlists context menu's `Rename list` row from the command line with `--rename-list <name>` (planned 2026-12-11 by the plan role)

**Goal.** The Playlists context menu's `Rename list` row opens the naming panel and has no remote
command, while its neighbours `Move list up`, `Move list down`, and `Delete list` have
`--move-list-up`, `--move-list-down`, and `--delete-list`, and `--open-list <name>` already carries
a saved-list name over the wire. Add `--rename-list <name>` (wire name `rename-list`) that directly
renames the saved list the selected Playlists sentinel row names, without opening or prefilling the
naming panel: the saved list keeps its song ids and stored position, its Playlists row takes the
new name, its recorded Apple Music id follows it, and a signed-in mirrored list also renames its
Apple Music copy through the existing `rename_remote` path. The name is trimmed. A name matching
the target in another casing is accepted; a name another saved list already carries, a name
containing `:`, and a stale target change nothing. The command is a no-op, without an error, on
another view, with no selection, on a library playlist row, and on a sentinel whose saved list is
gone. It opens no panel, draws no note, schedules no fetch, and changes no key binding or setting.

**Approach.**

- `src/ui/handlers/save_list/manage.rs`: factor the commit half of `rename_list_submitted` into a
  private helper so the panel and the remote command share one rename. Give the helper a small
  private outcome enum with three cases — renamed (carrying the optional `rename_remote` task),
  refused (carrying the panel note `naming::checked_name` returned), and stale target — and have
  it take the target stored name and the raw typed name. It runs `naming::checked_name` on the raw
  name, refuses a name taken by a different saved list with `SAVE_LIST_TAKEN_NAME_NOTE`, then
  performs the existing mutations: rename the entry in place, move `saved_playlist_remotes` to the
  new name, re-record a pending `resolving_saved_list` under the new name, rename the matching
  `SAVED_PLAYLIST_ROW_ID` sentinel row, and schedule `rename_remote` only when signed in, the name
  changed, and the list has a remote id. `rename_list_submitted` keeps its panel/target guards and
  maps the outcome: renamed closes the panel and clears its note and target, refused keeps the
  panel open with the note, and stale target closes the panel as today. Add
  `pub(in crate::ui) fn rename_selected_saved_list(player: &mut WinampPlayer, name: &str) ->
  Task<Message>`: get the target from `selected_saved_list`, call the helper, and return its task
  for a rename or `Task::none()` for a refusal or stale target; it never touches
  `save_list_open`, `save_list_name`, `save_list_note`, `rename_list_target`, or
  `save_list_sync_epoch`.
- `src/ui/message.rs`: add `RenameSelectedSavedListTo(String)` beside `RenameSelectedSavedList`,
  documented as the remote-only direct rename of the selected saved list with no panel.
- `src/ui/mod.rs`: route `Message::RenameSelectedSavedListTo(name)` to
  `handlers::save_list::rename_selected_saved_list(player, &name)` beside the panel rename arm.
- `src/ipc/protocol.rs`: add `Command::RenameList(String)` beside `Command::OpenList`; its
  `line()` renders `rename-list <name>`, its `message()` returns
  `Message::RenameSelectedSavedListTo(name.clone())`, and `parse_line` routes it through
  `remainder_argument(trimmed, "rename-list", "saved list name", Command::RenameList)` so the
  whole remainder is the name. Extend the `Command` enum, `parse_line`, and their doc comments so
  `rename-list` is named with `open-list` as a whole-remainder command and carries the same
  missing-name and control-character refusal.
- `src/cli.rs`: add `CliAction::RenameListArgument(Option<String>)`, a `--rename-list` arm beside
  `--open-list`, and a `rename_list_action` modelled on `open_list_action` (non-blank, trims,
  refuses control characters, then `extra_or`), plus `rename_list_argument_text` naming
  `--rename-list`, and a `--rename-list <name>` line in `HELP_TEXT`'s remote block. Refusing a
  missing or control-character name is the CLI's job; a colon-bearing or already-taken name is a
  well-formed command that the player refuses as a no-op, like `--open-list` with an unknown name.
- `src/main.rs`: print `cli::rename_list_argument_text(&value)` for the new `CliAction` variant and
  exit 2, as the `OpenListArgument` arm does.
- Tests. `src/ipc/tests.rs`: add `Command::RenameList("Morning Drive".to_string())` to
  `every_command_parses_back_from_its_wire_line`, its mapping assertion to
  `each_command_maps_to_its_player_message`, and a remainder-parsing test mirroring `open-list`:
  `rename-list` alone and whitespace-only refuse a missing saved list name, a name with a control
  character refuses, and `"  rename-list  Commute \n"` parses to `Commute`. `src/cli.rs`: add
  `--rename-list "Morning Drive"` to `remote_flags_parse_to_their_commands`, a
  missing/blank/control-character case beside the `--open-list` argument tests, the help needle to
  `help_text_names_every_flag_and_variable`, and an `ExtraArgument` case for
  `["--rename-list", "Morning Drive", "extra"]`. `src/repo_hygiene.rs`: add `"--rename-list"` to
  `the_readme_documents_the_cli_flags`'s flag list. `src/ui/tests/save_list_tests.rs`: add a test
  that selects a saved list on Playlists, dispatches `Message::RenameSelectedSavedListTo(" Commute
  ")`, and asserts the list keeps its position and song ids, its sentinel row reads `Commute`, the
  remote id moved to `Commute`, the view and selection are unchanged, the panel stayed closed with
  no note or target, and no task was scheduled; add cases for a casing-only rename and for a
  taken name, a colon name, no selection, a library playlist row, another view, and a stale
  sentinel, each changing nothing. Add a signed-in mirrored-list test that dispatches the message,
  blocks on the returned task, and asserts one PATCH to the recorded id with the new name, plus a
  signed-out mirrored-list case that renames locally and sends nothing.
- Docs. `README.md` and `docs/usage.md` add `--rename-list <name>` to the remote-control flag runs;
  `docs/usage.md` also describes the direct rename, the trim and case-insensitive-own-name rule,
  the no-op refusals, the signed-in remote rename, and that no panel opens. `docs/invariants.md`
  `## Command line` names the command, its `Message::RenameSelectedSavedListTo` mapping, and its
  argument refusals, and `## Saved playlists` names `rename_selected_saved_list` beside
  `rename_list_submitted` as the direct remote route and lists the new tested contract.

**Files touched.** `src/ui/handlers/save_list/manage.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`, `src/main.rs`, `src/repo_hygiene.rs`,
`src/ui/tests/save_list_tests.rs`, `README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With a running player showing Playlists and a saved list's sentinel row selected,
  `nostalgia --rename-list "Commute"` exits 0 and renames that saved list in place: its song ids
  and stored position stay, its Playlists row reads `Commute`, and a later settings write stores
  the `user_playlist=Commute:<ids>` line; the view, selection, playback, and panel state are
  unchanged.
  `nostalgia --rename-list "  Commute  "` trims to the same name, and a casing-only rename such as
  `commute` stores the new casing without creating a second list or a second remote id.
- Against a signed-in, mirrored list, `nostalgia --rename-list "Commute"` sends exactly one Apple
  Music rename for the list's recorded id with the new name; signed out, or for a list never
  mirrored, the local rename happens and no request is sent. A failed remote rename logs its
  failure, leaves the local rename and the moved remote id in place, and still opens no panel.
- `nostalgia --rename-list "Evening Drive"` when another saved list already has that name, a name
  containing `:`, another view, no selection, a library playlist row, and a sentinel whose saved
  list is gone each exit 0 and leave the saved lists, Playlists rows, remote ids, selection,
  panel state, and settings file unchanged.
- `nostalgia --rename-list`, a whitespace-only name, and a name containing a control character
  print the two-line usage error naming `--rename-list` and exit 2; `nostalgia --rename-list
  Morning Drive extra` reports `extra` as an unexpected argument after `--rename-list` and exits 2;
  the listener refuses a wire `rename-list` with no saved list name.
- `nostalgia --help` lists `--rename-list <name>`, `README.md` and `docs/usage.md` name it, and
  `make check` passes.

**Size.** One shared rename helper, one message and dispatch arm, one command variant and three
match arms, one CLI variant, parser, error text and help line, tests for each layer, and doc prose
— a few dozen lines plus tests.

### Delete a saved equalizer preset from the command line with `--delete-preset <name>` (planned 2026-12-11 by the plan role)

**Goal.** The Save preset panel's `Delete` button removes a saved custom equalizer curve, but no
remote command reaches that action: `--save-preset` only toggles the naming panel, and
`--eq-preset` applies a curve. Add `--delete-preset <name>` (wire name `delete-preset`) that
removes the saved custom whose name matches the trimmed argument case-insensitively, exactly as
that `Delete` button does — in stored order, persisting the shortened `eq_custom_preset=` list —
without opening or touching the panel. A name matching no saved custom, a built-in name, and a
colon-bearing name (which no stored name can carry) change nothing and exit 0; the CLI and
listener refuse a missing, blank, or control-character name as their other named commands do.
Deleting the applied custom clears the pick list's `Rename preset…` row but leaves the playing
curve, the `Custom` label, AUTO, `eq_preset=`, and the live sliders untouched. No new setting,
key binding, panel state, or persisted field is added.

**Approach.**

- `src/ui/handlers/save_preset.rs`: extract the removal itself from `delete_preset_submitted`
  into a private `remove_custom_preset(player, name: &str) -> bool` that finds the first
  `custom_eq_presets` entry whose name equals `name` case-insensitively, removes it, clears
  `applied_custom_preset` when it named that entry, and reports whether it removed one. Keep
  `delete_preset_submitted`'s refusals, notes, and panel close, and have it call the helper after
  `naming::checked_name_or_note`. Add
  `pub(in crate::ui) fn delete_preset_by_name(player: &mut WinampPlayer, name: &str) -> Task<Message>`:
  trim `name`, return `Task::none()` for an empty remainder, otherwise call the same helper and
  ignore its result. It never reads or writes `save_preset_open`, `save_preset_name`,
  `save_preset_note`, or `rename_preset_target`, so a stale rename target is left to the existing
  `rename_preset_submitted` stale-target handling.
- `src/ui/message.rs`: add `DeleteNamedPreset(String)` beside `DeletePresetSubmitted`, documented
  as the remote-only request to delete a saved custom by name without the panel.
- `src/ui/mod.rs`: dispatch `Message::DeleteNamedPreset(name)` to
  `handlers::save_preset::delete_preset_by_name(player, &name)`.
- `src/ipc/protocol.rs`: add `Command::DeletePreset(String)` after `EqAuto`; `line()` renders
  `delete-preset <name>`, `message()` returns `Message::DeleteNamedPreset(name.clone())`, and
  `parse_line` routes it through `remainder_argument(trimmed, "delete-preset", "preset name",
  Command::DeletePreset)` beside `open-list`. Update the whole-remainder list in that function's
  comment to name `delete-preset` rather than a hard-coded count, and its error doc to name the
  missing-name and control-character refusal.
- `src/cli.rs`: add `CliAction::DeletePresetArgument(Option<String>)`, a `--delete-preset` arm
  beside `--save-preset`, and `delete_preset_action` modelled on `open_list_action` (trim; refuse
  an empty or control-character value; `extra_or`). Add `delete_preset_argument_text` in the
  same two-line shape as `open_list_argument_text`, naming the flag and `preset name`, and add a
  `--delete-preset <name>` line to `HELP_TEXT`'s remote block.
- `src/main.rs`: print `cli::delete_preset_argument_text(&value)` for the new `CliAction` variant
  and exit 2, as the `OpenListArgument` arm does.
- Tests. `src/ipc/tests.rs`: add `Command::DeletePreset("My Studio".to_string())` to
  `every_command_parses_back_from_its_wire_line`, its mapping assertion to
  `each_command_maps_to_its_player_message`, and a remainder-parsing test mirroring the
  `open-list` one: bare and whitespace-only `delete-preset` refuse a missing preset name, a name
  with a control character refuses, and `"  delete-preset  My Studio \n"` parses to that name.
  `src/cli.rs`: add `--delete-preset "My Studio"` to `remote_flags_parse_to_their_commands`, a
  trim/refusal test beside `open_list_takes_one_non_blank_name`, the error text's two lines and
  flag/value spellings, and an `ExtraArgument` case for `["--delete-preset", "Rock", "extra"]`
  in `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`; the existing
  `the_parser_and_help_text_name_the_same_flags` and `the_readme_documents_the_cli_flags` cover
  the new help and README spellings. `src/ui/tests/delete_preset_tests.rs` (existing module):
  `delete_named_preset_removes_the_matching_custom_in_place` dispatches
  `Message::DeleteNamedPreset("  my studio  ")` with two saved customs and asserts only the
  matching entry is gone, the other keeps its curve and position, the panel stays closed, and
  `applied_custom_preset` is unchanged when another custom is applied;
  `delete_named_preset_clears_only_the_applied_name` deletes the applied custom by a different
  casing and asserts `applied_custom_preset` is cleared while the shared state's curve and preset
  selection are unchanged; `delete_named_preset_is_a_no_op_for_neither_entry_nor_panel` dispatches
  an unknown name, a built-in name, a blank name, and a colon name and asserts every saved custom
  and every panel field is unchanged.
- Docs. `README.md` and `docs/usage.md` add `--delete-preset <name>` to their remote flag runs.
  `docs/usage.md`'s command line section describes the trim/case-insensitive saved-custom match,
  the stored-order removal and persisted shortened list, the cleared `Rename preset…` row when
  the applied custom is deleted with its curve and settings left alone, the silent no-op for an
  unknown, built-in, or unstoreable name, and that no panel opens; its preset-panel prose notes
  the remote route beside the `Delete` button. `docs/invariants.md` `## Save preset panel` gets a
  bullet for `delete_preset_by_name` sharing `remove_custom_preset` (panel untouched,
  case-insensitive match, stored-order removal, applied-name clear, unknown/built-in/unstoreable
  no-op) and **Pinned by** entries for the three `delete_named_preset_*` tests; `## Command line` names the remainder
  command, its `Message::DeleteNamedPreset` mapping, and the missing-name/control-character
  refusal.

**Files touched.** `src/ui/handlers/save_preset.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`, `src/main.rs`,
`src/ui/tests/delete_preset_tests.rs`, `README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With a running player holding saved customs `My Studio` and `Morning Drive`,
  `nostalgia --delete-preset "my studio"` exits 0 and the saved list holds only `Morning
  Drive`, in its original stored position; after a relaunch the settings file no longer holds
  `My Studio`'s `eq_custom_preset=` line and the other saved customs still do. The equalizer
  panel's open flag, the panel's typed name and note, and the `Save preset…` pick-list row are
  unchanged by the command.
- Deleting the applied custom clears the pick list's `Rename preset…` row, while the shared
  state's preamp, ten band gains, preset selection, and the `Custom` label stay exactly as they
  were; deleting a custom that is not applied leaves `applied_custom_preset` and the rename row
  as they were.
- `nostalgia --delete-preset "Rock"`, an unknown name, and a name containing `:` each exit 0 and
  leave `custom_eq_presets`, the panel, and every equalizer setting unchanged.
  `nostalgia --delete-preset` and a whitespace-only or control-character name print the two-line
  usage error naming `--delete-preset` and exit 2; `nostalgia --delete-preset Rock extra`
  reports `extra` as an unexpected argument after `--delete-preset` and exits 2; the listener
  refuses a wire `delete-preset` with no preset name and accepts `delete-preset Morning Drive`.
- `nostalgia --help` lists `--delete-preset <name>`, `README.md` and `docs/usage.md` name it, and
  `make check` passes.

### Save a stream URL from the command line with `--bookmark <url>` (planned 2026-12-11 by the plan role)

**Goal.** A stream URL becomes a saved bookmark only through the Play URL panel's `Bookmark`
button; `--play-url <url>` plays a URL and `--bookmarks` only toggles the BOOKMARKS panel, so a
script cannot add a bookmark. Add `--bookmark <url>` (wire `bookmark <url>`) that appends the
trimmed URL to the saved stream bookmarks exactly as the panel's `Bookmark` button saves it, using
the same `apple_music::playable_url_refusal` validation and the same duplicate rule. It opens no
panel, plays nothing, changes no panel's box/item/note, and adds no setting, chord, or persisted
field; the existing shared save point writes the new list. A blank or control-character URL is
the CLI's own usage error; a URL the play seam refuses or one already saved is a well-formed
command the player ignores without an error.

**Approach.**

- `src/ui/handlers/play_url.rs`: factor the panel button's save core out of `bookmark_url` into a
  private helper taking the player and the raw URL, trimming it, and returning a small private
  outcome (`Saved`, `Blank`, `Refused(String)`, `Duplicate`). It keeps the panel's current rules:
  blank, a `playable_url_refusal` wording, and an already-saved URL change nothing, otherwise the
  URL is appended to `WinampPlayer::bookmarks` in saved order. `bookmark_url` keeps its
  `play_url_open` guard and maps the outcome to the existing notes (`PLAY_URL_EMPTY_NOTE`, the
  seam's wording, `BOOKMARK_DUPLICATE_NOTE`, `BOOKMARK_SAVED_NOTE`) while keeping the panel open.
  Add `pub(in crate::ui) fn bookmark_stream_url(player: &mut WinampPlayer, url: &str) ->
  Task<Message>` that calls the helper and returns `Task::none()` for every outcome; it never reads
  or writes `play_url_open`, `play_url_url`, `play_url_note`, `play_url_epoch`, `bookmarks_open`,
  `last_play_url`, or playback state, so it works with any panel open or closed.
- `src/ui/message.rs`: add `BookmarkStreamUrl(String)` beside `BookmarkUrl`, documented as the
  remote-only save of a trimmed stream URL that validates and de-duplicates like the panel
  button, leaves every panel's state alone, plays nothing, and schedules no work.
- `src/ui/mod.rs`: dispatch `Message::BookmarkStreamUrl(url)` to
  `handlers::play_url::bookmark_stream_url(player, &url)` beside the `Message::BookmarkUrl` arm.
- `src/ipc/protocol.rs`: add `Command::Bookmark(String)` beside `Command::Bookmarks`; `line()`
  renders `format!("bookmark {url}")`, `message()` returns
  `Message::BookmarkStreamUrl(url.clone())`, and `parse_line` routes it through
  `remainder_argument(trimmed, "bookmark", "URL", Command::Bookmark)` before the one-word
  grammar, so the whole remainder is the URL with the same missing-URL and control-character
  refusals as `play-url`. Name `bookmark` in the remainder-command and error doc lists, and note
  that `remainder_argument` requires whitespace after the name, so the one-word `bookmarks` toggle
  still parses as `Command::Bookmarks` while `bookmark <url>` takes the remainder.
- `src/cli.rs`: add `CliAction::BookmarkArgument(Option<String>)` beside `PlayUrlArgument`, a
  `--bookmark` arm beside `--play-url` returning `bookmark_action`, a `bookmark_action` modelled
  on `play_url_action` (trim; refuse blank or a control character; then `extra_or`) building
  `Command::Bookmark`, and a `bookmark_argument_text` with `--bookmark needs a URL` /
  `--bookmark takes one non-blank URL with no control characters, not {value:?}`. Add
  `--bookmark <url>` beside `--play-url <url>` in `HELP_TEXT`'s remote block.
- `src/main.rs`: print `cli::bookmark_argument_text(&value)` and exit 2 for the new argument
  variant, as the `PlayUrlArgument` arm does.
- Tests. `src/ipc/tests.rs`: add `Command::Bookmark("https://radio.example/live".to_string())` to
  `every_command_parses_back_from_its_wire_line`, its mapping to `Message::BookmarkStreamUrl` in
  `each_command_maps_to_its_player_message`, and a remainder test mirroring `play-url`: `bookmark`
  alone and whitespace-only refuse `bookmark needs a URL`, a URL with a control character refuses
  `bookmark takes a URL with no control characters`, `"  bookmark  https://radio.example/live \n"`
  parses to the trimmed URL, `bookmarks` still parses as `Command::Bookmarks`, and `bookmarkx` is
  unknown. `src/cli.rs`: add `--bookmark "https://radio.example/live"` to
  `remote_flags_parse_to_their_commands`, add trim/missing/blank/control-character cases beside
  the `--play-url` tests, add an `ExtraArgument` case for `["--bookmark", "https://radio.example/
  live", "extra"]`, add `--bookmark <url>` to `help_text_names_every_flag_and_variable`, and add a
  `bookmark_argument_text` test. `src/ui/tests/bookmark_tests.rs`: a fresh player with no panel
  open dispatches `Message::BookmarkStreamUrl("  https://radio.example/live  ")` and gains the
  trimmed URL once, schedules no work, opens neither the Play URL nor BOOKMARKS panel, and leaves
  the box, notes, last-played URL, and playback unchanged while the settings store's next snapshot
  carries the new bookmark; a second dispatch of the same URL, a blank, and an
  `http://example.com/live` URL each change nothing and write no snapshot; dispatching while the
  Play URL panel is open (with a typed box and note) leaves both in place; and dispatching the
  command's `message()` through the player's update adds the bookmark, pinning the wire-to-message
  route. `src/repo_hygiene.rs`'s `the_readme_documents_the_cli_flags` derives its list from
  `HELP_TEXT`, so it passes once the README names the flag.
- Docs. `README.md`'s remote flag list gains `--bookmark <url>` beside `--play-url <url>`;
  `docs/usage.md`'s `## Remote control` list gains it, and the Stream bookmarks prose says the
  remote flag appends the trimmed URL without opening the Play URL or BOOKMARKS panel or playing,
  and that a blank, play-refused, or already-saved URL changes nothing; `docs/invariants.md`'s
  `## Stream bookmarks` gains a bullet for the shared save core and `bookmark_stream_url` (seam
  validation, duplicate refusal, panels and playback untouched) with its **Pinned by** test
  names.

**Acceptance criteria.**

- With the player showing any view and no panel open, `nostalgia --bookmark "  https://radio.example/live  "`
  exits 0; the player's saved bookmarks gain `https://radio.example/live` once, in saved order,
  the settings file gains one `bookmark=https://radio.example/live` row, no panel opens, nothing
  plays, and `last_play_url` is unchanged.
- `nostalgia --bookmark "https://radio.example/live"` repeated after that URL is saved, with
  `--bookmark "http://example.com/live"`, and with `--bookmark "https://127.0.0.1/live"` each exit
  0, leave the bookmark list and settings file unchanged, and open or alter no panel.
- With the Play URL panel open on a typed URL and the BOOKMARKS panel previously open or closed,
  `nostalgia --bookmark "https://other.example/live"` adds that bookmark while the Play URL box,
  its note, `play_url_open`, and `bookmarks_open` stay exactly as they were, and the next panel
  render shows the new bookmark without other changes.
- `nostalgia --bookmark`, a whitespace-only URL, and a URL containing a control character print
  the two-line usage error naming `--bookmark` and exit 2; `nostalgia --bookmark
  https://radio.example/live extra` reports `extra` as an unexpected argument after `--bookmark`
  and exits 2; the listener refuses a bare `bookmark` and a `bookmark` URL with a control
  character, accepts `bookmark https://radio.example/live`, and still parses `bookmarks` as the
  panel toggle.
- `nostalgia --help` lists `--bookmark <url>`, `README.md` and `docs/usage.md` name it, and
  `make check` passes.

**Size.** One shared save core and one remote handler, one message and dispatch arm, one command
variant and three match arms, one CLI variant, parser, error text and help line, tests for each
layer, and doc prose — a few dozen lines plus tests.

**Size.** One command variant, three match arms, one handler helper plus a small remote wrapper,
four test additions plus the new CLI test, and doc prose — a few dozen lines.

## Done

### Vendor and register the pixel faces the chrome's text will render in (part 1/4 of the pixel-font split) (planned 2026-10-30 by the plan role) — done 2026-10-30 by the feature role

**Goal.** Every label the app draws renders in iced's default face (the system sans;
`grep -rn '\.font(\|Font::' src/` finds none set in production — the only `Font` in
`src/` is `layout_capture.rs`'s `Font::default()`), so the chrome has none of the
bitmap-text look `winamp-screenshots/`'s captures and `docs/screenshots/`'s mockups
both show. This part vendors the faces and builds the seam so the later parts
(parts 2/4, 3/4, 4/4) can adopt them control by control; it changes nothing visible.

**Ground truth verified this run (2026-10-30) through `layout_capture::headless_renderer()`.**

1. iced 0.14 registers embedded bytes via `iced::application(...).font(impl
   Into<Cow<'static, [u8]>>)` (`iced-0.14.0/src/application.rs:234`), resolves them
   app-side through `Compositor::load_font` into the process-wide
   `iced_graphics::text::font_system()` (`iced_graphics-0.14.0/src/compositor.rs:69`)
   — the same system the headless test renderer uses, so tests see the shipped faces.
2. The renderer's default-font parameter is the same seam `.default_font` uses:
   `Headless::new(Font::with_name("Tiny5"), ...)` makes a `Font::default()` text
   resolve to Tiny5 (probed: `▶` without `.font()` drew width 8.0, crisp) — part
   4/4 builds its catch-all on this.
3. Per-glyph fallback exists and never draws tofu: a glyph the named face lacks
   falls back to a system face (probed: `▶` with `Font::with_name("Silkscreen")`
   drew the fallback's anti-aliased run, width 12.3, 24 colors). Adopting the faces
   cannot blank a glyph; the shape-glyph swaps below, done for crispness, are not
   forced by tofu risk.
4. On the 8-px grid (only multiples of 8 are crisp — sizes 14/18 produced 15–18
   blended colors in the earlier run's probe), the vendored faces measure:
   Silkscreen `H` = 12.0 px advance, `NOSTALGIA` = 100 px at size 16, at most 4
   distinct colors; Tiny5 `▶`=8.0, `◀`=8.0, `■`=10.0, `✕`=12.0, `–`=10.0, `II`=8.0,
   `□`(U+25A1)=10.0, `≡`(U+2261)=8.0 — each exactly 2 colors. Neither face renders
   `▭` or `⚡`; the parts that draw those buttons substitute `□` and `≡`.
5. Silkscreen kept as the letterform face (squared terminals were the closest
   side-by-side against `winamp-screenshots/winamp-2.x-stack.png`), Tiny5 as the
   shape-glyph face: its covered shapes are crisp where Silkscreen's `▶`/`■`/`✕`
   are not, and adopting it for the few glyph strings avoids any hand-drawn-chrome
   glyph work.

**The bytes are already vendored.** `assets/fonts/{Silkscreen-Regular.ttf,Tiny5.ttf,
OFL.txt,README.md}` landed with this split (README.md records source URLs, copyright
lines, family names, and the probed crispness numbers). Do not re-download; the
implementation has no network dependency.

**Approach.**

1. `src/ui/theme.rs`: beside the palette constants, add
   `pub const UI_FONT_FAMILY: &str = "Silkscreen";`,
   `pub const SHAPE_FONT_FAMILY: &str = "Tiny5";` and the pure helpers
   `pub fn ui_font() -> iced::Font { iced::Font::with_name(UI_FONT_FAMILY) }` and
   `pub fn shape_font() -> iced::Font { iced::Font::with_name(SHAPE_FONT_FAMILY) }`,
   so no view spells a family as a literal.
2. `src/ui/mod.rs`, on the `iced::application(...)` builder beside `.theme(...)`
   (~line 87): `.font(include_bytes!("../../assets/fonts/Silkscreen-Regular.ttf").into())`
   and the Tiny5 bytes beside it (`.font` takes `impl Into<Cow<'static, [u8]>>`,
   which `include_bytes!(...).into()` satisfies; paths in `include_bytes!` are
   file-relative).
   No `.default_font` here — part 4/4 switches the default so intermediate parts
   never re-style unconverted text implicitly.
3. `src/ui/layout_capture.rs`: inside `headless_renderer()`, behind a
   `OnceLock`-guarded helper, load both files' bytes into the global
   `font_system()` the way this run's probe did
   (`iced::advanced::graphics::text::font_system().write().expect(...).load_font(...)`),
   so every capture test can address either face with `Font::with_name` without a
   per-test load, while `Font::default()` texts keep resolving to the system face
   (probed: name-less resolution is unaffected by registration).
4. A seam test in `layout_capture.rs`'s test module proves both faces load through
   `headless_renderer()` and render their probed runs (criteria below).

**Acceptance criteria.**

- A seam test renders `NOSTALGIA` at size 16 with `theme::ui_font()` through
  `headless_renderer()` and pins the fragment width at 100.0, and renders `▶` at
  size 16 with `theme::shape_font()` pinning width 8.0 and exactly 2 distinct
  colors in the pixel capture — losing the vendored bytes or the registration
  fails a test, not just a screenshot.
- No existing test's captured numbers move: registration alone does not re-style
  name-less text (probed), and no view sets a font yet.
- `make check` passes; the summary notes nothing visible changed by design.

**Size.** Two vendored TTFs (already in repo) plus `src/ui/theme.rs`,
`src/ui/mod.rs`, `src/ui/layout_capture.rs` and one test — a few dozen lines. No
new crate; the faces are bytes, not a dependency. Out of scope: a Bold weight
(no view requests weight), and the LCD readout's 7-segment face (`numbers.bmp` —
DSEG7 Classic measured blurred through this stack in the earlier probe; needs its
own plan).

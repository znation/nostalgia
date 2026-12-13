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

### Move the saved-list remainder refusal tests out of `src/ipc/tests/remainder_commands.rs` into a focused `remainder_list_commands.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ipc/tests/remainder_commands.rs` (867 lines, 24 tests) still holds five command
families in one module: media/URL (`play-url`, `bookmark`, `delete-bookmark`), saved-list names
(`open-list`, `play-list`, `rename-list`, `save-list-as`, and the seven `add-…-to-list` flags),
presets, settings (`set-note`, `set-title-format`, `set-skin`, `set-output-device`), and search.
The saved-list family is the largest — 11 of the 24 tests, roughly 400 lines — and each test is a
self-contained remainder-argument refusal. Move those 11 tests verbatim into a new sibling
`src/ipc/tests/remainder_list_commands.rs`, leaving the parent at about 470 lines and the new
module at about 400. No production code and no test logic changes.

**Ground truth verified this run.** The eleven tests sit in three contiguous runs in source order:
(1) the `` // `open-list` takes `` comment through the closing brace of
`a_play_list_line_without_a_name_is_refused`, between
`a_bookmark_with_an_embedded_control_character_is_refused` and the `` // `delete-bookmark` takes ``
comment; (2) the `` // `rename-list` takes `` comment through the closing brace of
`a_save_list_as_line_without_a_name_is_refused`, between
`a_delete_bookmark_line_without_a_url_is_refused` and the `` // `save-preset-as` takes `` comment;
and (3) the `` // `add-to-list` takes `` comment through the closing brace of
`an_add_group_to_list_line_without_a_name_is_refused`, between
`a_delete_preset_line_without_a_name_is_refused` and the `` // A search query takes `` comment.
The eleven in source order: `an_open_list_line_without_a_name_is_refused`,
`a_play_list_line_without_a_name_is_refused`, `a_rename_list_line_without_a_name_is_refused`,
`a_save_list_as_line_without_a_name_is_refused`, `an_add_to_list_line_without_a_name_is_refused`,
`an_add_current_to_list_line_without_a_name_is_refused`,
`an_add_all_to_list_line_without_a_name_is_refused`,
`an_add_album_to_list_line_without_a_name_is_refused`,
`an_add_artist_to_list_line_without_a_name_is_refused`,
`an_add_list_to_list_line_without_a_name_is_refused`, and
`an_add_group_to_list_line_without_a_name_is_refused`. Each carries its own `//` comment; none
defines or calls a local helper, constant, macro, or fixture — the bodies use only `parse_line`,
`Command`, and plain arrays and strings reached through `use super::*;`. `src/ipc/tests.rs` declares
`mod remainder_commands;` between `mod failure_reports;` and `mod socket_path;`. Both
`src/ipc/tests.rs` and `src/ipc/tests/remainder_commands.rs` are unchanged between commit
`78941700e` and `main` (`git diff --stat` shows only `docs/invariants.md` changed there), and
`main` still carries the ten `remainder_commands.rs` bullets in `docs/invariants.md`.

**Approach and files.**

1. Create `src/ipc/tests/remainder_list_commands.rs`: a `//!` doc naming the subject (the
   saved-list commands whose value is the whole remainder of the line: `open-list`, `play-list`,
   `rename-list`, `save-list-as`, and the seven `add-…-to-list` variants), then `use super::*;`,
   then the eleven tests in source order with their `//` comments, `#[test]` attributes, inputs,
   and assertions unchanged.
2. `src/ipc/tests/remainder_commands.rs`: cut the three runs described above, leaving one blank
   line where each run was, so the surviving tests keep their order, comments, and the module doc
   they have today.
3. `src/ipc/tests.rs`: register `mod remainder_list_commands;` immediately after
   `mod remainder_commands;`, keeping one declaration per line in alphabetical order.
4. `docs/invariants.md`: in the `## Command line` section's `Pinned by` list, retarget the three
   bullets naming `an_open_list_line_without_a_name_is_refused`,
   `a_play_list_line_without_a_name_is_refused`, and
   `a_rename_list_line_without_a_name_is_refused` from
   `(in `src/ipc/tests/remainder_commands.rs`)` to
   `(in `src/ipc/tests/remainder_list_commands.rs`)`; leave the other seven bullets that name
   `remainder_commands.rs` tests unchanged.

**Acceptance criteria.**

- `src/ipc/tests/remainder_list_commands.rs` defines exactly the eleven tests listed above, each
  with its original comment, `#[test]`, inputs, and assertions; it defines no other test.
- `src/ipc/tests/remainder_commands.rs` defines none of the eleven and still defines
  `a_delete_bookmark_line_without_a_url_is_refused`, `a_save_preset_as_line_without_a_name_is_refused`,
  `a_delete_preset_line_without_a_name_is_refused`, `a_set_note_line_without_a_note_is_refused`,
  `a_search_line_without_a_query_is_refused`, and the other tests it defines today besides the
  eleven moved.
- Test discovery lists each moved test once under `ipc::tests::remainder_list_commands` with its
  original leaf name; `make test-one TEST=remainder_list_commands` runs them and passes; the tests
  that stay still run and pass, e.g.
  `make test-one TEST=a_search_line_without_a_query_is_refused` and
  `make test-one TEST=a_delete_bookmark_line_without_a_url_is_refused`.
- In `docs/invariants.md`, each of the three moved test names has exactly one `Pinned by` bullet,
  and that bullet's path reads `src/ipc/tests/remainder_list_commands.rs`; the bullets naming
  `a_set_title_format_line_without_a_format_is_refused`,
  `a_set_output_device_line_without_a_device_is_refused`,
  `a_play_url_line_without_a_url_is_refused`, `a_bookmark_line_without_a_url_is_refused`,
  `a_bookmark_with_an_embedded_control_character_is_refused`,
  `a_search_line_without_a_query_is_refused`, and `a_set_skin_line_without_a_path_is_refused`
  still read `src/ipc/tests/remainder_commands.rs`.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, test logic, and
  screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/invariants.md` for `remainder_list_commands` and each moved test name: the only archive hits
are the two landed plans that created `remainder_commands.rs` by moving refusals out of
`src/ipc/tests.rs`; no Planned or Done entry splits that module further, and no
`remainder_list_commands` module exists. The unmerged changes touch other files — `feature-2` the
skin color tables (`src/skin/`), the pending `ffa82cc` plan change appends only a
`browse_play_add_tests.rs` split entry to `PLANS.md`, and an unmerged `bugfix-3` branch only
`BUGS*.md` — none edits `src/ipc/`. Out of scope: the media/URL, preset, settings, and search remainders that
stay in `remainder_commands.rs`.

**Size.** About 400 lines of tests and comments moved verbatim, one module doc and declaration, and
three one-line path updates in `docs/invariants.md` — no production code, no test logic, and no
fixture change.

## Done

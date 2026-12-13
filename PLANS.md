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

### Split the wire-field normalization helpers out of `src/apple_music/rest/wire/mapping.rs` into a focused `mapping/fields.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/rest/wire/mapping.rs` (334 lines, no inline test module, no `docs/`
full-path pin) mixes two subjects: the six `impl Resource` methods that turn a decoded resource
into a library model value, and the nine private helpers below them that turn one raw wire field
into the model's "source supplied none" sentinel or reject it. Move the helpers into a new child
`src/apple_music/rest/wire/mapping/fields.rs`, leaving the parent focused on the resource-to-model
mapping. No signature, body, doc comment, visibility outside the module tree, or behavior changes.

**Ground truth verified this run.** The helper block is contiguous from `artwork_url` through
`required_name`: `artwork_url`, `content_rating_from`, `positive_position`, `duration_millis`,
`release_year`, `artist_or_empty`, `primary_genre`, `required_id`, and `required_name`. The six
`impl Resource` methods above it are `is_library_album`, `is_song`, `into_artist`, `into_album`,
`into_playlist`, and `into_song`; each helper is called only from those methods, and no caller
outside `mapping.rs` names one. `src/apple_music/rest/wire.rs` declares `mod mapping;` and its
`Artwork` type and field docs mention the helpers by backticked path.

**Callers that must keep resolving unchanged.** Every production caller reaches the helpers only
through `Resource::into_artist`/`into_album`/`into_playlist`/`into_song`, and every test drives
those methods through `RestLibrary`. No test imports a helper directly. `docs/invariants.md` cites
item paths such as `Resource::into_album`, never the source file path, so its pins stay correct.

**Approach.**

1. Create `src/apple_music/rest/wire/mapping/fields.rs` with a `//!` doc naming its subject: how an
   absent, blank, or unusable wire field becomes the model's sentinel, and why a blank id or name
   is rejected. Move the nine helpers into it verbatim — signature, body, doc comment, and
   attributes unchanged — changing only each `fn` to `pub(super) fn` so the parent can call it.
   Give the child the imports it needs: `use super::super::Artwork;` for `artwork_url`,
   `use super::super::super::AppleMusicError;` for the two validators, and
   `use crate::library::ContentRating;`.
2. In `src/apple_music/rest/wire/mapping.rs`, delete the nine helper definitions and add
   `mod fields;` plus `use fields::{artist_or_empty, artwork_url, content_rating_from,
   duration_millis, positive_position, primary_genre, release_year, required_id, required_name};`.
   Keep the six `impl Resource` methods, the `Resource` and `AppleMusicError` imports, and the
   module `//!` doc; narrow the library import to `Album, Artist, Playlist, Song` because
   `ContentRating` is now only named in the child.
3. In `src/apple_music/rest/wire.rs`, update the three field-doc mentions so they name the new
   path: `mapping::fields::primary_genre`, `mapping::fields::release_year`, and
   `mapping::fields::artwork_url`.

**Files touched.** `src/apple_music/rest/wire/mapping/fields.rs` (new),
`src/apple_music/rest/wire/mapping.rs` (edited), `src/apple_music/rest/wire.rs` (three doc lines),
`PLANS.md`.

**Acceptance criteria.**

- `src/apple_music/rest/wire/mapping.rs` defines the six `impl Resource` methods, `mod fields;`, and
  the `use fields::{…}` list; it defines none of the nine helper functions.
- `src/apple_music/rest/wire/mapping/fields.rs` defines exactly those nine helpers as
  `pub(super) fn`, with the signatures, bodies, and doc comments they have today.
- `make test-one TEST=release` runs `release_date_maps_to_the_song_year`,
  `release_date_absent_or_malformed_maps_to_no_year`, and `get_all_albums_maps_the_release_year`,
  and each passes; `make test-one TEST=artwork` runs the four artwork tests and each passes;
  `make test-one TEST=nameless` and `make test-one TEST=blank_artist_id` each run their helper
  rejection tests and pass.
- `make check` exits 0, including clippy and the rustdoc build. No test body, docs file, screenshot,
  or other production file changes; `git grep -n -F 'wire/mapping.rs' -- docs` still returns no
  hit.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, and `BUGS-FIXED.md` for
`wire/mapping`, `mapping.rs`, `fallback helper`, and `fields.rs`: the archive mentions
`mapping.rs` only as a file earlier feature entries edited, and no planned or open entry splits
it. The waiting save-preset, protocol-values, and docking splits touch other files, so this split
is independent of all of them. Out of scope: changing any helper's behavior or error text,
touching `Resource` or `Artwork`, and moving any `impl Resource` method.

**Size.** About 125 lines of helpers and their doc comments move unchanged into the child, and the
parent loses that block while gaining one `mod` line and one `use` line. No production logic or
test body changes.

### Split the Jump to File match-row builders out of `src/ui/views/jump_file.rs` into a focused `jump_file/rows.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/views/jump_file.rs` (357 lines) holds the overlay view and its constants, the
small highlight/label/style helpers, and the cached match-row builders that draw one row per
matching title. Move the row builders into a new child `src/ui/views/jump_file/rows.rs`, leaving
the parent focused on the panel's view and its small pure helpers. No behavior, signature, test,
or docs file changes; only doc-comment link targets in the parent are retargeted so rustdoc still
resolves.

**Ground truth verified this run.** In source order the row machinery is `RowLabel` and its
`text` impl, `MatchRowKey`, `match_row`, and `match_rows`. `match_row` is called only by
`match_rows`; `RowLabel` is used only inside `match_rows`; `MatchRowKey` is built and read by
them. `match_rows` is the only moved item the parent calls (from `view_jump_file_overlay`'s
`LazyRow` closure). The parent keeps `MatchListKey` and `query_hash` because the view builds the
list key and fills its private fields; the child may read those fields and the parent-private
`MATCH_LIST_BUILDS`/`MATCH_ROW_BUILDS` statics because a descendant can reach an ancestor's
private items. `jump_file_row_label` stays in the parent and keeps bumping `LABEL_BUILDS`, so
that counter and `label_build_count` do not move.

Two parent doc comments name items whose path changes. `jump_file_row_style`'s doc links
`theme::row_highlight()` and `theme::playing_row_text()`, and the parent no longer uses `theme`
in code once `match_rows` moves, so those links become `crate::ui::theme::row_highlight()` and
`crate::ui::theme::playing_row_text()`. `view_jump_file_overlay`'s doc links `[`MatchRowKey`]`,
which moves, so it becomes `[`MatchRowKey`](rows::MatchRowKey)`; the sibling `rows` module is
reachable from the parent for path resolution. The matching module's
`[`MatchListKey`](super::MatchListKey)` link needs no change because `MatchListKey` stays in the
parent.

**Callers that must keep resolving unchanged.** `src/ui/views/tests/jump_file.rs` imports
`match_list_build_count` and `match_row_build_count` from `super::super::jump_file::` and drives
the rows only through `view_jump_file_overlay`; both stay in the parent. `src/ui/views/mod.rs`
re-exports `view_jump_file_overlay`, `jump_file_row_label`, and `jump_file_row_style` from
`jump_file`, and `src/ui/views/jump_file/matching.rs` doc-links
`[`MatchListKey`](super::MatchListKey)`, which stays in the parent, so that link needs no edit.
`docs/invariants.md` names `MatchListKey`, `MatchRowKey`, and `view_jump_file_overlay` in prose,
never the source path, and `git grep -F 'src/ui/views/jump_file.rs' -- ':!PLANS*' ':!BUGS*'`
returns no hit.

**Approach.**

1. Create `src/ui/views/jump_file/rows.rs` with a `//!` doc naming its subject (the cached match
   rows: their labels, keys, and builders). Give it the imports the moved block needs: `Cell`,
   `Rc`, `Arc`, iced's `Element`, `Length`, `Button`, `Column`, and `Text`,
   `crate::ui::{Message, theme}`, `super::super::browse::rows::LazyRow`, and from the parent
   `super::{JUMP_FILE_LIST_PADDING, JUMP_FILE_ROW_HEIGHT, JUMP_FILE_ROW_SPACING, MatchListKey,
   PANEL_TEXT_SIZE, jump_file_highlighted, jump_file_matches, jump_file_row_label,
   jump_file_row_style}`; under `#[cfg(test)]` also `use super::{MATCH_LIST_BUILDS,
   MATCH_ROW_BUILDS};`. Move `RowLabel` and its impl, `MatchRowKey`, `match_row`, and `match_rows`
   verbatim with their doc comments and bodies. Make `match_rows` `pub(super)` so the parent can
   call it; leave `RowLabel`, `MatchRowKey`, and `match_row` private.
2. In `src/ui/views/jump_file.rs`, delete those four items. Add `mod rows;` beside `mod
   matching;` and `use self::rows::match_rows;`. Narrow the now-unused imports: iced to
   `{Element, Length, widget::Scrollable}`, `crate::ui` to `{Message, style}`, and the sibling
   import to `{chrome_text_input, labeled_button}`. Retarget the parent's doc links as described
   above: `jump_file_row_style`'s two `theme` links to `crate::ui::theme::…` and
   `view_jump_file_overlay`'s `MatchRowKey` link to `rows::MatchRowKey`. Keep `MatchListKey`,
   `query_hash`, the three counter statics and their accessors, `jump_file_highlighted`,
   `jump_file_row_label`, `jump_file_row_style`, the constants, and `view_jump_file_overlay`.
3. `PLANS.md`: move this entry to Done when the change is built.

**Files touched.** `src/ui/views/jump_file/rows.rs` (new), `src/ui/views/jump_file.rs`, `PLANS.md`.

**Acceptance criteria.**

- `src/ui/views/jump_file/rows.rs` defines exactly `RowLabel` with its impl, `MatchRowKey`,
  `match_row`, and `match_rows`; the parent defines none of them, declares `mod rows;`, and
  imports `match_rows`. `MatchListKey`, `query_hash`, the three counters and their accessors, the
  label/style helpers, and `view_jump_file_overlay` stay in the parent. No `rows/mod.rs` is
  created.
- `match_rows` is `pub(super)`; `RowLabel`, `MatchRowKey`, and `match_row` stay private to the
  child. The parent has no unused import (the `theme` and `PANEL_TEXT_SIZE` imports are gone from
  it and present in the child), and every existing path in `src/ui/views/mod.rs` and
  `src/ui/views/tests/jump_file.rs` resolves without an edit.
- `make test-one TEST=jump_file` runs the Jump to File view tests and passes, including
  `the_match_list_reuses_its_rows_until_the_filter_or_highlight_changes`,
  `a_moved_highlight_rebuilds_only_the_rows_whose_highlight_changed`,
  `a_shared_highlight_reuses_every_row_on_a_highlight_move`, and
  `empty_and_no_match_lists_have_their_own_wording`.
- `make check` exits 0, including clippy and the rustdoc build; the moved doc links to
  `LazyRow`, `MatchRowKey`, `jump_file_highlighted`, and `jump_file_row_style` resolve from the
  child, and the parent's retargeted `crate::ui::theme::…` and `rows::MatchRowKey` links resolve.
- No test body, `docs/usage.md`, `docs/invariants.md`, screenshot, or other production file
  changes beyond the two parent doc-comment links; `git grep -n -F 'src/ui/views/jump_file.rs' --
  ':!PLANS*' ':!BUGS*'` still returns no hit.

**Dedupe and scope.** The finished matching split moved the title filter into
`jump_file/matching.rs` and explicitly left this row machinery in the parent; no planned or
pending entry moves it now. Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/` for `jump_file/rows`, `rows.rs`, `MatchRowKey`, `RowLabel`, `match_row`, and `match_rows`:
the only hits are that finished entry's out-of-scope list. The pending mapping-fields split
touches `src/apple_music/rest/wire/`, and the waiting protocol-values and docking plans touch
`src/ipc/protocol/` and `src/ui/handlers/window/`, so this split is independent of all of them.
Out of scope: moving `MatchListKey`, `query_hash`, the build counters, the label/style helpers,
the view, or any test, and editing docs files.

**Size.** About 125 lines (four items with doc comments) move unchanged into the child. The
parent loses that block and three narrow imports, and gains one `mod` line and one `use` line; it
drops from 357 to roughly 235 lines. No production logic, test body, or docs claim changes.

## Done

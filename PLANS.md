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

## Done

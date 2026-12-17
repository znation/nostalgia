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

### Retire the `no-fake` validation gap with a shared gated-operation fake in `src/test_support` (planned 2026-12-17 by the steward role)

**Goal.** Eight Fixed entries in BUGS-FIXED.md carry the `no-fake` validation gap — a fix had to
build a fake or shim that did not exist to confirm the bug. It is the second-largest non-`none`
tag (`grep -sohE 'gap:[*]{0,2} ?[a-z-]+' BUGS.md BUGS-FIXED.md | sed -E 's/^gap:[*]{0,2} ?//' |
sort | uniq -c` reads 45 `none`, 43 `unclear-invariant`, 8 `no-fake`, 7 `real-run-needed`,
7 `no-repro`, 7 `no-observability`). The largest, `unclear-invariant`, already has retirement
infrastructure — `docs/invariants.md` (88 `## ` sections) plus the
`every_pinned_by_entry_names_a_test_its_file_defines` / `every_invariant_section_has_a_pinned_by_list`
scans in `src/repo_hygiene/invariants.rs` — and was promoted twice; this plan does not re-touch it.
`no-fake` has none. Four of its eight carriers share one shape — confirm an in-flight operation by
holding it open on a test-controlled gate and watching the work queued behind it:

- "A Stop, Pause, or volume change is not handled while a Play or device-switch preview download
  is in flight" (BUGS-FIXED.md:282) — a fetch fake that blocks on a channel.
- "A Stop, Pause, or volume change is not handled while a preload download is in flight"
  (BUGS-FIXED.md:317) — the same channel-blocking fetch fake.
- "A browse level's cache write can freeze iced's update thread on a contested lock or a wedged
  fsync" (BUGS-FIXED.md:420) — "a blocking writer injection the suite did not have."
- "A `SetDevice` whose named output-device open wedges leaves the audio worker stuck"
  (BUGS-FIXED.md:483) — "an injected hanging open, a seam that did not exist."

The entered/release gate pattern that closes this shape is proven but rebuilt ad hoc in three test
modules, because `src/test_support` has no shared version: `GatedAudio`
(`src/apple_music/tests/fixtures.rs:139`, fields `entered`/`release`, `pause` blocks on
`release.recv()`), `GatedSongsTransport` (`src/apple_music/rest/tests/whole_library.rs:109`, fields
`started`/`release`), and the `download_in_flight` fetch gate
(`src/audio/tests/download_in_flight.rs`, `download_started`/`release_download` channels).
`src/test_support/mod.rs` re-exports `assertions`, `audio`, `failing_audio`, `fixtures`, `fs`,
`loopback`, `reporter`, and `transport`; none is a timing gate. The remaining four `no-fake`
carriers were each closed by a fix that added its own specific seam and are cited, not re-addressed:
"Streamed audio grows the forward buffer without bound" (1128, `std::io::repeat`), "A device pick
that times out is shown as refused" (1593, `RecordingAudio::set_device_timeout`), "A refused
output-device pick is saved" (1621, a worker-reply fake), and "The preview-URL resolver guard is
bypassed when an HTTP(S) proxy is configured" (3133, a child-process shim).

**Approach.**
- Add one shared gated-operation helper to `src/test_support` (a new `gate` submodule, re-exported
  from `mod.rs`): a small handle holding an `entered` sender and a `release` receiver, with an
  `enter()` that signals entry and a `wait()` that blocks until the test releases it — the exact
  shape `GatedAudio` and the `download_in_flight` fetch gate already use, generalized so any fake
  operation can block on it.
- Pin the helper with a test beside it: a gated operation signals `entered`, blocks until `release`,
  and a second gated call observed while the first is held proves the gate serializes.
- Name the helper in `src/test_support/mod.rs`'s module list so the next in-flight/timeout/wedge
  bug finds it instead of rebuilding a channel gate.
- Rebuild the three ad-hoc gate fakes on the shared helper so the pattern has one home: `GatedAudio`,
  `GatedSongsTransport`, and the `download_in_flight` fetch gate. Each keeps its existing fields,
  visibility, and assertions.

**Files touched.** `src/test_support/` (new `gate` submodule plus the `mod.rs` declaration and
re-export), `src/apple_music/tests/fixtures.rs`, `src/apple_music/tests/transport.rs`,
`src/apple_music/rest/tests/whole_library.rs`, `src/audio/tests/download_in_flight.rs`. No
production code changes; test infrastructure only.

**Acceptance criteria.**
1. A shared gated-operation helper exists in `src/test_support`, re-exported from `mod.rs`, and a
   unit test pins its contract: a gated operation signals `entered`, blocks until `release`, and a
   release unblocks it; a second gated call seen while the first is held proves serialization.
2. `GatedAudio`, `GatedSongsTransport`, and the `download_in_flight` fetch gate are built from the
   shared helper, and the tests that use them (`concurrent_toggles_serialize_on_the_transport_lock`
   and the `download_in_flight` tests) keep their assertions and still pass.
3. `src/test_support/mod.rs`'s module list names the new helper.
4. No production behavior changes; `make check` exits 0.

**Size.** Roughly 150–250 lines including tests: one small helper with its pin test, three ad-hoc
fakes rebuilt on it, and one `mod.rs` line. No design question is left open: the helper's shape
(entered sender + release receiver) is fixed by the three existing gates it generalizes.

### Add a `--print-views` flag that lists the words `--view` accepts and exits (planned 2026-12-17 by the plan role)

**Goal.** `--view <name>` selects one of the browse's eight root lists, and its accepted words are
the `ViewName` keys (`src/ipc/protocol/values.rs`); a script driving the player has to read them
out of `--help`'s inline `--view <all-songs|…|composers>` list or provoke an error to enumerate
them. Add one local diagnostic flag, `--print-views`, that prints every word `--view` accepts — one
per line on stdout, in `ViewName::ALL` order — and exits without opening a window, signing in, or
reading the settings file or contacting a running player, in the same shape as
`--version`/`--help`/`--settings-path` (exit 0 in every outcome; the vocabulary is a compile-time
constant, so the flag has no failure mode and no stderr case). It joins `--settings-path`,
`--print-eq-presets`, and `--print-lists` as the local diagnostic family and is the sibling the
waiting `--print-lists` entry names as out of scope for a later entry.

**Ground truth verified this run.** `ViewName` is a Copy enum of the eight root views with
`pub const ALL: [Self; 8]` and `pub fn key()` returning `all-songs`, `all-albums`,
`recently-added`, `recently-played`, `playlists`, `genres`, `years`, and `composers`
(`src/ipc/protocol/values.rs`); `from_key` is the exact inverse of `key`, and `view_action`
(`src/cli/parse.rs`) routes the `--view` argument through `ViewName::from_key`, so those eight
words are exactly `--view`'s vocabulary — saved list names are not part of it (they open with
`--open-list`). Local-only flags live as `CliAction::PrintVersion`/`PrintHelp`/`PrintSettingsPath`
(`src/cli/mod.rs`), parse arms beside `"--settings-path" => CliAction::PrintSettingsPath`
(`src/cli/parse.rs`), main arms beside each other (`src/main.rs`), and one `local_only` array in
`the_parser_and_wire_protocol_name_the_same_commands` (`src/cli/inventory.rs`). `HELP_TEXT`
(`src/cli/help.rs`) carries a local-flags block beside the `--settings-path` line, and README.md
and docs/usage.md each carry a sentence naming `--version`/`--help`/`--settings-path` as exiting
without opening a window; the doc scans `the_readme_documents_the_cli_flags`,
`the_help_text_documents_the_cli_flags`, and `the_usage_reference_documents_the_cli_flags`
(`src/repo_hygiene/cli_docs.rs`) plus `the_parser_and_help_text_name_the_same_flags`
(`src/cli/inventory.rs`) require every flag named in all three docs. Existing coverage:
`view_takes_one_of_the_eight_root_names` (`src/cli/tests.rs`) round-trips `--view <name.key()>`
for every `ALL` member — deriving the expected words from `key()` itself, so no test pins the
eight literal words in order — and `src/ipc/protocol/values.rs` has no test module. Grepped
PLANS.md, PLANS-DONE.md, BUGS.md, BUGS-FIXED.md, README.md, docs/usage.md, and `src/` for a
view-vocabulary flag (`print-views`, `print_views`, `PrintViews`, "view vocabulary", "accepted
view", "view words"): the only hit is the waiting `--print-lists` entry's out-of-scope sentence
naming `--print-views` as a possible later sibling; no planned, open, or finished entry adds the
flag. The waiting entries share the `local_only` array and the doc scans but no other machinery;
this entry comes later in the queue, so the merges are sequential.

**Approach.**

1. `src/cli/mod.rs`: add `CliAction::PrintViews` beside `PrintVersion`/`PrintHelp`/`PrintSettingsPath`.
2. `src/cli/parse.rs`: a `"--print-views"` arm beside the `--settings-path` arm; no short form,
   no value, following the parser's existing unit-flag handling.
3. `src/main.rs`: a `PrintViews` arm beside the other local-flag arms: print each `ViewName::ALL`
   member's `key()` on its own stdout line and `return Ok(())`. No settings resolution, no window,
   sign-in, socket, or write.
4. `src/cli/inventory.rs`: add `"--print-views"` to the `local_only` array in
   `the_parser_and_wire_protocol_name_the_same_commands`.
5. `src/ipc/protocol/values.rs` (new `mod tests`): pin that `ViewName::ALL`'s `key()`s, in `ALL`
   order, are exactly `all-songs`, `all-albums`, `recently-added`, `recently-played`, `playlists`,
   `genres`, `years`, `composers` — the literal words the flag prints.
6. Docs in the same change: a `HELP_TEXT` line beside the other local flags (`src/cli/help.rs`);
   the README.md Usage sentence that names `--version`/`--help`/`--settings-path` as exiting
   without opening a window; the docs/usage.md local-flag paragraph beside `--settings-path`.

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/main.rs`, `src/cli/inventory.rs`
(one list entry), `src/cli/help.rs`, `src/ipc/protocol/values.rs` (test module only), README.md,
docs/usage.md, and the CLI parse tests.

**Acceptance criteria.**

1. Given any environment, `nostalgia --print-views` prints exactly eight stdout lines —
   `all-songs`, `all-albums`, `recently-added`, `recently-played`, `playlists`, `genres`, `years`,
   `composers`, one word per line in `ViewName::ALL` order — and exits 0. No window, no socket
   contact, no settings read (`NOSTALGIA_SETTINGS_PATH` cannot change the output), and nothing on
   stderr in any outcome.
2. The printed words are exactly `--view`'s accepted vocabulary: the new `values.rs` test pins the
   eight literal words in `ALL` order, the existing `view_takes_one_of_the_eight_root_names`
   round-trip test passes unchanged, and a mistyped `--view` value's nearest-accepted-word error keeps
   naming from the same `ViewName` vocabulary.
3. `parse(&["--print-views"])` yields `CliAction::PrintViews` (test in `src/cli/tests.rs` beside
   the `--settings-path` parse test); the flag takes no value and has no short form, and any trailing
   argument behaves as it does for the existing unit flags — no new argument handling.
4. The vocabulary guards pass with only this change's one `local_only` array entry: the
   parser/wire cross-check, `the_parser_and_help_text_name_the_same_flags`, and the README/help/usage
   doc scans all accept `--print-views`; `--help` lists it.
5. The `--version`, `--help`, `--settings-path`, `--view`, and remote-flag parse tests pass
   unchanged — the change adds one parser arm, one match arm, and one list entry, and touches no
   existing behavior.

**Dedupe and scope.** Grepped the backlog and archives for a view-vocabulary flag: none exists
planned, open, or done; the only mention is the waiting `--print-lists` entry deferring this as a
possible later sibling. The flag reads no state — it prints a compile-time constant vocabulary — so
it rides no settings loader, no wire machinery, and no reply channel, and it is independent of the
waiting entries' settings-file work. Out of scope: saved-list names (the waiting `--print-lists`
entry), the `--sort`/`--sort-desc` field words and `--visualizer` modes (same fixed-vocabulary
pattern, later siblings if wanted), and any change to `--view`'s parsing or error suggestions.

**Size.** Roughly 50–80 lines including tests: one `CliAction` variant, one parse arm, a
three-line main arm, one inventory list entry, one `HELP_TEXT` line, four documentation lines, the
parse test, and the key-pin test — the smallest of the print flags because the vocabulary is a
compile-time constant with no load step and no failure modes. No design question is left open: the
flag name, the eight words, their order, the output channel, and the exit code are all fixed above.

### Add a `--print-sort-fields` flag that lists the words `--sort` and `--sort-desc` accept and exits (planned 2026-12-17 by the plan role)

**Goal.** `--sort <field>` and `--sort-desc <field>` both reorder the showing browse list by one
of six fields, and their accepted words are the `SortField` keys
(`src/ipc/protocol/values.rs`); a script driving the player has to read them out of `--help`'s
inline `--sort <field>` list or provoke an error to enumerate them. Add one local diagnostic flag,
`--print-sort-fields`, that prints every word `--sort`/`--sort-desc` accepts — one per line on
stdout, in `SortField::ALL` order — and exits without opening a window, signing in, or reading the
settings file or contacting a running player, in the same shape as
`--version`/`--help`/`--settings-path` (exit 0 in every outcome; the vocabulary is a compile-time
constant, so the flag has no failure mode and no stderr case). It joins `--settings-path`,
`--print-eq-presets`, `--print-lists`, and `--print-views` as the local diagnostic family and is
the sibling the waiting `--print-views` entry names as out of scope for a later entry.

**Ground truth verified this run.** `SortField` is a Copy enum of the six sort fields with
`pub const ALL: [Self; 6]` and `pub fn key()` returning `name`, `artist`, `album`, `track`,
`length`, and `year` (`src/ipc/protocol/values.rs`); `from_key` is the exact inverse of `key`.
Note the `TrackNumber` key is `track`, not `track-number`, and keys are lowercase — the existing
`sort_flags_carry_the_field_and_direction` test (`src/cli/tests.rs`) already treats `"Artist"` and
`"track-number"` as refused values. `sort_action` (`src/cli/parse.rs`) routes both `--sort` and
`--sort-desc` through `SortField::from_key`, so those six words are exactly the two flags'
shared vocabulary. `sort_flags_carry_the_field_and_direction` round-trips `--sort <field.key()>`
for every `ALL` member — deriving expected words from `key()` itself, so no test pins the six
literal words in order. `src/ipc/protocol/values.rs` has no test module (verified by reading the
file whole). Local-only flags live as `CliAction::PrintVersion`/`PrintHelp`/`PrintSettingsPath`
(`src/cli/mod.rs`), parse arms beside `"--settings-path" => CliAction::PrintSettingsPath`
(`src/cli/parse.rs`), main arms beside each other (`src/main.rs`), and one `local_only` array in
`the_parser_and_wire_protocol_name_the_same_commands` (`src/cli/inventory.rs`). `HELP_TEXT`
(`src/cli/help.rs`) carries a local-flags block beside the `--settings-path` line, and README.md
and docs/usage.md each carry a sentence naming `--version`/`--help`/`--settings-path` as exiting
without opening a window; the doc scans `the_readme_documents_the_cli_flags`,
`the_help_text_documents_the_cli_flags`, and `the_usage_reference_documents_the_cli_flags`
(`src/repo_hygiene/cli_docs.rs`) plus `the_parser_and_help_text_name_the_same_flags`
(`src/cli/inventory.rs`) require every flag named in all three docs. Grepped PLANS.md,
PLANS-DONE.md, BUGS.md, BUGS-FIXED.md, README.md, docs/usage.md, and `src/` for a
sort-vocabulary flag (`print-sort`, `print_sort`, `PrintSort`, "sort vocabulary", "field
words"): the only hits are the waiting `--print-views` entry's out-of-scope sentence naming
`--sort`/`--sort-desc` field words as a possible later sibling and finished Sort-panel entries
about the panel UI, not a flag; no planned, open, or finished entry adds the flag.

**Approach.**

1. `src/cli/mod.rs`: add `CliAction::PrintSortFields` beside `PrintVersion`/`PrintHelp`/`PrintSettingsPath`.
2. `src/cli/parse.rs`: a `"--print-sort-fields"` arm beside the `--settings-path` arm; no short
   form, no value, following the parser's existing unit-flag handling.
3. `src/main.rs`: a `PrintSortFields` arm beside the other local-flag arms: print each
   `SortField::ALL` member's `key()` on its own stdout line and `return Ok(())`. No settings
   resolution, no window, sign-in, socket, or write.
4. `src/cli/inventory.rs`: add `"--print-sort-fields"` to the `local_only` array in
   `the_parser_and_wire_protocol_name_the_same_commands`.
5. `src/cli/tests.rs` (new test beside `sort_flags_carry_the_field_and_direction`): pin that
   `SortField::ALL`'s `key()`s, in `ALL` order, are exactly `name`, `artist`, `album`, `track`,
   `length`, `year` — the literal words the flag prints, including `track` for `TrackNumber`.
   The pin lives in `src/cli/tests.rs`, not a new `values.rs` test module, so it does not collide
   with the waiting `--print-views` entry's `values.rs` test module.
6. Docs in the same change: a `HELP_TEXT` line beside the other local flags (`src/cli/help.rs`);
   the README.md Usage sentence that names `--version`/`--help`/`--settings-path` as exiting
   without opening a window; the docs/usage.md local-flag paragraph beside `--settings-path`.

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/main.rs`, `src/cli/inventory.rs`
(one list entry), `src/cli/help.rs`, `src/cli/tests.rs` (one new test), README.md, docs/usage.md.

**Acceptance criteria.**

1. Given any environment, `nostalgia --print-sort-fields` prints exactly six stdout lines —
   `name`, `artist`, `album`, `track`, `length`, `year`, one word per line in `SortField::ALL`
   order — and exits 0. No window, no socket contact, no settings read (`NOSTALGIA_SETTINGS_PATH`
   cannot change the output), and nothing on stderr in any outcome.
2. The printed words are exactly `--sort`/`--sort-desc`'s accepted vocabulary: the new pin test in
   `src/cli/tests.rs` holds the six literal words in `ALL` order (and would fail if `TrackNumber`
   printed anything but `track` or the order changed), the existing
   `sort_flags_carry_the_field_and_direction` round-trip test passes unchanged, and a mistyped
   `--sort`/`--sort-desc` value's nearest-accepted-word error keeps naming from the same
   `SortField` vocabulary.
3. `parse(&["--print-sort-fields"])` yields `CliAction::PrintSortFields` (test in `src/cli/tests.rs`
   beside `settings_path_flag_prints_the_settings_location`); the flag takes no value and has no
   short form, and any trailing argument behaves as it does for the existing unit flags — no new
   argument handling.
4. The vocabulary guards pass with only this change's one `local_only` array entry: the
   parser/wire cross-check, `the_parser_and_help_text_name_the_same_flags`, and the README/help/usage
   doc scans all accept `--print-sort-fields`; `--help` lists it.
5. The `--version`, `--help`, `--settings-path`, `--sort`/`--sort-desc`, and `--view` parse tests
   pass unchanged — the change adds one parser arm, one match arm, and one list entry, and touches
   no existing behavior.

**Dedupe and scope.** Grepped the backlog and archives for a sort-vocabulary flag: none exists
planned, open, or done; the only mention is the waiting `--print-views` entry deferring this as a
possible later sibling. The flag reads no state — it prints a compile-time constant vocabulary —
so it rides no settings loader, no wire machinery, and no reply channel, and it is independent of
the waiting entries' settings-file work. Out of scope: the `--visualizer` mode words (same
fixed-vocabulary pattern, a later sibling if wanted), saved-list and view names (the waiting
`--print-lists`/`--print-views` entries), and any change to `--sort`/`--sort-desc` parsing or
error suggestions.

**Size.** Roughly 50–80 lines including tests: one `CliAction` variant, one parse arm, a
three-line main arm, one inventory list entry, one `HELP_TEXT` line, four documentation lines, the
parse test, and the key-pin test — the same shape as the waiting print flags because the
vocabulary is a compile-time constant with no load step and no failure modes. No design question
is left open: the flag name, the six words, their order, the output channel, and the exit code
are all fixed above.

## Done

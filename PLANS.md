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

### Refuse a mistyped `--eq-preset` name with its nearest accepted name, before the socket is contacted (planned 2026-12-17 by the plan role)

**Goal.** A mistyped `--eq-preset` name exits 2 with a two-line refusal that names the nearest
accepted preset name, instead of riding the wire to the player, where
`handlers::mixer::apply_named_preset` matches it against nothing and silently changes nothing
while the client exits 0. The refusal reads the settings file once — the load-at-error seam the
fixed-vocabulary suggestions never needed — and refuses only a name it can prove unknown, so
every name the running player would apply still passes.

**Approach.**

1. `src/cli/errors.rs`: a new `pub fn eq_preset_unknown_name_text(value: &str, customs: &[CustomPreset]) -> String`
   in the `view_argument_text` shape: `error_text(&format!("--eq-preset takes a built-in or saved
   preset name, not {value:?}{}", suggestion_suffix(value, equalizer::preset_names(customs).iter().map(String::as_str))))` —
   the same `; did you mean "word"?` suffix `suggestion_suffix` already builds for `--view`,
   `--sort`/`--sort-desc`, and `--visualizer` over `inventory::closest`, and the same candidate
   order `--print-eq-presets` prints (`equalizer::preset_names`: the built-in `PRESETS` then the
   saved customs in order).
2. The match rule mirrors `apply_named_preset` (`src/ui/handlers/mixer.rs`) and
   `equalizer::preset_by_name` (`src/equalizer.rs`): a name is accepted when `preset_by_name`
   matches a built-in ignoring ASCII case, or a custom's name matches the trimmed name ignoring
   ASCII case. The value reaching the check is already trimmed by `free_text_action`
   (`src/cli/parse.rs`), so the client refuses nothing the server would apply.
3. `src/main.rs`, the `CliAction::Remote` arm: after `canonical_skin_command` and before the
   socket path resolves — the pre-send refusal ordering the invariants already pin for
   `--eq-preset` — a `Command::EqPreset(name)` guard loads the customs through
   `settings::file_store::FileStore::load_from_environment()`, the same read-only load the
   `PrintEqPresets` arm uses: no window, sign-in, socket contact, or settings write. When the
   load returns `Some` and the name matches neither table, print `eq_preset_unknown_name_text`
   and `std::process::exit(2)`. When it returns `None` — no path resolves, the file is missing,
   or the load fails — the command is sent exactly as today; the loader's own stderr reports
   stand unchanged and no new line is promised.
4. Tests beside the existing eq-preset argument tests (`src/cli/tests/eq_arguments.rs`) and the
   refusal-text tests (`src/cli/tests/flag_argument_text.rs`): the unknown-name text for a near
   miss and for a non-near-miss, the accepted-name cases (built-in and custom, any ASCII case),
   and the existing blank/control-character refusals unchanged.
5. Docs: README.md's usage sentence ("a mistyped long flag or `--view`, `--sort`/`--sort-desc`,
   or `--visualizer` value also names the nearest accepted one") gains `--eq-preset`; the two
   `--eq-preset` paragraphs in docs/usage.md (the remote-command section and the CLI flag
   section) gain the refusal; docs/invariants.md's `## Command line` `eq-preset` paragraph gains
   the client-side guarantee, a `**Pinned by.**` bullet naming the new tests, and a history
   sentence — the treatment this family's behavior changes received.

No new flag: `--eq-preset` already exists, so `src/cli/inventory.rs`'s `local_only` list,
`HELP_TEXT`, and the parser↔wire cross-check are untouched. The server-side handler is untouched:
its silent no-op for an unknown name stays pinned as it is; the refusal happens client-side
before the socket is resolved.

Out of scope: the same suggestion for `--delete-preset` and `--rename-preset` and for the
saved-list name flags — each carries its own candidate set, and one flag keeps this run focused;
either is a later sibling on the same helper if wanted.

**Acceptance criteria.**

1. Given a readable settings file whose saved customs include `MyMix` and the built-in table,
   `nostalgia --eq-preset Danc` prints on stderr `nostalgia: --eq-preset takes a built-in or
   saved preset name, not "Danc"; did you mean "Dance"?` followed by the
   `Try 'nostalgia --help' for more information.` line, exits 2, and contacts no socket — it
   fails the same way with no player running.
2. `nostalgia --eq-preset Dance` and `--eq-preset dance` (a built-in, any ASCII case) and
   `--eq-preset MyMix` (a saved custom in the readable file) are sent to the player exactly as
   today: exit 0 when a player answers, the unchanged no-player report and exit 1 when none
   does. The new check never refuses a name the running player would apply.
3. `nostalgia --eq-preset Danc` with no settings file readable — no path resolves, the file is
   missing, or the load fails — takes today's path: the command is sent as-is and the loader's
   own stderr reports, if any, stand unchanged; no new refusal line appears.
4. A name that is neither accepted nor a near miss (`--eq-preset zzzq`) is refused with the same
   two-line shape and no `did you mean` suffix, matching `--view`'s non-near-miss behavior.
5. The existing refusals are unchanged: a missing, blank, or control-character-bearing
   `--eq-preset` value still prints `eq_preset_argument_text`'s two lines and exits 2.
6. The README, docs/usage.md, and docs/invariants.md `## Command line` sections name the new
   refusal, and the invariants entry's `Pinned by` list names tests that exist.

**Size.** Roughly 120–200 lines including tests: one text helper, one pre-send guard in the
Remote arm, the pure-function tests, and three documentation edits. The load seam, the candidate
list, the match rule, the refusal wording, the suffix format, the exit code, and the
pass-through cases are all fixed above; no design question is left open for the implementer.

## Done

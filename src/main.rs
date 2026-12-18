//! The nostalgia binary: it builds the shared `AppState`, wires it into the
//! Apple Music service, and hands both to the iced application.
//!
//! `unsafe` is forbidden crate-wide: the player is safe Rust, so an `unsafe`
//! block added here is a mistake worth failing the build for rather than
//! catching in review.
#![forbid(unsafe_code)]
// Doc comments name code items (`Message` variants, types, functions); the
// `doc_markdown` lint keeps those identifiers backticked so rustdoc renders
// them as code. It is allow-by-default, so the landing gate's `-D warnings`
// would not enable it; denying it here makes an unbackticked identifier fail
// `make check` like any other warning.
#![deny(clippy::doc_markdown)]
// Every public item carries a doc comment (the seam and the model document
// their contracts), and rustdoc renders those comments as the crate's API
// reference; the `missing_docs` lint keeps a new public item from landing
// undocumented. It is allow-by-default, so the landing gate's `-D warnings`
// would not enable it; denying it here makes an undocumented public item fail
// `make check` like any other warning. The lint sees only items reachable from
// the crate root, so the production modules below are declared `pub mod`: a
// `pub` item inside a private module is unreachable and would go unchecked.
#![deny(missing_docs)]
// A public function returning a `Result` documents when it returns `Err`, so
// a caller of the Apple Music seam can read the failure contract without
// tracing the body. The `missing_errors_doc` lint keeps a new fallible public
// function from landing without its `# Errors` section; it is
// allow-by-default (a pedantic lint), so the landing gate's `-D warnings`
// would not enable it, and denying it here makes the omission fail
// `make check` like any other warning.
#![deny(clippy::missing_errors_doc)]
// A `dbg!` left in the tree prints to stderr and is never intended to ship;
// the crate's intentional output goes through `println!`/`eprintln!` at named
// sites, so a stray debug print is a mistake worth failing the build for. The
// `dbg_macro` lint is allow-by-default (a restriction lint), so the landing
// gate's `-D warnings` would not enable it; denying it here makes a `dbg!`
// fail `make check` like any other warning. Unlike the panic lints below it is
// denied in tests too: a debug print is not a test's assertion mechanism, and
// a temporary `dbg!` left behind is exactly what this guard catches.
#![deny(clippy::dbg_macro)]
// Production code must not abort the player on an unexpected value: an
// `unwrap`/`expect`/`panic`/`todo`/`unimplemented` crashes the process instead
// of reporting the failure through the `AppleMusicError` seam or the clamps in
// `state`/`equalizer`. These restriction lints are allow-by-default, so the
// landing gate's `-D warnings` would not enable them; denying them here makes
// a production panic fail `make check`. They are denied only for the non-test
// build: the `#[cfg(test)]` modules use `unwrap`/`expect`/`panic!` to assert,
// which is what a test is for.
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented
    )
)]

use std::sync::Arc;
use tokio::sync::Mutex;

pub mod apple_music;
pub mod artwork;
pub mod audio;
pub mod clamp;
pub mod cli;
pub mod equalizer;
#[cfg(unix)]
mod flock;
pub mod http;
pub mod ipc;
pub mod library;
pub mod music_error;
pub mod music_kit_auth;
mod regular_file;
pub mod repo_hygiene;
mod report_text;
pub mod sample_library;
pub mod settings;
pub mod skin;
pub mod state;
#[cfg(test)]
mod test_support;
pub mod threads;
pub mod timeout;
pub mod ui;

use crate::state::AppState;

fn main() -> iced::Result {
    // Flags are answered before settings load, sign-in, or the window.
    match cli::parse(std::env::args_os().skip(1)) {
        cli::CliAction::Run => {}
        cli::CliAction::PrintVersion => {
            println!("{}", cli::VERSION_TEXT);
            return Ok(());
        }
        cli::CliAction::PrintHelp => {
            println!("{}", cli::HELP_TEXT);
            return Ok(());
        }
        cli::CliAction::PrintSettingsPath => {
            let path = settings::file_store::FileStore::environment_path();
            println!(
                "{}",
                settings::file_store::FileStore::settings_location_line(path.as_deref())
            );
            return Ok(());
        }
        cli::CliAction::PrintLists => {
            // The read-only load: no window, sign-in, socket contact, or
            // settings write. A missing file is the loader's normal first-run
            // case and prints nothing; a malformed or unreadable file carries
            // only the loader's own stderr report.
            let settings = settings::file_store::FileStore::load_from_environment();
            print!("{}", cli::saved_list_names_text(settings.as_ref()));
            return Ok(());
        }
        cli::CliAction::PrintList(name) => {
            // The same read-only load as `--print-lists` above: no window,
            // sign-in, socket contact, or settings write. The settings file
            // is the only authority on list names for a local diagnostic, so
            // a name no saved list carries — or no settings loaded at all —
            // refuses with the shared two-line shape and exits 2; the loader's
            // own stderr reports stand as they are.
            let settings = settings::file_store::FileStore::load_from_environment();
            print_text_or_exit(cli::print_list_text(settings.as_ref(), &name));
            return Ok(());
        }
        cli::CliAction::PrintBookmarks => {
            // The same read-only load as `--print-lists` above: no window,
            // sign-in, socket contact, or settings write. The loader skips and
            // reports an empty-value and a control-character `bookmark=` line,
            // so the rendered list holds only usable URLs and this arm adds no
            // filtering of its own.
            let settings = settings::file_store::FileStore::load_from_environment();
            print!("{}", cli::saved_bookmark_urls_text(settings.as_ref()));
            return Ok(());
        }
        cli::CliAction::PrintNotes => {
            // The same read-only load as `--print-lists` and
            // `--print-bookmarks` above: no window, sign-in, socket contact,
            // or settings write. The loader skips and reports an empty-id and
            // an empty-value `note-` row, so the rendered notes hold only
            // usable text and this arm adds no filtering of its own.
            let settings = settings::file_store::FileStore::load_from_environment();
            print!("{}", cli::saved_notes_text(settings.as_ref()));
            return Ok(());
        }
        cli::CliAction::PrintKeys => {
            // The same read-only load as `--print-lists` and
            // `--print-bookmarks` above: no window, sign-in, socket contact,
            // or settings write. The loader refuses an unknown action, a
            // malformed keysym, and a chord another override already claims
            // with its own stderr report and leaves the action's default
            // alone, so the rendered overrides hold only usable bindings and
            // this arm adds no filtering of its own.
            let settings = settings::file_store::FileStore::load_from_environment();
            print!("{}", cli::saved_key_overrides_text(settings.as_ref()));
            return Ok(());
        }
        cli::CliAction::PrintEq => {
            // The same read-only load as `--print-lists` above: no window,
            // sign-in, socket contact, or settings write. With no file, or
            // with the eq keys missing or malformed, the loader's defaults
            // print the state the next launch resumes with; the loader's own
            // stderr reports for a malformed or unreadable file stand as they
            // are.
            let settings = settings::file_store::FileStore::load_from_environment();
            print!("{}", cli::eq_state_text(settings.as_ref()));
            return Ok(());
        }
        cli::CliAction::PrintPreset(name) => {
            // The same read-only load as `--print-eq` above: no window,
            // sign-in, socket contact, or settings write. The settings file
            // is the only authority on saved custom names for a local
            // diagnostic, so a name no saved custom carries — or no settings
            // loaded at all — refuses with the shared two-line shape and
            // exits 2; the loader's own stderr reports stand as they are.
            let settings = settings::file_store::FileStore::load_from_environment();
            print_text_or_exit(cli::print_preset_text(settings.as_ref(), &name));
            return Ok(());
        }
        cli::CliAction::PrintEqPresets => {
            // Local diagnostic: the read-only settings load, so no window,
            // sign-in, socket, or settings write happens. A missing path or a
            // failed load leaves the customs empty and the built-ins print
            // alone; the loader's own stderr reports stand as they are.
            let customs = settings::file_store::FileStore::load_from_environment()
                .map(|settings| settings.eq_custom_presets().to_vec())
                .unwrap_or_default();
            for name in equalizer::preset_names(&customs) {
                println!("{name}");
            }
            return Ok(());
        }
        cli::CliAction::PrintViews => {
            // Local diagnostic: the vocabulary is a compile-time constant, so
            // no settings read, window, sign-in, socket, or write happens, and
            // the flag has no failure mode and adds nothing to stderr.
            for view in ipc::ViewName::ALL {
                println!("{}", view.key());
            }
            return Ok(());
        }
        cli::CliAction::PrintSortFields => {
            // Local diagnostic: the sort vocabulary is a compile-time
            // constant, so there is nothing to load and no failure mode —
            // no settings resolution, window, sign-in, socket contact, or
            // write, and nothing on stderr in any outcome.
            for field in ipc::SortField::ALL {
                println!("{}", field.key());
            }
            return Ok(());
        }
        cli::CliAction::PrintVisualizers => {
            // Local diagnostic: the vocabulary is a compile-time constant,
            // so the flag reads no file, cannot fail, and adds nothing to
            // stderr in any outcome.
            for mode in settings::VisualizerMode::ALL {
                println!("{}", mode.key());
            }
            return Ok(());
        }
        cli::CliAction::PrintTitleFormat => {
            // The same read-only load as `--print-lists` above: no window,
            // sign-in, socket contact, or settings write. No settings file,
            // no `title_format=` line, or an empty value — the loader's
            // `non_empty` rule — prints nothing and exits 0, the family's
            // empty case rather than a refusal; a control-bearing line is
            // refused at load, so only usable text reaches the renderer. The
            // loader's own stderr reports for a malformed or unreadable file
            // stand as they are.
            let settings = settings::file_store::FileStore::load_from_environment();
            print!(
                "{}",
                cli::saved_setting_value_text(settings.as_ref().and_then(|s| s.title_format()))
            );
            return Ok(());
        }
        cli::CliAction::PrintSkin => {
            // The same read-only load as `--print-lists` above: no window,
            // sign-in, socket contact, or settings write. No settings file,
            // no `skin=` line, or an empty value prints nothing and exits 0,
            // the family's empty case rather than a refusal; the loader keeps
            // the line's text verbatim, so the shared renderer's escape is
            // what keeps a hand-edited control character off the terminal
            // raw. The loader's own stderr reports stand as they are.
            let settings = settings::file_store::FileStore::load_from_environment();
            print!(
                "{}",
                cli::saved_setting_value_text(settings.as_ref().and_then(|s| s.skin()))
            );
            return Ok(());
        }
        cli::CliAction::PrintDevices => {
            // Local diagnostic: the host enumeration the audio worker runs —
            // the same bounded named-helper call behind the Preferences
            // device row — so no settings read, window, sign-in, or socket
            // contact happens. An empty list prints nothing; an enumeration
            // failure (a platform error, a missed bound, the stalled cap, a
            // refused helper) is an environment failure, not a typed-argument
            // refusal, so it reports on stderr with status 1, the code the
            // socket-contact paths use.
            match audio::output_device_names() {
                Ok(names) => {
                    print!("{}", cli::output_device_names_text(&names));
                    return Ok(());
                }
                Err(error) => {
                    eprintln!("{error}");
                    std::process::exit(1);
                }
            }
        }
        cli::CliAction::PrintFadeOut => {
            // The same read-only load as `--print-lists` above: no window,
            // sign-in, socket contact, or settings write. The loader keeps
            // every saved `fade_out_secs=` value inside
            // `MIN_FADE_OUT_SECS..=MAX_FADE_OUT_SECS` and falls back to the
            // default otherwise, so a missing file, a missing line, or an
            // unusable one prints the default the next launch resumes with;
            // the loader's own stderr reports stand as they are.
            let seconds = settings::file_store::FileStore::load_from_environment()
                .map_or(settings::DEFAULT_FADE_OUT_SECS, |loaded| {
                    loaded.fade_out_secs()
                });
            print!("{}", cli::saved_fade_out_secs_text(seconds));
            return Ok(());
        }
        cli::CliAction::PrintOutputDevice => {
            // The same read-only load as `--print-lists` above: no window,
            // sign-in, socket contact, or settings write. An unset, empty, or
            // missing `audio_device=` line is the host default, so the flag's
            // empty case prints nothing and exits 0 — the `--print-lists`
            // no-saved-lists shape, not a refusal. The loader keeps the line's
            // text verbatim, so the renderer debug-escapes it.
            let loaded = settings::file_store::FileStore::load_from_environment();
            let device = loaded.as_ref().and_then(|settings| settings.audio_device());
            if let Some(device) = device {
                print!("{}", cli::saved_output_device_text(device));
            }
            return Ok(());
        }
        cli::CliAction::PrintVolume => {
            // The same read-only load as `--print-lists` above: no window,
            // sign-in, socket contact, or settings write. No settings file
            // prints nothing and exits 0, the family's empty case; a file
            // that loads always carries a usable fraction — a malformed
            // `volume=` line is skipped at load and the default half volume
            // stands — so the flag prints the level the next launch restores.
            // The loader's own stderr reports stand as they are.
            let loaded = settings::file_store::FileStore::load_from_environment();
            if let Some(loaded) = loaded {
                print!(
                    "{}",
                    cli::saved_mixer_level_text(loaded.volume(), |fraction| {
                        crate::state::clamp_volume(fraction) * 100.0
                    })
                );
            }
            return Ok(());
        }
        cli::CliAction::PrintBalance => {
            // The balance twin of `--print-volume` above: the same read-only
            // load and the same no-file empty case, but a malformed
            // `balance=` line is skipped at load leaving the default centered
            // balance, so a file that loads prints the level the next launch
            // restores. The loader's own stderr reports stand as they are.
            let loaded = settings::file_store::FileStore::load_from_environment();
            if let Some(loaded) = loaded {
                print!(
                    "{}",
                    cli::saved_mixer_level_text(loaded.balance(), |fraction| {
                        (crate::state::clamp_balance(fraction) + 1.0) * 50.0
                    })
                );
            }
            return Ok(());
        }
        cli::CliAction::PrintRepeat => {
            // The same read-only load as `--print-eq` above: no window,
            // sign-in, socket contact, or settings write. With no file, or
            // with the `repeat=` line missing or malformed, the default the
            // next launch resumes with prints — `off` — like `--print-eq`'s
            // no-file case, because repeat is a `bool` the snapshot always
            // restores; the loader's own stderr reports stand as they are.
            let settings = settings::file_store::FileStore::load_from_environment();
            print!("{}", cli::repeat_state_text(settings.as_ref()));
            return Ok(());
        }
        cli::CliAction::PrintShuffle => {
            // The shuffle twin of `--print-repeat` above: the same read-only
            // load and the same no-file `off` default. The loader's own
            // stderr reports stand as they are.
            let settings = settings::file_store::FileStore::load_from_environment();
            print!("{}", cli::shuffle_state_text(settings.as_ref()));
            return Ok(());
        }
        cli::CliAction::Unrecognized(arg) => {
            refuse(cli::unrecognized_text(&arg));
        }
        cli::CliAction::ExtraArgument { flag, extra } => {
            refuse(cli::extra_argument_text(&flag, &extra));
        }
        cli::CliAction::VolumeArgument(value) => {
            refuse(cli::volume_argument_text(&value));
        }
        cli::CliAction::BalanceArgument(value) => {
            refuse(cli::balance_argument_text(&value));
        }
        cli::CliAction::EqPreampArgument(value) => {
            refuse(cli::eq_preamp_argument_text(&value));
        }
        cli::CliAction::EqBandArgument(value) => {
            refuse(cli::eq_band_argument_text(&value));
        }
        cli::CliAction::SeekArgument(problem) => {
            refuse(cli::seek_argument_text(&problem));
        }
        cli::CliAction::SelectRowArgument(value) => {
            refuse(cli::select_row_argument_text(&value));
        }
        cli::CliAction::FadeOutArgument(value) => {
            refuse(cli::fade_out_argument_text(&value));
        }
        cli::CliAction::PlayUrlArgument(value) => {
            refuse(cli::play_url_argument_text(&value));
        }
        cli::CliAction::BookmarkArgument(value) => {
            refuse(cli::bookmark_argument_text(&value));
        }
        cli::CliAction::DeleteBookmarkArgument(value) => {
            refuse(cli::delete_bookmark_argument_text(&value));
        }
        cli::CliAction::PrintListArgument(value) => {
            refuse(cli::print_list_argument_text(&value));
        }
        cli::CliAction::PrintPresetArgument(value) => {
            refuse(cli::print_preset_argument_text(&value));
        }
        cli::CliAction::OpenListArgument(value) => {
            refuse(cli::open_list_argument_text(&value));
        }
        cli::CliAction::PlayListArgument(value) => {
            refuse(cli::play_list_argument_text(&value));
        }
        cli::CliAction::SetNoteArgument(value) => {
            refuse(cli::set_note_argument_text(&value));
        }
        cli::CliAction::SetKeyArgument(value) => {
            refuse(cli::set_key_argument_text(&value));
        }
        cli::CliAction::SetTitleFormatArgument(value) => {
            refuse(cli::set_title_format_argument_text(&value));
        }
        cli::CliAction::SetOutputDeviceArgument(value) => {
            refuse(cli::set_output_device_argument_text(&value));
        }
        cli::CliAction::SetSkinArgument(value) => {
            refuse(cli::set_skin_argument_text(&value));
        }
        cli::CliAction::SaveListAsArgument(value) => {
            refuse(cli::save_list_as_argument_text(&value));
        }
        cli::CliAction::DeletePresetArgument(value) => {
            refuse(cli::delete_preset_argument_text(&value));
        }
        cli::CliAction::SavePresetAsArgument(value) => {
            refuse(cli::save_preset_as_argument_text(&value));
        }
        cli::CliAction::AddToListArgument(value) => {
            refuse(cli::add_to_list_argument_text(&value));
        }
        cli::CliAction::AddCurrentToListArgument(value) => {
            refuse(cli::add_current_to_list_argument_text(&value));
        }
        cli::CliAction::AddAllToListArgument(value) => {
            refuse(cli::add_all_to_list_argument_text(&value));
        }
        cli::CliAction::AddAlbumToListArgument(value) => {
            refuse(cli::add_album_to_list_argument_text(&value));
        }
        cli::CliAction::AddArtistToListArgument(value) => {
            refuse(cli::add_artist_to_list_argument_text(&value));
        }
        cli::CliAction::AddListToListArgument(value) => {
            refuse(cli::add_list_to_list_argument_text(&value));
        }
        cli::CliAction::AddGroupToListArgument(value) => {
            refuse(cli::add_group_to_list_argument_text(&value));
        }
        cli::CliAction::RenameListArgument(value) => {
            refuse(cli::rename_list_argument_text(&value));
        }
        cli::CliAction::EqPresetArgument(value) => {
            refuse(cli::eq_preset_argument_text(&value));
        }
        cli::CliAction::EqBandsArgument(value) => {
            refuse(cli::eq_bands_argument_text(&value));
        }
        cli::CliAction::RenamePresetArgument(value) => {
            refuse(cli::rename_preset_argument_text(&value));
        }
        cli::CliAction::SearchArgument { flag, value } => {
            refuse(cli::search_argument_text(&flag, &value));
        }
        cli::CliAction::VisualizerArgument(value) => {
            refuse(cli::visualizer_argument_text(&value));
        }
        cli::CliAction::ViewArgument(value) => {
            refuse(cli::view_argument_text(&value));
        }
        cli::CliAction::SortArgument { flag, value } => {
            refuse(cli::sort_argument_text(&flag, &value));
        }
        cli::CliAction::Remote(command) => {
            let command = canonical_skin_command(command);
            // A `--delete-preset` name no saved custom carries would reach
            // the player, which matches it against nothing and deletes
            // nothing while the client exited 0, so it is refused here,
            // before the socket is resolved. The read-only settings load
            // stands in for the saved list; when no settings file is
            // readable the command takes today's path and the loader's own
            // stderr reports stand unchanged.
            if let ipc::Command::DeletePreset(name) = &command
                && let Some(settings) = settings::file_store::FileStore::load_from_environment()
            {
                let customs = settings.eq_custom_presets();
                if !cli::delete_preset_name_is_saved(name, customs) {
                    refuse(cli::delete_preset_unknown_name_text(name, customs));
                }
            }
            // A mistyped `--eq-preset` name is refused here, before the
            // socket path resolves: the same read-only settings load the
            // `PrintEqPresets` arm uses supplies the saved customs, and only
            // a name the player's own matching would not apply — neither a
            // built-in nor a saved custom — is refused. When no file is
            // readable, the command rides the wire exactly as before and the
            // loader's own stderr reports stand unchanged.
            if let ipc::Command::EqPreset(name) = &command
                && let Some(settings) = settings::file_store::FileStore::load_from_environment()
            {
                let customs = settings.eq_custom_presets();
                if !equalizer::preset_name_is_accepted(name, customs) {
                    refuse(cli::eq_preset_unknown_name_text(name, customs));
                }
            }
            // A `--open-list` name the settings file proves unknown is refused
            // here, before the socket is resolved: the player's handler would
            // match it against nothing and silently touch no view while the
            // client exited 0, so the client answers instead of riding the
            // wire to a no-op. The read-only settings load carries no window,
            // sign-in, socket contact, or settings write; when no settings
            // load, the running player may still hold the list, so the command
            // is sent exactly as before and the loader's own stderr reports
            // stand unchanged.
            if let ipc::Command::OpenList(name) = &command {
                let settings = settings::file_store::FileStore::load_from_environment();
                if let Some(text) = cli::open_list_refusal(settings.as_ref(), name) {
                    refuse(text);
                }
            }
            // A mistyped `--play-list` name is refused here, before the socket
            // path resolves: the saved lists are the only names a running
            // player would play, and a name they do not carry would ride the
            // wire to a silent no-op. The load is the same read-only one
            // `--print-lists` uses — no window, sign-in, socket contact, or
            // settings write — and its own stderr reports stand as they are.
            // When no settings file loads, the command is sent exactly as
            // today: the running player is the only authority on what it can
            // play, so no new refusal line is promised.
            if let ipc::Command::PlayList(name) = &command
                && let Some(settings) = settings::file_store::FileStore::load_from_environment()
            {
                let saved = settings.saved_playlists();
                if !cli::play_list_name_is_known(name, saved) {
                    refuse(cli::play_list_unknown_name_text(name, saved));
                }
            }
            // A mistyped `--add-…-to-list` name is refused here, before the
            // socket path resolves: the player's append handlers resolve the
            // target through `saved_playlist_index` and append nothing for a
            // name no saved list carries, while the client exited 0. The
            // read-only settings load stands in for the saved lists, and the
            // match rule is the server's own `eq_ignore_ascii_case`; when no
            // settings file is readable the command takes today's path and
            // the loader's own stderr reports stand unchanged.
            if let Some((flag, name)) = cli::add_to_list_target(&command) {
                let settings = settings::file_store::FileStore::load_from_environment();
                if let Some(text) = cli::add_to_list_refusal(flag, settings.as_ref(), name) {
                    refuse(text);
                }
            }
            // A mistyped `--set-output-device` name is refused here, before
            // the socket is resolved: the player's device open matches the
            // name exactly against the host's enumerated devices, so a name
            // no device carries exactly would ride the wire to a switch that
            // fails in the Preferences row's note while the client already
            // exited 0. The enumeration is the same bounded one the
            // Preferences device row uses, and the match is the player's own
            // exact-equality rule; an `Err` reply or an empty list passes the
            // command through unchanged — the running host is the only
            // authority either way, and no new line is promised.
            if let ipc::Command::SetOutputDevice(name) = &command
                && let Ok(devices) = audio::output_device_names()
                && let Some(text) = cli::output_device_refusal(&devices, name)
            {
                refuse(text);
            }
            // A `--set-key` pair is refused here, before the socket is
            // resolved, on every rule the wire handler would apply: a value
            // with no `=` or a blank side around its first `=`, an action
            // outside `settings::keymap::ACTIONS`, a keysym `KeyChord::parse`
            // rejects, and — only when the read-only settings load proves it —
            // a chord another action's saved override already claims. When no
            // settings file loads, the claim check has nothing to check
            // against and the command rides the wire exactly as before,
            // answered by the running instance's handler.
            if let ipc::Command::SetKey(value) = &command {
                let settings = settings::file_store::FileStore::load_from_environment();
                if let Some(text) = cli::set_key_refusal(value, settings.as_ref()) {
                    refuse(text);
                }
            }
            let settings_path = settings::file_store::FileStore::environment_path();
            let Some(path) = ipc::socket_path(
                std::env::var_os("XDG_RUNTIME_DIR"),
                settings_path.as_deref(),
            ) else {
                eprintln!("{}", ipc::unresolved_socket_path_report());
                std::process::exit(1);
            };
            if command.is_query() {
                // A query is answered, not queued: print the player's one
                // payload line to stdout and exit 0, or report the failure
                // exactly as an action does.
                match ipc::send_query(&path, command) {
                    Ok(payload) => {
                        println!("{payload}");
                        return Ok(());
                    }
                    Err(failure) => {
                        eprintln!("{}", failure.report(&path));
                        std::process::exit(1);
                    }
                }
            }
            if let Err(failure) = ipc::send(&path, command) {
                eprintln!("{}", failure.report(&path));
                std::process::exit(1);
            }
            return Ok(());
        }
    }
    // Resolve the persisted mixer and equalizer snapshot once, before the
    // first view, and hand both the store and the restored snapshot to the
    // UI so its update loop can save later changes.
    let store = settings::file_store::FileStore::from_environment();
    // Keep the loaded snapshot rather than rebuilding it from state: the
    // readout's elapsed/remaining mode lives on the UI player, not
    // `AppState`, so only the loaded copy carries it to `init_ui`.
    let loaded = store.load();
    let mut initial_state = AppState::default();
    if let Some(saved) = &loaded {
        saved.apply_to(&mut initial_state);
    }
    let saved = loaded.unwrap_or_else(|| settings::Settings::from_state(&initial_state));
    let state = Arc::new(Mutex::new(initial_state));

    // Initialize the Apple Music service, reseeding a session from the saved
    // sign-in's user token when the settings file carries one that is valid
    // with this launch's developer token, and running the browser sign-in
    // flow otherwise. The same service instance is handed to the UI, so the
    // UI's clone shares the session the startup seed or sign-in stores.
    let service = apple_music::init_service(state.clone(), saved.music_kit_user_token());

    println!("Winamp-style Apple Music Player started!");

    // Run the UI; blocks until the window is closed.
    ui::init_ui(state, service, store, saved)
}

/// The one site every client-side refusal shares: print the refusal's text
/// to stderr and exit with status 2. Each arm builds its own text (a
/// `cli::*_text` renderer or an inline report) and only the print-and-exit
/// shape is shared here; the socket-contact failures keep their own status 1
/// reports and do not pass through this helper.
fn refuse(text: String) -> ! {
    eprintln!("{text}");
    std::process::exit(2);
}

/// Render a name-lookup diagnostic's outcome: print its stdout text on
/// success, or — a name the settings file proves unknown — print the refusal's
/// two-line text on stderr and exit 2. The `--print-list` and `--print-preset`
/// arms share this shape; each keeps its own settings load, and the matching
/// rule lives in the renderer each arm calls.
fn print_text_or_exit(result: Result<String, String>) {
    match result {
        Ok(text) => print!("{text}"),
        Err(text) => refuse(text),
    }
}

/// [`ipc::Command::SetSkin`] with its path replaced by the canonical absolute
/// path the next launch can reopen; every other command is returned unchanged.
///
/// The pack is read and decoded here, before the socket path is resolved, so a
/// missing, unreadable, or malformed pack is refused with status 2 instead of
/// being saved and only failing at the next launch. The saved path is the
/// canonical absolute path the load read, so a relative path typed from another
/// directory still names the same file at launch.
fn canonical_skin_command(command: ipc::Command) -> ipc::Command {
    match command {
        ipc::Command::SetSkin(path) => {
            match crate::skin::canonical_pack_path(std::path::Path::new(&path)) {
                Ok(canonical) => ipc::Command::SetSkin(canonical.to_string_lossy().into_owned()),
                Err(error) => {
                    refuse(cli::set_skin_pack_text(&path, &error.to_string()));
                }
            }
        }
        other => other,
    }
}

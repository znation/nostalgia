//! The whole `CliAction::Remote` path: the pre-send guards that refuse a name
//! the settings file or the host's own enumeration proves unknown, the skin
//! pack canonicalization, and the socket code that answers a query or sends
//! the command to the running player. The dispatch match's `Remote` arm
//! (`super::dispatch`) delegates here, so the routing table keeps one thin
//! arm per action; the refusal wording lives in `cli::errors`, and the shared
//! print-and-exit refusal shape in `super::dispatch::refuse`.

use crate::audio;
use crate::cli;
use crate::equalizer;
use crate::ipc;
use crate::settings;

use super::dispatch::refuse;

/// Deliver one parsed remote command: canonicalize a `--set-skin` path, run
/// the pre-send name guards, then resolve the socket and either answer a
/// query with the player's one payload line or send the command and exit 0.
///
/// Each guard loads the settings file read-only — no window, sign-in, socket
/// contact, or settings write — and the output-device guard enumerates the
/// host's devices instead; each refuses with status 2 only when what it
/// consults proves the name unknown, and a command no guard refuses rides the
/// wire. A socket-path failure or a send/query failure reports on stderr with
/// status 1.
///
/// # Errors
///
/// Never: every path either prints its payload and returns `Ok(())` or exits
/// the process with status 0, 1, or 2 before returning. The `Err` case exists
/// only because the signature mirrors the dispatch match's `iced::Result`.
// The moved arm keeps the `return Ok(())` statements it carried in the
// dispatch match, where each return exited the function before the code that
// follows; the allow keeps the moved block byte-identical to its pre-move
// home.
#[allow(clippy::needless_return)]
pub fn send(command: ipc::Command) -> iced::Result {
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

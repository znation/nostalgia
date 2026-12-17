//! The stderr diagnostics for a settings load or save that was refused or
//! degraded: one line per refusal naming the file, what was lost and the
//! recovery, so a run whose settings stop persisting says why.

use std::io;
use std::path::Path;

use crate::report_text::report_path;

use super::MAX_SETTINGS_BYTES;

/// The diagnostic for a settings file that exists but cannot be read, or
/// `None` for a missing file, which is the normal first-run state.
pub(super) fn read_failure_message(path: &Path, error: &std::io::Error) -> Option<String> {
    (error.kind() != std::io::ErrorKind::NotFound).then(|| {
        format!(
            "failed to read the settings file {}: {error}; using defaults",
            report_path(path)
        )
    })
}

/// The diagnostic for a launch where no settings path resolves, or `None`
/// when `path` resolves so persistence is enabled: names the variables that
/// would have given one and what changes, so settings that quietly stop
/// surviving relaunches are explained instead of silent.
#[must_use]
pub(super) fn disabled_persistence_report(path: Option<&Path>) -> Option<String> {
    path.is_none().then(disabled_persistence_report_text)
}

/// The text [`disabled_persistence_report`] prints, so the launch report and
/// any diagnostic that shows the same line share one wording and cannot drift.
#[must_use]
pub(super) fn disabled_persistence_report_text() -> String {
    "settings are not saved: no settings file location could be resolved from \
     NOSTALGIA_SETTINGS_PATH, XDG_CONFIG_HOME or HOME, so every setting returns \
     to its default at the next launch; set one of them (for example \
     XDG_CONFIG_HOME=$HOME/.config) and restart to save settings again"
        .to_owned()
}

/// The diagnostic for a save refused because the file could not be read at
/// startup: names the file, why the save stopped, and the way to recover, so a
/// settings file that is never updated for the rest of the run is explained
/// instead of silent.
pub(super) fn unreadable_settings_save_report(path: &Path) -> String {
    format!(
        "refusing to overwrite the settings file {}: it could not be read at startup, so its values are unknown; repair or remove it and restart to save settings again",
        report_path(path)
    )
}

/// The diagnostic for a save refused because the existing file could not be
/// read for the field-by-field merge. Writing this process's whole snapshot
/// would silently drop whatever another player wrote, so the file is left as
/// it was; the line names the file, the read error, and the settings this run
/// therefore does not save.
pub(super) fn settings_merge_read_report(path: &Path, error: &io::Error) -> String {
    format!(
        "refusing to save the settings file {}: it could not be read to merge another player's \
         changes ({error}); the file is left as it was, so this run's settings are not saved \
         until the file can be read again",
        report_path(path)
    )
}

/// The diagnostic for a save refused because the snapshot is larger than the
/// loader reads back: names the file, the snapshot's size and the limit, and
/// says the previous file is left alone, so settings that would brick the next
/// launch say why they were not written instead of silently doing it.
#[must_use]
pub(super) fn oversized_settings_save_report(path: &Path, length: u64) -> String {
    format!(
        "refusing to save the settings file {}: the settings are {length} bytes, over the \
         {MAX_SETTINGS_BYTES} byte limit the loader reads, so the next launch could not read them \
         back; the previous settings file is left as it was (shorten saved playlists, notes or the \
         title format to save again)",
        report_path(path)
    )
}

/// The diagnostic for a settings directory that could not be created: names the
/// directory, the OS error, what the user loses, and what to change, so a
/// launch that keeps forgetting its settings says where to look instead of
/// printing a bare `fs` error.
#[must_use]
pub(super) fn settings_dir_create_report(dir: &Path, error: &std::io::Error) -> String {
    format!(
        "failed to create the settings directory {}: {error}; settings cannot be saved and return \
         to their defaults at the next launch, until that directory can be created (check and fix \
         its permissions, which the next save picks up, or point NOSTALGIA_SETTINGS_PATH at a \
         writable file path and restart)",
        report_path(dir)
    )
}

/// The diagnostic for a load refused because an existing settings file sits in
/// a directory, or under a directory, writable by group or other accounts:
/// names the file and the directory, why the read stopped, and the recovery,
/// so a launch running on defaults says what to change.
#[must_use]
pub(super) fn unsafe_settings_load_report(directory: &Path, path: &Path) -> String {
    format!(
        "refusing to read the settings file {}: its directory {} or a directory above it is \
         writable by group or other accounts, which could replace it with a file they control; \
         using defaults instead (make every directory on that path owner-only, for example chmod \
         700 {}, and restart to load settings again)",
        report_path(path),
        report_path(directory),
        report_path(directory)
    )
}

/// The diagnostic for a load refused because the settings path is a symlink
/// some other account created: names the link, why the read stopped, and the
/// recovery, so a planted link is never followed into a file it chose.
#[must_use]
pub(super) fn foreign_settings_load_report(path: &Path) -> String {
    format!(
        "refusing to read the settings file {}: it is a symbolic link created by another account, \
         which could redirect the read to a file that account controls; using defaults instead \
         (remove that link and restart to load settings again)",
        report_path(path)
    )
}

/// The diagnostic for a save refused because an existing settings directory, or
/// a directory above it, is writable by group or other accounts: names the
/// directory, why the save stopped (another account could redirect the
/// token-bearing file), and the recovery, so a launch whose settings stop
/// saving says what to change.
#[must_use]
pub(super) fn unsafe_settings_dir_report(directory: &Path, path: &Path) -> String {
    format!(
        "refusing to save the settings file {}: its directory {} or a directory above it is \
         writable by group or other accounts, which could replace the settings file with a link \
         and publish the stored MusicKit token into a file they can read; make every directory on \
         that path owner-only (for example chmod 700 {}) and restart to save settings again",
        report_path(path),
        report_path(directory),
        report_path(directory)
    )
}

/// The diagnostic for a save refused because the settings path is a symlink
/// some other account created: names the link, why the save stopped, and the
/// recovery, so a planted link left behind after its directory was tightened
/// cannot redirect the token.
#[must_use]
pub(super) fn foreign_settings_symlink_report(path: &Path) -> String {
    format!(
        "refusing to save the settings file {}: it is a symbolic link created by another account, \
         which could redirect the stored MusicKit token into a file that account can read; remove \
         that link (the next save then writes a regular owner-only file) and restart to save \
         settings again",
        report_path(path)
    )
}

/// The diagnostic for a settings file that could not be written: names the
/// file, the OS error, and what the user loses — every change made this run —
/// so a run whose settings silently stop surviving relaunches explains itself.
#[must_use]
pub(super) fn settings_write_report(path: &Path, error: &std::io::Error) -> String {
    format!(
        "failed to write the settings file {}: {error}; the settings changed since the last saved \
         one are lost at the next launch, until that file can be replaced (check that the file and \
         its directory are writable, or point NOSTALGIA_SETTINGS_PATH at a writable file path)",
        report_path(path)
    )
}

/// The report for a save that could not take the settings lock: names the file
/// and the OS error, and says the save still proceeds without serialization,
/// so a concurrent change in the other player may be lost. Pure, so the report
/// contract is testable without capturing stderr.
pub(super) fn settings_lock_failure_report(path: &Path, error: &io::Error) -> String {
    format!(
        "could not serialize the save of the settings file {} with another player: {error}; \
         this save proceeds without the lock, so a concurrent change in the other player may be lost",
        report_path(path)
    )
}

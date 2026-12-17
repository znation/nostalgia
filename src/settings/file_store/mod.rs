//! [`FileStore`], the production [`SettingsWriter`](super::seam::SettingsWriter) that reads and
//! writes the line-based settings file.
//!
//! The stderr diagnostics live in the private `reports` submodule, the
//! directory and symlink guards in `safety`, the advisory lock that serializes
//! writers in `lock`, the bounded load and its read guards in `load`, and the
//! read-merge-write save in `save`; this module keeps the store itself, its
//! path resolution, and the constants and path helper both halves share.

use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(test)]
use std::io;

use self::reports::{disabled_persistence_report, disabled_persistence_report_text};
#[cfg(test)]
use self::reports::{
    foreign_settings_load_report, foreign_settings_symlink_report, oversized_settings_save_report,
    read_failure_message, settings_dir_create_report, settings_lock_failure_report,
    settings_merge_read_report, settings_write_report, unreadable_settings_save_report,
    unsafe_settings_dir_report, unsafe_settings_load_report,
};
use super::Settings;
#[cfg(test)]
use super::atomic_write::sweep_stale_temporaries;
#[cfg(test)]
use super::seam::SettingsWriter;
#[cfg(test)]
use crate::regular_file::read_bounded;

mod load;
mod lock;
mod reports;
mod safety;
mod save;

#[cfg(test)]
pub(super) use self::safety::directory_is_private;
pub(super) use self::safety::settings_symlink_is_foreign;
pub(crate) use self::safety::{
    create_owner_only_dir, effective_uid, settings_directory_is_private,
    settings_file_owner_is_trusted, settings_link_target_directory_if_unsafe,
    socket_directory_is_private,
};

// Counts the read-parse-merge runs the current test thread performs, so a test
// can prove a save with nothing to merge skips it.
#[cfg(test)]
thread_local! {
    static MERGE_COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many read-parse-merge runs the current test thread has performed.
/// Test-only.
#[cfg(test)]
pub(super) fn merge_count() -> usize {
    MERGE_COUNT.with(std::cell::Cell::get)
}

/// Whether `path` is not absolute, so it depends on a current directory.
///
/// On Windows this also rejects rooted paths without a drive such as `/xdg`
/// (they resolve on the current drive) and drive-relative paths such as
/// `C:config`; only drive-rooted and UNC paths pass.
fn starts_relative(path: &Path) -> bool {
    !path.is_absolute()
}

/// The production [`SettingsWriter`](super::seam::SettingsWriter): a text file on disk.
///
/// The path is resolved once at startup by [`FileStore::from_environment`];
/// with no resolvable location persistence is disabled and every operation is
/// a no-op.
///
/// `Debug` is hand-written because `last_write` holds the complete settings
/// text, including the `music_kit_user_token=` line. A derived `Debug` would
/// print that bearer token if the store were ever included in a log line, a
/// panic payload, or a failed assertion; this one names the state without
/// rendering either copy of the snapshot.
#[derive(Clone)]
pub struct FileStore {
    path: Option<PathBuf>,
    /// Set when [`Self::load`] found the file but could not read it, so its
    /// values are unknown. Saves then refuse to replace it rather than write
    /// defaults over a file the user never saw. Shared with clones: the
    /// production writer runs on a clone of the store `main` loaded from.
    read_failed: Arc<AtomicBool>,
    /// The new snapshot is compared with this base so a save can tell which
    /// fields this process changed and keep the newer values another player
    /// wrote to the same file. It starts as the loaded snapshot and advances
    /// to the merged snapshot every successful save writes, so a value changed
    /// back to the value the store loaded — after an intervening save wrote
    /// the changed one — counts as this process's edit again instead of as an
    /// untouched field that should take the file's earlier value. Shared with
    /// clones. `None` until a load succeeds, which is the first-run and
    /// disabled-persistence case where a whole snapshot is written.
    baseline: Arc<Mutex<Option<Settings>>>,
    /// The exact text this store last published, shared with clones. When the
    /// file still holds it byte for byte, the file is this process's own last
    /// save, so a later save can skip parsing it back into a snapshot and
    /// merging field by field. `None` before the first published save, which
    /// keeps the merge for a file another process may have written.
    last_write: Arc<Mutex<Option<String>>>,
}

impl fmt::Debug for FileStore {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `try_lock` rather than `lock`: formatting happens on panic and error
        // paths, and a lock held elsewhere must not turn a debug print into a
        // deadlock. A busy lock is named as such instead of guessed at.
        let baseline = match self.baseline.try_lock() {
            Ok(baseline) if baseline.is_some() => "Some(<snapshot>)",
            Ok(_) => "None",
            Err(_) => "<locked>",
        };
        let last_write = match self.last_write.try_lock() {
            Ok(last_write) if last_write.is_some() => "Some(\"<redacted>\")",
            Ok(_) => "None",
            Err(_) => "<locked>",
        };
        formatter
            .debug_struct("FileStore")
            .field("path", &self.path)
            .field("read_failed", &self.read_failed.load(Ordering::Relaxed))
            .field("baseline", &baseline)
            .field("last_write", &last_write)
            .finish()
    }
}

impl FileStore {
    /// Resolve the settings path from the environment.
    ///
    /// `NOSTALGIA_SETTINGS_PATH` is the cross-platform override (read once at
    /// startup), then `$XDG_CONFIG_HOME/nostalgia/settings.ini`, then
    /// `$HOME/.config/nostalgia/settings.ini`. An empty variable is treated as
    /// unset, and a relative `XDG_CONFIG_HOME` is ignored because the XDG Base
    /// Directory spec requires it to be absolute; when none resolves,
    /// persistence is disabled, which is reported on stderr so a launch that
    /// silently forgets every setting says why.
    #[must_use]
    pub fn from_environment() -> Self {
        let path = Self::environment_path();
        if let Some(report) = disabled_persistence_report(path.as_deref()) {
            eprintln!("{report}");
        }
        Self {
            path,
            read_failed: Arc::new(AtomicBool::new(false)),
            baseline: Arc::new(Mutex::new(None)),
            last_write: Arc::new(Mutex::new(None)),
        }
    }

    /// The settings path this process's environment resolves, or `None` when
    /// none does. Unlike [`Self::from_environment`] this prints nothing, so a
    /// caller that only needs the location (the remote-control socket's
    /// fallback directory) does not report disabled persistence.
    #[must_use]
    pub fn environment_path() -> Option<PathBuf> {
        Self::resolve_path(
            std::env::var_os("NOSTALGIA_SETTINGS_PATH"),
            std::env::var_os("XDG_CONFIG_HOME"),
            std::env::var_os("HOME"),
        )
    }

    /// Reads the resolved settings file read-only: the path from
    /// [`Self::environment_path`] (the silent resolver, so no
    /// persistence-disabled report), loaded with [`Self::at`]'s `load`. `None`
    /// means no path resolved or the load failed — a missing, malformed,
    /// unreadable, or stalled file, whose only reports are the loader's own
    /// stderr lines. Never writes: a caller that only needs what the file says
    /// goes through here so every read-only reader shares one failure rule.
    #[must_use]
    pub fn load_from_environment() -> Option<Settings> {
        Self::environment_path().and_then(|path| Self::at(path).load())
    }

    /// The one line a settings-location diagnostic prints: the resolved
    /// settings file path rendered when one resolves, or — when none does —
    /// the launch's persistence-disabled report, the same text
    /// [`from_environment`] prints on stderr, so the diagnostic and a launch
    /// that quietly forgets its settings say the same thing in the same words.
    /// Pure in the resolved path, so both wordings are testable without
    /// touching the environment.
    ///
    /// [`from_environment`]: Self::from_environment
    #[must_use]
    pub fn settings_location_line(path: Option<&Path>) -> String {
        match path {
            Some(path) => path.display().to_string(),
            None => disabled_persistence_report_text(),
        }
    }

    /// The settings file's path: the override, else the XDG config directory,
    /// else the home directory's `.config`, else `None`. Empty values count as
    /// unset. A relative `XDG_CONFIG_HOME` counts as unset: the XDG Base
    /// Directory spec requires an absolute path, and resolving a relative one
    /// would put the settings file under whatever directory the player happened
    /// to start in.
    #[must_use]
    fn resolve_path(
        override_path: Option<OsString>,
        xdg_config_home: Option<OsString>,
        home: Option<OsString>,
    ) -> Option<PathBuf> {
        let non_empty = |value: Option<OsString>| value.filter(|value| !value.is_empty());
        if let Some(path) = non_empty(override_path) {
            return Some(PathBuf::from(path));
        }
        if let Some(config_home) =
            non_empty(xdg_config_home).filter(|value| !starts_relative(Path::new(value)))
        {
            return Some(
                PathBuf::from(config_home)
                    .join("nostalgia")
                    .join("settings.ini"),
            );
        }
        non_empty(home).map(|home| {
            PathBuf::from(home)
                .join(".config")
                .join("nostalgia")
                .join("settings.ini")
        })
    }

    /// The offline browse cache file's path: [`cache::CACHE_FILE_NAME`] beside
    /// this store's resolved settings path, so `NOSTALGIA_SETTINGS_PATH` moves
    /// the cache with it and the XDG locations keep it next to the settings
    /// file. `None` when persistence is disabled (no path resolved) or the
    /// settings path has no parent directory to sit the cache in — the caller
    /// then skips the cache exactly as this store skips every save.
    ///
    /// [`cache::CACHE_FILE_NAME`]: crate::settings::cache::CACHE_FILE_NAME
    #[must_use]
    pub fn cache_path(&self) -> Option<PathBuf> {
        self.path
            .as_deref()
            .and_then(Path::parent)
            .filter(|dir| !dir.as_os_str().is_empty())
            .map(|dir| dir.join(crate::settings::cache::CACHE_FILE_NAME))
    }

    /// A store over an explicit path, for tests and callers that already know
    /// where the file belongs.
    #[must_use]
    pub fn at(path: PathBuf) -> Self {
        Self {
            path: Some(path),
            read_failed: Arc::new(AtomicBool::new(false)),
            baseline: Arc::new(Mutex::new(None)),
            last_write: Arc::new(Mutex::new(None)),
        }
    }
}

/// The largest settings file [`FileStore::load`] will read.
///
/// The file holds a fixed set of short lines, so a legitimate one is a few
/// hundred bytes. A much larger file is not this app's settings: an
/// accidentally overridden path, a corrupted file, or a file whose reported
/// length is meaningless must not be read into memory on the startup thread.
/// Oversized input is treated like an unreadable file, so the load falls back
/// to defaults and later saves leave it alone.
const MAX_SETTINGS_BYTES: u64 = 1024 * 1024;

/// The directory a save writes `path` into, or `None` when `path` has no
/// parent at all (the empty path). A bare relative file name such as
/// `settings.ini` has the empty path as its textual parent but lives in the
/// current directory, so it is checked there: a working directory another
/// account can write is no safer than any other settings directory.
fn settings_parent(path: &Path) -> Option<&Path> {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => Some(parent),
        Some(_) => Some(Path::new(".")),
        None => None,
    }
}

#[cfg(test)]
pub(super) use self::load::{
    oversized_settings_error, read_settings_file, read_settings_file_with,
};

#[cfg(test)]
mod tests;

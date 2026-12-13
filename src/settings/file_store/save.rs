//! [`SettingsWriter`] for [`FileStore`]: the read-merge-write save that keeps a
//! second player's changes, the guards that refuse a save which would destroy
//! a file this run never read, and the cross-process lock.

use std::io;
use std::path::Path;
use std::sync::PoisonError;
use std::sync::atomic::Ordering;

use super::super::Settings;
use super::super::atomic_write::{WriteOutcome, write_atomically_reported};
use super::super::seam::SettingsWriter;
#[cfg(test)]
use super::MERGE_COUNT;
use super::load::read_settings_file;
use super::lock::SettingsLock;
use super::reports::{
    foreign_settings_symlink_report, oversized_settings_save_report, settings_dir_create_report,
    settings_lock_failure_report, settings_merge_read_report, settings_write_report,
    unreadable_settings_save_report, unsafe_settings_dir_report,
};
use super::safety::{
    create_owner_only_dir, settings_directory_is_private, settings_link_target_directory_if_unsafe,
    settings_symlink_is_foreign,
};
use super::{FileStore, MAX_SETTINGS_BYTES, settings_parent};

impl SettingsWriter for FileStore {
    fn save(&self, settings: &Settings) {
        self.save_with(settings, write_atomically_reported);
    }
}

impl FileStore {
    /// [`SettingsWriter::save`] with the publishing write injected, so a test
    /// can make the rename succeed and the directory sync fail without
    /// relying on the OS to produce that failure.
    pub(super) fn save_with(
        &self,
        settings: &Settings,
        write: impl FnOnce(&Path, &str) -> WriteOutcome,
    ) {
        self.save_with_hooks(settings, write, || {});
    }

    /// [`Self::save_with`] with a hook run after the merge snapshot is built
    /// and before it is written, so a test can hold this save at the exact
    /// point where an unlocked second save would compute its own snapshot from
    /// the same old file.
    pub(super) fn save_with_hooks(
        &self,
        settings: &Settings,
        write: impl FnOnce(&Path, &str) -> WriteOutcome,
        after_merge: impl FnOnce(),
    ) {
        self.save_with_hooks_and_read(settings, write, read_settings_file, after_merge);
    }

    /// [`Self::save_with_hooks`] with the merge's file read injected, so a test
    /// can make the existing file unreadable at save time without relying on
    /// the OS to produce that failure.
    pub(super) fn save_with_hooks_and_read(
        &self,
        settings: &Settings,
        write: impl FnOnce(&Path, &str) -> WriteOutcome,
        read: impl Fn(&Path) -> io::Result<Vec<u8>>,
        after_merge: impl FnOnce(),
    ) {
        let read: &dyn Fn(&Path) -> io::Result<Vec<u8>> = &read;
        let Some(path) = self.path.as_ref() else {
            return;
        };
        // A save writes the whole snapshot the app has, which on a failed load
        // is built from defaults. Replacing a file whose contents could not be
        // read would destroy values the user still has, so refuse it and name
        // both the reason and how to recover.
        if self.read_failed.load(Ordering::Relaxed) {
            eprintln!("{}", unreadable_settings_save_report(path));
            return;
        }
        // The loader refuses a file larger than MAX_SETTINGS_BYTES, so writing
        // one would leave a file the next launch cannot read: it would start
        // from defaults and refuse every save for the rest of that run. Refuse
        // the oversized snapshot here instead, keeping the previous file.
        let text = settings.to_text();
        let length = u64::try_from(text.len()).unwrap_or(u64::MAX);
        if length > MAX_SETTINGS_BYTES {
            eprintln!("{}", oversized_settings_save_report(path, length));
            return;
        }
        if let Some(parent) = settings_parent(path) {
            if let Err(error) = create_owner_only_dir(parent) {
                eprintln!("{}", settings_dir_create_report(parent, &error));
                return;
            }
            match settings_directory_is_private(parent) {
                Ok(true) => {}
                Ok(false) => {
                    eprintln!("{}", unsafe_settings_dir_report(parent, path));
                    return;
                }
                Err(error) => {
                    eprintln!("{}", settings_write_report(path, &error));
                    return;
                }
            }
        }
        match settings_symlink_is_foreign(path) {
            Ok(false) => {}
            Ok(true) => {
                eprintln!("{}", foreign_settings_symlink_report(path));
                return;
            }
            Err(error) => {
                eprintln!("{}", settings_write_report(path, &error));
                return;
            }
        }
        match settings_link_target_directory_if_unsafe(path) {
            Ok(None) => {}
            Ok(Some(directory)) => {
                eprintln!("{}", unsafe_settings_dir_report(&directory, path));
                return;
            }
            Err(error) => {
                eprintln!("{}", settings_write_report(path, &error));
                return;
            }
        }
        // Hold the cross-process lock from the file read through the rename,
        // so a second player's read-merge-write cannot interleave with this
        // one and publish a snapshot that drops this save's change. A lock
        // that cannot be taken within the bound is reported and the save still
        // proceeds: refusing it would silently discard the user's setting.
        let _lock = match SettingsLock::acquire(path) {
            Ok(lock) => Some(lock),
            Err(error) => {
                eprintln!("{}", settings_lock_failure_report(path, &error));
                None
            }
        };
        // A second player may have written a setting this process has not
        // touched since it loaded; merge those values in before rendering the
        // replacement. A merge that leaves the snapshot unchanged — the steady
        // state, where the file still holds this process's own last save —
        // would render the identical snapshot again, so reuse the text already
        // rendered for the size check above. Rendering is the expensive part of
        // a save for a file carrying large saved lists.
        // The file holding the exact text this store last published is this
        // process's own last save, so there is nothing another player changed
        // to merge in. Comparing the bytes is much cheaper than parsing them
        // back into a snapshot and merging field by field, which a file
        // carrying large saved lists pays for on every save.
        let file_unchanged = self.file_holds_last_write(path, read);
        let merged = if file_unchanged {
            None
        } else {
            match self.merged_for_save(settings, read) {
                Some(merged) => Some(merged),
                // The existing file could not be read, so this process cannot
                // tell which of its values another player changed. Writing the
                // whole snapshot would silently drop the other player's
                // changes; leave the file as it was and report the skipped save.
                None => return,
            }
        };
        let text = match &merged {
            None => text,
            Some(merged) if *merged == *settings => text,
            Some(merged) => {
                // The merged snapshot can encode longer than this one (another
                // player's lists may be larger), so re-check the cap.
                let text = merged.to_text();
                let length = u64::try_from(text.len()).unwrap_or(u64::MAX);
                if length > MAX_SETTINGS_BYTES {
                    eprintln!("{}", oversized_settings_save_report(path, length));
                    return;
                }
                text
            }
        };
        after_merge();
        let outcome = write(path, &text);
        if let Err(error) = &outcome.result {
            eprintln!("{}", settings_write_report(path, error));
            if !outcome.published {
                return;
            }
        }
        // The file now holds `merged` — even when only the directory sync
        // after the rename failed — so that snapshot is the base for the next
        // save's merge. Leaving the load-time base standing would make a
        // field changed back to its loaded value look untouched (`mine ==
        // base`), and the merge would take the file's earlier value — this
        // process's own previous save — over the revert. An unpublished
        // failure above leaves the base alone, because the file did not take
        // `merged`.
        if outcome.published {
            let next_base = merged.unwrap_or_else(|| settings.clone());
            *self.baseline.lock().unwrap_or_else(PoisonError::into_inner) = Some(next_base);
            *self
                .last_write
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = Some(text);
        }
    }

    /// Whether the file still holds byte for byte the text this store last
    /// published, which means it holds this process's own last save and the
    /// merge would find nothing another player changed. A file that cannot be
    /// read, or that was rewritten since (by another process or an editor),
    /// answers `false`, so the save takes the full read-parse-merge path.
    fn file_holds_last_write(
        &self,
        path: &Path,
        read: &dyn Fn(&Path) -> io::Result<Vec<u8>>,
    ) -> bool {
        let last_write = self
            .last_write
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let Some(last_write) = last_write.as_ref() else {
            return false;
        };
        read(path).is_ok_and(|bytes| bytes == last_write.as_bytes())
    }
}

impl FileStore {
    /// `settings` with every field this process left at its load-time value
    /// replaced by the value currently in the file, so two players changing
    /// different settings keep each other's changes instead of the last save
    /// writing a whole stale snapshot.
    ///
    /// The whole snapshot is returned when there is no baseline (no successful
    /// load, which is the first run), when the current file is absent, or when
    /// a recognized line cannot be applied: a missing value in a damaged file
    /// would otherwise read as a default and replace a value this process
    /// kept. A file written entirely by the player parses with no reports, so
    /// its values are the other player's real snapshot. An unknown key — a
    /// newer player's setting this build does not have, or a typo — does not
    /// block the merge: every recognized field still parsed, so its other
    /// values are still merged instead of being overwritten by this process's
    /// stale copy. `None` means the existing file is present but could not be
    /// read, so the caller must not overwrite it with this process's snapshot:
    /// that would silently drop whatever the other player wrote.
    fn merged_for_save(
        &self,
        settings: &Settings,
        read: &dyn Fn(&Path) -> io::Result<Vec<u8>>,
    ) -> Option<Settings> {
        #[cfg(test)]
        MERGE_COUNT.with(|count| count.set(count.get() + 1));
        let Some(path) = self.path.as_ref() else {
            return Some(settings.clone());
        };
        let base = self
            .baseline
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let Some(base) = base else {
            return Some(settings.clone());
        };
        let bytes = match read(path) {
            Ok(bytes) => bytes,
            // A file that disappeared between the last-write check and the
            // merge is the first-run shape again: there is nothing to merge.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Some(settings.clone());
            }
            Err(error) => {
                eprintln!("{}", settings_merge_read_report(path, &error));
                return None;
            }
        };
        let Some(theirs) = Settings::from_text_for_merge(&String::from_utf8_lossy(&bytes)) else {
            return Some(settings.clone());
        };
        Some(settings.merged_with(&base, &theirs))
    }
}

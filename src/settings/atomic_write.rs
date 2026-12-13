//! Crash-safe replacement of the settings file and cleanup of the temp files a
//! killed save leaves behind: [`write_atomically`] stages a hidden sibling —
//! opened exclusively, so whatever already sits at a drawn sibling name is
//! never truncated or written through — and renames it over the target, and
//! [`sweep_stale_temporaries`] removes siblings old enough to be debris.

use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use crate::report_text::report_path;

/// The mode (`st_mode` permission bits) a brand-new settings file is staged
/// and published with. The file can carry the `MusicKit` sign-in's user token
/// (`music_kit_user_token=`), so it must be readable by its owner alone —
/// the same owner-only file the sign-in bootstrap directory gets — whatever
/// the process umask is; the explicit set after the staged bytes are written
/// is what makes the published file umask-proof.
///
/// [`set_staged_mode`]: fn@set_staged_mode
#[cfg(unix)]
const NEW_SETTINGS_FILE_MODE: u32 = 0o600;

/// How many sibling names a save may draw when each one is already taken
/// before it gives the save up: a stale sibling from a killed save or a
/// planted entry must not block the save, but the draw is bounded so a
/// directory filled with siblings cannot spin the save forever.
const MAX_STAGE_OPEN_ATTEMPTS: u32 = 4;

/// The hidden-sibling name prefix [`temporary_sibling`] stages under.
fn temporary_prefix(path: &Path) -> Option<String> {
    let file_name = path.file_name()?;
    Some(format!(".{}.tmp-", file_name.to_string_lossy()))
}

/// How long a temp file must sit untouched before a load treats it as debris
/// from a killed save rather than a save still in progress.
const STALE_TEMP_AGE: Duration = Duration::from_secs(600);

/// Remove sibling temp files left by a save whose process died before it could
/// rename or clean up. A fresh temp may belong to an in-flight save in another
/// process, so only files older than [`STALE_TEMP_AGE`] are removed.
pub(super) fn sweep_stale_temporaries(path: &Path) {
    sweep_temporaries_older_than(path, STALE_TEMP_AGE);
}

fn sweep_temporaries_older_than(path: &Path, max_age: Duration) {
    // Saves stage beside the file a symlink points at, so sweep there.
    let path = &resolve_symlink(path);
    // A bare file name such as `settings.ini` lives in the current directory.
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let Some(prefix) = temporary_prefix(path) else {
        return;
    };
    let Ok(entries) = std::fs::read_dir(parent) else {
        return;
    };
    let now = SystemTime::now();
    for entry in entries.flatten() {
        if !entry.file_name().to_string_lossy().starts_with(&prefix) {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if !metadata.is_file() {
            continue;
        }
        let Ok(modified) = metadata.modified() else {
            continue;
        };
        let Ok(age) = now.duration_since(modified) else {
            continue;
        };
        if age >= max_age {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// The file a symlink at `path` points at; a dangling link or a missing file
/// keeps the path as given. Both atomic-write entry points and the stale-temp
/// sweep use it so they agree on the directory that holds temp files.
fn resolve_symlink(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// A sibling of `path` to stage a replacement in. The process id and a
/// per-process counter keep concurrent saves (and concurrent processes) from
/// staging into the same file.
fn temporary_sibling(path: &Path) -> PathBuf {
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let mut name = OsString::from(".");
    if let Some(file_name) = path.file_name() {
        name.push(file_name);
    }
    name.push(format!(
        ".tmp-{}-{}",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    path.with_file_name(name)
}

/// Replace `path` (or, for a symlink, the file it points at) with `text` by
/// writing a sibling temp file of that file, syncing it, and
/// renaming it over the target, so a process killed mid-write leaves the
/// previous file intact instead of a truncated one. A failed write, sync, or
/// rename removes the temp file and reports the error. The containing
/// directory is synced after the rename so the new name survives a power loss;
/// a failure there is reported although the new file is already in place.
pub(super) fn write_atomically(path: &Path, text: &str) -> io::Result<()> {
    write_atomically_syncing(path, text, File::sync_all, sync_parent_directory)
}

/// Flush the directory entry of `path` (the rename) to disk. Directories
/// cannot be opened for syncing on non-Unix platforms, where this does nothing.
pub(super) fn sync_parent_directory(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        File::open(parent)?.sync_all()
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Ok(())
    }
}

/// A write's result and whether its rename published the new file.
///
/// The rename happens before the directory sync, so a failed sync is reported
/// while the new file is already in place. A caller that keeps state tied to
/// the file (the settings save's merge base, say) must advance it when
/// `published` is true even if `result` is an error; only an unpublished
/// failure leaves the previous file intact.
pub(super) struct WriteOutcome {
    /// Whether the rename published the new file, even when the later
    /// directory sync failed.
    pub(super) published: bool,
    /// The write's result: an error can come before the rename (the old file
    /// is still in place) or after it (the new file is published).
    pub(super) result: io::Result<()>,
}

/// [`write_atomically`] with its publication state reported, so a caller can
/// tell a failure before the rename (the old file is still in place) from one
/// after it (the new file is in place and only the directory sync failed).
pub(super) fn write_atomically_reported(path: &Path, text: &str) -> WriteOutcome {
    write_atomically_syncing_reported(path, text, File::sync_all, sync_parent_directory)
}

/// [`write_atomically`] with the flush steps injected. The file sync runs after the
/// bytes are written and before the rename: without it a delayed-allocation
/// filesystem could report ENOSPC during writeback after the rename already
/// replaced the previous file, and a crash could persist the rename without
/// the new contents. `sync_directory` runs only after a successful rename.
pub(super) fn write_atomically_syncing(
    path: &Path,
    text: &str,
    sync: impl FnOnce(&File) -> io::Result<()>,
    sync_directory: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    write_atomically_syncing_reported(path, text, sync, sync_directory).result
}

/// [`write_atomically_syncing`] with the flush steps injected and the rename's
/// publication state reported.
pub(super) fn write_atomically_syncing_reported(
    path: &Path,
    text: &str,
    sync: impl FnOnce(&File) -> io::Result<()>,
    sync_directory: impl FnOnce(&Path) -> io::Result<()>,
) -> WriteOutcome {
    // Resolve once so the directory synced is the one the rename happened in.
    let path = resolve_symlink(path);
    let mut published = false;
    let result = write_atomically_with(&path, |file| {
        file.write_all(text.as_bytes())?;
        sync(file)?;
        Ok(())
    })
    .and_then(|()| {
        published = true;
        sync_directory(&path)
    });
    WriteOutcome { published, result }
}

/// The owner-only mode (`st_mode` permission bits) the staged replacement is
/// published with, resolved before its bytes are written: a target that already
/// exists keeps its owner bits, but every group and world bit is dropped, and
/// owner read/write are set so the published file stays usable by its owner.
/// The settings file can carry the `MusicKit` user token, so an existing file
/// written before the owner-only guarantee — or by another tool, with a
/// permissive umask — must not publish that token to other accounts just because
/// it happened to be group- or world-readable. `None` when the target does not
/// exist, which publishes the new file owner-only too.
#[cfg(unix)]
fn existing_stage_mode(path: &Path) -> io::Result<Option<std::fs::Permissions>> {
    use std::os::unix::fs::PermissionsExt;
    match std::fs::metadata(path) {
        Ok(metadata) => {
            let mode = (metadata.permissions().mode() & 0o700) | NEW_SETTINGS_FILE_MODE;
            Ok(Some(std::fs::Permissions::from_mode(mode)))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}
#[cfg(not(unix))]
fn existing_stage_mode(path: &Path) -> io::Result<Option<std::fs::Permissions>> {
    let _ = path;
    Ok(None)
}

/// Opens the staged replacement file at a fresh sibling name, exclusively.
/// The staged settings can carry the sign-in token, so whatever already sits
/// at a drawn sibling name — a crashed save's leftover temp, or an entry a
/// hostile local account planted at the predictable name — is never
/// truncated or written through; drawing that name fails and the save
/// retries with the next sibling (up to [`MAX_STAGE_OPEN_ATTEMPTS`] draws),
/// so a stale temp does not block the save. A failure that is not a taken
/// name is returned at once.
fn open_staged_file_beside(
    path: &Path,
    existing: Option<std::fs::Permissions>,
) -> io::Result<(PathBuf, File)> {
    open_staged_file_beside_drawing(existing, || temporary_sibling(path))
}

/// [`open_staged_file_beside`] with the sibling names injected: production
/// draws them from [`temporary_sibling`], while a test supplies fixed names so
/// it exercises the collision path instead of racing the process-wide counter.
/// When every draw is taken, the error keeps [`io::ErrorKind::AlreadyExists`]
/// and names the draw bound and the last name tried, so a save blocked by a
/// stale temp or a planted entry says so instead of reading as a permissions
/// problem.
fn open_staged_file_beside_drawing(
    existing: Option<std::fs::Permissions>,
    mut draw: impl FnMut() -> PathBuf,
) -> io::Result<(PathBuf, File)> {
    let mut last_taken = None;
    for _ in 0..MAX_STAGE_OPEN_ATTEMPTS {
        let temporary = draw();
        match open_staged_file(&temporary, existing.clone()) {
            Ok(file) => return Ok((temporary, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                last_taken = Some((temporary, error));
            }
            Err(error) => return Err(error),
        }
    }
    match last_taken {
        Some((last_name, cause)) => Err(stage_names_exhausted_error(&last_name, cause)),
        None => Err(io::Error::other(
            "the staged replacement could not be opened",
        )),
    }
}

/// The error for a staging save whose bounded draws all landed on taken
/// sibling names: names the draw bound and the last name tried (escaped, since
/// it derives from the target path), and points at the stale or planted
/// siblings that must be removed.
fn stage_names_exhausted_error(last_name: &Path, cause: io::Error) -> io::Error {
    io::Error::new(
        io::ErrorKind::AlreadyExists,
        format!(
            "could not stage the replacement: all {MAX_STAGE_OPEN_ATTEMPTS} drawn sibling \
             names were already taken, most recently {} ({cause}); a stale temporary from a \
             killed save or a planted entry is in the way, so remove the hidden staging \
             siblings beside the target and try again",
            report_path(last_name)
        ),
    )
}

/// Create the staged replacement file already carrying the owner-only mode it
/// will end up with (see [`existing_stage_mode`]) and exclusively, so no
/// interval exists between the staging and the rename where the staged
/// settings (which can carry the sign-in token) are readable beyond the mode
/// the rename publishes them under, and so an existing entry at the name is
/// never followed.
#[cfg(unix)]
fn open_staged_file(temporary: &Path, existing: Option<std::fs::Permissions>) -> io::Result<File> {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(
            existing
                .map(|permissions| permissions.mode())
                .unwrap_or(NEW_SETTINGS_FILE_MODE),
        )
        .open(temporary)
}
/// On non-Unix platforms settings-file permission bits do not apply, so the
/// staged file is created the default exclusive way.
#[cfg(not(unix))]
fn open_staged_file(temporary: &Path, existing: Option<std::fs::Permissions>) -> io::Result<File> {
    let _ = existing;
    File::create_new(temporary)
}

/// Apply the owner-only mode exactly: `open`'s mode argument is filtered by
/// the process umask, so the staging mode alone could have dropped a
/// pre-existing owner bit, and this also clears any group or world bit an
/// older target carried (see [`existing_stage_mode`]).
#[cfg(unix)]
fn set_staged_mode(temporary: &Path, existing: Option<std::fs::Permissions>) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mode = existing
        .map(|permissions| permissions.mode())
        .unwrap_or(NEW_SETTINGS_FILE_MODE);
    std::fs::set_permissions(temporary, std::fs::Permissions::from_mode(mode))
}
#[cfg(not(unix))]
fn set_staged_mode(temporary: &Path, existing: Option<std::fs::Permissions>) -> io::Result<()> {
    let _ = (temporary, existing);
    Ok(())
}

/// Writes `path`'s replacement through a staging file beside it, then renames
/// that into place, so a failure mid-write leaves the previous file intact. The
/// caller supplies `write_temporary`, which fills the open staging file; a
/// staging file left behind by a failing step is removed best-effort, and that
/// cleanup error never replaces the write's own error.
pub(super) fn write_atomically_with(
    path: &Path,
    write_temporary: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    // Rename over the file a symlink points at, not over the link itself; a
    // dangling link or a missing file keeps the path as given.
    let resolved = resolve_symlink(path);
    let path = resolved.as_path();
    let existing = existing_stage_mode(path)?;
    let (temporary, mut staged) = open_staged_file_beside(path, existing.clone())?;
    let result = write_temporary(&mut staged)
        .and_then(|()| set_staged_mode(&temporary, existing))
        .and_then(|()| std::fs::rename(&temporary, path));
    if result.is_err() {
        // Best effort: do not mask the write error with a cleanup error.
        let _ = std::fs::remove_file(&temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{age_file, scratch_dir};

    // A save killed mid-write must not truncate the previous file: the
    // replacement is staged aside, and a failure removes the staging file.
    #[test]
    fn a_failed_half_write_leaves_the_previous_settings_file_intact() {
        let root = scratch_dir("half-write");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("settings.ini");
        std::fs::write(&path, "volume=0.25\n").unwrap();

        let error = write_atomically_with(&path, |file| {
            // Model a disk filling up after the first few bytes.
            file.write_all(b"volume=0.9\nre")?;
            Err(io::Error::other("disk full"))
        })
        .unwrap_err();

        assert_eq!(error.to_string(), "disk full");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "volume=0.25\n");
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
        std::fs::remove_dir_all(&root).unwrap();
    }

    // A brand-new settings file is published owner-only, whatever the umask:
    // the file can carry the `music_kit_user_token=` sign-in token, and its
    // mode must not depend on the umask the save happened to run under.
    #[cfg(unix)]
    #[test]
    fn a_new_settings_file_is_written_owner_only_whatever_the_umask() {
        use std::os::unix::fs::PermissionsExt;

        let root = scratch_dir("new-mode");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("settings.ini");

        write_atomically(&path, "volume=0.9\nmusic_kit_user_token=x.y.z\n").unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);

        // Model the most restrictive umask (0777): the staged file is created
        // with no permission bits at all, so only the set after the write can
        // still publish it owner-only. The open descriptor keeps writing
        // through the cleared mode.
        let path = root.join("stripped.ini");
        write_atomically_with(&path, |file| {
            file.set_permissions(std::fs::Permissions::from_mode(0o000))?;
            file.write_all(b"volume=0.9\nmusic_kit_user_token=x.y.z\n")
        })
        .unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        std::fs::remove_dir_all(&root).unwrap();
    }

    // A target whose metadata cannot be read fails the save instead of being
    // mistaken for a brand-new file and replaced: a symlink loop is not a
    // missing file, and replacing it would drop the link and its mode.
    #[cfg(unix)]
    #[test]
    fn an_unreadable_target_metadata_fails_the_save() {
        let root = scratch_dir("metadata-error");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("settings.ini");
        std::os::unix::fs::symlink(&path, &path).unwrap();

        assert!(write_atomically(&path, "volume=0.9\n").is_err());
        assert!(std::fs::symlink_metadata(&path).unwrap().is_symlink());
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
        std::fs::remove_dir_all(&root).unwrap();
    }

    fn staged_sibling(root: &Path, suffix: u64) -> PathBuf {
        root.join(format!(".settings.ini.tmp-{}-{suffix}", std::process::id()))
    }

    // The staged sibling is opened exclusively: an entry planted at the
    // predictable sibling name — here a symlink to another account's file — is
    // never truncated or written through, so a save cannot be turned into a
    // writer for a file its owner does not control. Every sibling name the save
    // may draw is taken, so the staging reports the taken-name error and the
    // planted target keeps its bytes.
    #[cfg(unix)]
    #[test]
    fn a_planted_link_at_the_staged_sibling_name_is_never_followed() {
        use std::os::unix::fs::symlink;

        let root = scratch_dir("planted-link");
        std::fs::create_dir_all(&root).unwrap();
        let planted_target = root.join("planted-target");
        std::fs::write(&planted_target, "planted bytes\n").unwrap();
        for suffix in 0..u64::from(MAX_STAGE_OPEN_ATTEMPTS) {
            symlink(&planted_target, staged_sibling(&root, suffix)).unwrap();
        }

        let mut next = 0;
        let result = open_staged_file_beside_drawing(None, || {
            let sibling = staged_sibling(&root, next);
            next += 1;
            sibling
        });
        match result {
            Err(error) => {
                assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
                let message = error.to_string();
                assert!(
                    message.contains(&MAX_STAGE_OPEN_ATTEMPTS.to_string()),
                    "the error names the draw bound: {message}"
                );
                assert!(
                    message.contains("already taken"),
                    "the error names the taken names: {message}"
                );
                let last = staged_sibling(&root, u64::from(MAX_STAGE_OPEN_ATTEMPTS) - 1);
                assert!(
                    message.contains(&report_path(&last)),
                    "the error names the last sibling tried: {message}"
                );
            }
            Ok(_) => panic!("a planted sibling must never be opened"),
        }
        assert_eq!(
            std::fs::read_to_string(&planted_target).unwrap(),
            "planted bytes\n"
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    // A staging name derived from a target the settings path variable can
    // carry terminal controls in: the exhausted-draw error escapes it rather
    // than writing the controls to the terminal, and keeps already-exists so
    // a caller can still treat the failure as a collision.
    #[test]
    fn an_exhausted_stage_name_error_escapes_the_last_name() {
        let last = Path::new("/cfg/nostalgia\u{1b}[31m\n/.settings.ini.tmp-1-3");
        let error =
            stage_names_exhausted_error(last, io::Error::from(io::ErrorKind::AlreadyExists));

        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        let message = error.to_string();
        assert!(!message.contains('\u{1b}'), "{message}");
        assert!(!message.contains('\n'), "{message}");
        assert!(message.contains("\\u{1b}[31m\\n"), "{message}");
    }

    // A sibling name already taken by a regular file — a killed save's stale
    // temp — must not block the save, and must not be reused: the save draws
    // the next sibling and stages there, leaving the taken file's bytes alone
    // until the stale-temp sweep removes it.
    #[test]
    fn a_taken_staged_sibling_name_does_not_block_the_save() {
        let root = scratch_dir("taken-sibling");
        std::fs::create_dir_all(&root).unwrap();
        let taken = staged_sibling(&root, 0);
        std::fs::write(&taken, "taken\n").unwrap();
        let fresh = staged_sibling(&root, 1);

        let mut drawn = [taken.clone(), fresh.clone()].into_iter();
        let (staged, mut file) =
            open_staged_file_beside_drawing(None, || drawn.next().unwrap()).unwrap();
        assert_eq!(staged, fresh);
        file.write_all(b"volume=0.9\n").unwrap();
        drop(file);

        assert_eq!(std::fs::read_to_string(&staged).unwrap(), "volume=0.9\n");
        assert_eq!(std::fs::read_to_string(&taken).unwrap(), "taken\n");
        std::fs::remove_dir_all(&root).unwrap();
    }

    // The sweep removes only this settings file's own temp siblings, and only
    // the ones old enough to be debris: a fresh sibling may belong to a save
    // still in flight, and another file's temp or an unrelated file is not
    // this file's to remove.
    #[test]
    fn sweep_removes_a_stale_temp_and_keeps_fresh_or_unrelated_files() {
        let root = scratch_dir("sweep-arms");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("settings.ini");
        std::fs::write(&path, "volume=0.25\n").unwrap();

        let stale = root.join(".settings.ini.tmp-999-0");
        std::fs::write(&stale, "volume=0.9\nre").unwrap();
        age_file(&stale, 1200);
        let fresh = root.join(".settings.ini.tmp-999-1");
        std::fs::write(&fresh, "volume=0.9\n").unwrap();
        let other_target = root.join(".browse-cache.ini.tmp-999-0");
        std::fs::write(&other_target, "rows").unwrap();
        age_file(&other_target, 1200);
        let unrelated = root.join("notes.txt");
        std::fs::write(&unrelated, "keep").unwrap();
        age_file(&unrelated, 1200);

        sweep_temporaries_older_than(&path, STALE_TEMP_AGE);

        assert!(!stale.exists());
        assert!(fresh.exists());
        assert!(other_target.exists());
        assert!(unrelated.exists());
        std::fs::remove_dir_all(&root).unwrap();
    }

    // A temp whose modified time is ahead of this process's clock cannot have
    // its age measured, so the sweep must keep it rather than treat it as
    // infinitely old; the zero max age would otherwise remove every temp it
    // could measure.
    #[test]
    fn sweep_keeps_a_temp_whose_modified_time_is_ahead_of_the_clock() {
        let root = scratch_dir("sweep-future");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("settings.ini");
        std::fs::write(&path, "volume=0.25\n").unwrap();
        let future = root.join(".settings.ini.tmp-999-0");
        std::fs::write(&future, "volume=0.9\nre").unwrap();
        let file = File::options().write(true).open(&future).unwrap();
        file.set_modified(SystemTime::now() + Duration::from_secs(3600))
            .unwrap();

        sweep_temporaries_older_than(&path, Duration::ZERO);

        assert!(future.exists());
        std::fs::remove_dir_all(&root).unwrap();
    }

    // A symlinked settings file must stay a symlink: the save replaces the
    // file it points at, and publishes it owner-only rather than carrying a
    // group/world bit the target had.
    #[cfg(unix)]
    #[test]
    fn saving_through_a_symlink_updates_its_target_and_publishes_owner_only() {
        use std::os::unix::fs::PermissionsExt;

        let root = scratch_dir("symlink");
        std::fs::create_dir_all(&root).unwrap();
        let target = root.join("real.ini");
        std::fs::write(&target, "volume=0.25\n").unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o640)).unwrap();
        let link = root.join("settings.ini");
        std::os::unix::fs::symlink(&target, &link).unwrap();

        write_atomically(&link, "volume=0.9\n").unwrap();

        assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "volume=0.9\n");
        let mode = std::fs::metadata(&target).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        std::fs::remove_dir_all(&root).unwrap();
    }

    // An existing settings file that is group/world-readable — created before
    // the owner-only guarantee, or by another tool with a permissive umask —
    // must be republished owner-only when a save carries the sign-in token.
    // Keeping its old mode would leave the token readable by another local
    // account whenever the settings directory is traversable.
    #[cfg(unix)]
    #[test]
    fn saving_over_a_world_readable_file_republishes_it_owner_only() {
        use std::os::unix::fs::PermissionsExt;

        let root = scratch_dir("existing-mode");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("settings.ini");
        std::fs::write(&path, "volume=0.25\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();

        write_atomically(&path, "volume=0.9\nmusic_kit_user_token=x.y.z\n").unwrap();

        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        std::fs::remove_dir_all(&root).unwrap();
    }

    // The staged bytes are synced before the rename replaces the old file, and
    // a failing sync (a delayed-allocation ENOSPC) keeps the old file intact.
    #[test]
    fn staged_settings_are_synced_before_the_rename_and_a_failed_sync_keeps_the_old_file() {
        let root = scratch_dir("sync-first");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("settings.ini");
        std::fs::write(&path, "volume=0.25\n").unwrap();

        let mut synced_with_old_target = false;
        write_atomically_syncing(
            &path,
            "volume=0.9\n",
            |file| {
                synced_with_old_target = std::fs::read_to_string(&path).unwrap() == "volume=0.25\n";
                file.sync_all()
            },
            |_| Ok(()),
        )
        .unwrap();
        assert!(synced_with_old_target);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "volume=0.9\n");

        let mut directory_synced = false;
        let error = write_atomically_syncing(
            &path,
            "volume=0.1\n",
            |_| Err(io::Error::other("no space left")),
            |_| {
                directory_synced = true;
                Ok(())
            },
        )
        .unwrap_err();
        assert!(!directory_synced);
        assert_eq!(error.to_string(), "no space left");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "volume=0.9\n");
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
        std::fs::remove_dir_all(&root).unwrap();
    }

    // The directory is synced after the rename, so the new file is already in
    // place when it runs, and its failure is reported rather than swallowed.
    #[test]
    fn the_directory_is_synced_after_the_rename_and_its_failure_is_reported() {
        let root = scratch_dir("dir-sync");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("settings.ini");
        std::fs::write(&path, "volume=0.25\n").unwrap();

        let mut contents_at_sync = String::new();
        let error = write_atomically_syncing(&path, "volume=0.9\n", File::sync_all, |target| {
            contents_at_sync = std::fs::read_to_string(target).unwrap();
            Err(io::Error::other("directory sync failed"))
        })
        .unwrap_err();

        assert_eq!(contents_at_sync, "volume=0.9\n");
        assert_eq!(error.to_string(), "directory sync failed");
        sync_parent_directory(&path).unwrap();
        std::fs::remove_dir_all(&root).unwrap();
    }

    // The directory sync after a save through a symlink targets the file the
    // rename replaced, not the link.
    #[cfg(unix)]
    #[test]
    fn the_directory_sync_follows_a_symlink_to_the_target() {
        let root = scratch_dir("symlink-dir-sync");
        std::fs::create_dir_all(&root).unwrap();
        let target = root.join("real.ini");
        std::fs::write(&target, "volume=0.25\n").unwrap();
        let link = root.join("settings.ini");
        std::os::unix::fs::symlink(&target, &link).unwrap();

        let mut synced = None;
        write_atomically_syncing(&link, "volume=0.9\n", File::sync_all, |dir_target| {
            synced = Some(dir_target.to_path_buf());
            Ok(())
        })
        .unwrap();

        assert_eq!(synced, Some(std::fs::canonicalize(&target).unwrap()));
        std::fs::remove_dir_all(&root).unwrap();
    }
}

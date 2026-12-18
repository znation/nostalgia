//! The filesystem guards around the settings file: create a missing settings
//! directory owner-only, and refuse a directory or settings symlink another
//! account owns, so the token-bearing file cannot be planted or redirected.

use std::io;
use std::path::{Path, PathBuf};

/// Creates `directory`, including any component above it that does not yet
/// exist, owner-only on Unix: each directory it creates is made with `0o700`
/// at creation, so its mode cannot gain group or world bits whatever the
/// umask — the same owner-only dir the sign-in bootstrap page gets. Where
/// directory modes do not apply it behaves like `create_dir_all`. An existing
/// component is left exactly as it is: `create_dir_all` would not have changed
/// its mode either.
///
/// The directory holds the settings file, whose content can carry the
/// `MusicKit` sign-in token, and the sibling temp files a save stages before
/// the rename. A settings directory created with the platform default mode is
/// group- or world-writable under permissive umasks (a `002` umask alone
/// yields `0775`), which would let another account sharing those rights plant
/// a sibling at the save's temp name and read the staged token through it —
/// the same exposure the settings file's own `0600` staging closed.
///
/// The save, the browse cache, and the remote-control listener all build a
/// missing settings tree through this function: the listener can start before
/// the first save when the socket falls back beside the settings file, so a
/// directory it created at the umask default would leave the later save's
/// owner-only guard refusing to write.
///
/// # Errors
///
/// Returns the error creating the tree failed with, reported by the
/// [`SettingsWriter for FileStore`] save like `create_dir_all`'s was.
#[cfg(unix)]
pub(crate) fn create_owner_only_dir(directory: &Path) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;

    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    builder.mode(SETTINGS_DIR_MODE);
    builder.create(directory)
}

/// Directory permission bits do not apply on non-Unix platforms, so the tree
/// is created the default-way like `create_dir_all` built it.
#[cfg(not(unix))]
pub(crate) fn create_owner_only_dir(directory: &Path) -> io::Result<()> {
    std::fs::DirBuilder::new().recursive(true).create(directory)
}

/// The mode (`st_mode` permission bits) a settings directory the save creates
/// is made with. See [`create_owner_only_dir`].
#[cfg(unix)]
const SETTINGS_DIR_MODE: u32 = 0o700;

/// Whether `directory` is private enough to hold the token-bearing settings
/// file on Unix: it is a directory owned by this process's effective user and
/// carries no group or other write bit. A save never tightens an existing
/// directory (see [`create_owner_only_dir`]), so a legacy `0775` or `0777`
/// directory would let another account plant or replace the settings file —
/// for example with a symlink the save would follow — and publish the token
/// through it; such a save is refused instead. Ownership is checked as well as
/// the mode: a directory owned by another account is writable by that account
/// even when its mode is `0755`, so it could plant the settings file or a link
/// at it. The remote-control listener uses the same check before it binds its
/// socket, because a directory another account controls lets that account
/// replace the socket path the listener's path-based permission change
/// follows. Directory modes do not apply on non-Unix platforms, where this
/// always answers `true`.
#[cfg(unix)]
pub(crate) fn settings_directory_is_private(directory: &Path) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt;

    let metadata = std::fs::metadata(directory)?;
    if !path_is_private(directory)? {
        return Ok(false);
    }
    Ok(directory_is_private(
        metadata.is_dir(),
        metadata.mode(),
        metadata.uid(),
        effective_uid(),
    ))
}

/// Whether `directory` is private enough to create the remote-control socket
/// in on Unix: it is a directory owned by this process's effective user,
/// carries no group or other write bit, and is not searchable by group or
/// other accounts.
///
/// This is stricter than [`settings_directory_is_private`] because a Unix
/// socket is created by `bind` with the umask's mode (for a typical `022`
/// umask, `0755`) and only then chmodded to `0600` (see `src/ipc/unix.rs`). In
/// a directory another account can search, that account could connect during
/// that window and keep the descriptor after the chmod, then drive the
/// player. Requiring the group and other execute bits to be clear keeps that
/// account from reaching the path even while the socket's own mode is still
/// permissive. The write and ownership checks are the save's, so this still
/// refuses a directory another account controls. Directory modes do not apply
/// on non-Unix platforms, where this always answers `true`.
#[cfg(unix)]
pub(crate) fn socket_directory_is_private(directory: &Path) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt;

    let metadata = std::fs::metadata(directory)?;
    if !path_is_private(directory)? {
        return Ok(false);
    }
    Ok(directory_is_private(
        metadata.is_dir(),
        metadata.mode(),
        metadata.uid(),
        effective_uid(),
    ) && metadata.mode() & 0o011 == 0)
}

/// Socket directory modes do not apply on non-Unix platforms, so this always
/// answers `true`.
#[cfg(not(unix))]
pub(crate) fn socket_directory_is_private(_directory: &Path) -> io::Result<bool> {
    Ok(true)
}

/// Whether every component of `directory`'s path can be trusted not to
/// redirect it, on Unix. The final directory's own metadata can be private
/// while an ancestor is writable by another account, which can then replace a
/// component with a symlink to a directory it chooses. Checking only the final
/// directory would follow that link and accept the target because it is
/// private too, so the save or load would write into, or read from, a path the
/// other account picked.
///
/// Two walks cover both halves of that path: the textual ancestors catch a
/// symlink component planted in a writable ancestor (the link's own metadata,
/// as `metadata` would follow it and hide the writable ancestor), and the
/// canonical target's ancestors catch a writable ancestor above whatever a
/// trusted symlink points at. A component is trusted when it is owned by this
/// process's effective user or root and is not writable by group or other
/// accounts, or when it is sticky and so not replaceable by those accounts. A
/// symlink is trusted by its owner alone here; its target is covered by the
/// canonical walk.
#[cfg(unix)]
fn path_is_private(directory: &Path) -> io::Result<bool> {
    let absolute: PathBuf = if directory.is_absolute() {
        directory.to_path_buf()
    } else {
        std::env::current_dir()?.join(directory)
    };
    if !ancestors_are_trusted(&absolute)? {
        return Ok(false);
    }
    ancestors_are_trusted(&std::fs::canonicalize(&absolute)?)
}

/// Whether every ancestor of `path` is a component another account cannot
/// replace. See [`path_is_private`].
#[cfg(unix)]
fn ancestors_are_trusted(path: &Path) -> io::Result<bool> {
    for component in path.ancestors() {
        if component.as_os_str().is_empty() {
            continue;
        }
        if !component_is_trusted(component)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether one path component is owned by this process's effective user or
/// root and cannot be replaced by another account. See [`path_is_private`].
#[cfg(unix)]
fn component_is_trusted(component: &Path) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt;

    let metadata = std::fs::symlink_metadata(component)?;
    let owner = metadata.uid();
    if owner != effective_uid() && owner != 0 {
        return Ok(false);
    }
    if metadata.file_type().is_symlink() {
        return Ok(true);
    }
    if !metadata.is_dir() {
        return Ok(false);
    }
    let mode = metadata.mode();
    // A sticky directory only lets its owner (already trusted) rename or
    // remove entries, so group and other write bits there cannot redirect a
    // component; a non-sticky one lets them replace it.
    Ok(mode & 0o1000 != 0 || mode & 0o022 == 0)
}

/// Whether a directory with `is_directory`, `mode`, and `owner` belongs to
/// `effective_uid` and cannot be written by group or other accounts. Kept pure
/// so the owner rule is testable with a chosen effective user, which a test
/// cannot otherwise become on a shared host.
#[cfg(unix)]
pub(crate) fn directory_is_private(
    is_directory: bool,
    mode: u32,
    owner: u32,
    effective_uid: u32,
) -> bool {
    is_directory && mode & 0o022 == 0 && owner == effective_uid
}

/// Whether an opened settings or cache file's `owner` is this process's
/// effective user.
///
/// The directory walk above checks the components holding the file, and
/// [`settings_symlink_is_foreign`] checks a
/// symlink at its name, but neither sees the owner of a regular file there. A
/// settings directory a legacy install left group-writable let another account
/// create the settings or cache file itself; tightening the directory
/// afterwards does not change that file's owner, and a file that account made
/// `0600` has no group or world bit for [`tighten_settings_file_permissions`]
/// to drop. Its `music_kit_user_token=` would then seed a session for that
/// account, its `skin=` path would be read at launch, and its
/// `browse-cache.json` rows would be served as this account's library. Kept
/// pure so the owner rule is testable with a chosen effective user, which a
/// test cannot otherwise become on a shared host.
#[cfg(unix)]
pub(crate) fn settings_file_owner_is_trusted(owner: u32, effective_uid: u32) -> bool {
    owner == effective_uid
}

/// File ownership does not apply on non-Unix platforms, so this always answers
/// `true`.
#[cfg(not(unix))]
pub(crate) fn settings_file_owner_is_trusted(_owner: u32, _effective_uid: u32) -> bool {
    true
}

/// This process's effective user id, the account whose files a save may trust.
#[cfg(unix)]
pub(crate) fn effective_uid() -> u32 {
    rustix::process::geteuid().as_raw()
}

/// User ids do not apply on non-Unix platforms, where the file-owner check is a
/// no-op; this keeps the reader's injected owner argument typed the same.
#[cfg(not(unix))]
pub(crate) fn effective_uid() -> u32 {
    0
}

/// Directory modes do not apply on non-Unix platforms, so this always
/// answers `true`.
#[cfg(not(unix))]
pub(crate) fn settings_directory_is_private(_directory: &Path) -> io::Result<bool> {
    Ok(true)
}

/// Drops every group and world permission bit from an opened settings file on
/// Unix, leaving owner read/write set, so a token-bearing file restored from a
/// backup or written by another tool with a permissive umask cannot stay
/// readable by other local accounts until some later save happens to replace
/// it. The change is made through the already-open handle, so a symlink
/// swapped in after the load's link guard cannot redirect it.
///
/// A file that is already owner-only is left untouched. A mode that cannot be
/// tightened is returned as an error, so the load falls back to defaults and
/// the save refuses to overwrite a file it could not secure.
#[cfg(unix)]
pub(super) fn tighten_settings_file_permissions(
    file: &std::fs::File,
    metadata: &std::fs::Metadata,
) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let mode = metadata.permissions().mode();
    if mode & 0o077 == 0 {
        return Ok(());
    }
    file.set_permissions(std::fs::Permissions::from_mode((mode & 0o700) | 0o600))
}

/// File permission bits do not apply on non-Unix platforms, so this is a
/// no-op there.
#[cfg(not(unix))]
pub(super) fn tighten_settings_file_permissions(
    _file: &std::fs::File,
    _metadata: &std::fs::Metadata,
) -> io::Result<()> {
    Ok(())
}

/// The directory a settings or cache path's symlink chain leaves the private
/// tree through, or `None` when the path is not a link or every hop is owned
/// by this account and lands in a private directory.
///
/// [`settings_directory_is_private`] checks the directory the *configured*
/// path names, but a symlink this account created may point into a directory
/// another account can write. That account can then plant the target file, or
/// a link to a file this account owns, and the save follows it out of the tree
/// the directory guard checked. Each link is read with [`std::fs::read_link`]
/// rather than canonicalized, because canonicalizing resolves the planted link
/// too and would leave only the safe final target visible. A target whose
/// containing directory is not private returns that directory for the
/// caller's refusal report; a link owned by another account, or a target
/// directory that cannot be inspected, is an error, so a path missing now
/// cannot be raced into existence between this check and the write.
#[cfg(unix)]
pub(crate) fn settings_link_target_directory_if_unsafe(path: &Path) -> io::Result<Option<PathBuf>> {
    use std::os::unix::fs::MetadataExt;

    // Linux's SYMLOOP_MAX is 40; a longer chain is refused rather than
    // walked forever.
    const MAX_LINK_HOPS: usize = 40;

    let mut current = path.to_path_buf();
    for _ in 0..MAX_LINK_HOPS {
        let metadata = match std::fs::symlink_metadata(&current) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        if !metadata.file_type().is_symlink() {
            return Ok(None);
        }
        let parent = current
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        if metadata.uid() != effective_uid() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "a link in the settings path is owned by another account",
            ));
        }
        let target = std::fs::read_link(&current)?;
        let target = if target.is_absolute() {
            target
        } else {
            parent.join(target)
        };
        if let Some(target_parent) = target.parent()
            && !settings_directory_is_private(target_parent)?
        {
            return Ok(Some(target_parent.to_path_buf()));
        }
        current = target;
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        "the settings path has too many symbolic links",
    ))
}

/// No path owner check applies on non-Unix platforms, so this always answers
/// `None`.
#[cfg(not(unix))]
pub(crate) fn settings_link_target_directory_if_unsafe(
    _path: &Path,
) -> io::Result<Option<PathBuf>> {
    Ok(None)
}

/// Whether the settings path is a symlink created by an account other than
/// this process's effective user, on Unix. A link its owner put there on
/// purpose is followed like before, but one another account planted — even
/// the owner of the settings directory itself, who can write there whatever
/// its mode — can outlive a later `chmod 700`; following it would publish the
/// token into the link's target, so the save is refused instead. Comparing
/// with the process's own user, not the directory's owner, is what refuses a
/// link planted by a directory owner that is not this account.
#[cfg(unix)]
pub(crate) fn settings_symlink_is_foreign(path: &Path) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt;

    let link = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    if !link.file_type().is_symlink() {
        return Ok(false);
    }
    Ok(link.uid() != effective_uid())
}

/// A symlink has no owner check on non-Unix platforms, so this always
/// answers `false`.
#[cfg(not(unix))]
pub(crate) fn settings_symlink_is_foreign(_path: &Path) -> io::Result<bool> {
    Ok(false)
}

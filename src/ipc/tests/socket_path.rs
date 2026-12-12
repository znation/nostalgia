//! Tests for where the remote-control socket path resolves and for the
//! directory modes and ancestors the listener refuses to bind through.

use super::*;

#[test]
fn the_runtime_directory_wins_when_it_is_absolute() {
    let path = socket_path(
        Some(OsString::from("/run/user/1000")),
        Some(Path::new("/home/user/.config/nostalgia/settings.ini")),
    );
    assert_eq!(path, Some(PathBuf::from("/run/user/1000/nostalgia.sock")));
}

#[test]
fn a_relative_or_empty_runtime_directory_falls_back_to_the_settings_file() {
    let settings = Path::new("/home/user/.config/nostalgia/settings.ini");
    assert_eq!(
        socket_path(Some(OsString::from("run/user/1000")), Some(settings)),
        Some(PathBuf::from("/home/user/.config/nostalgia/nostalgia.sock"))
    );
    assert_eq!(
        socket_path(Some(OsString::new()), Some(settings)),
        Some(PathBuf::from("/home/user/.config/nostalgia/nostalgia.sock"))
    );
}

#[test]
fn no_runtime_directory_and_no_settings_path_resolve_no_socket() {
    assert_eq!(socket_path(None, None), None);
    assert_eq!(socket_path(None, Some(Path::new("settings.ini"))), None);
}

// The listener can create the settings directory before the first save
// when the socket falls back beside the settings file. Under a permissive
// umask `create_dir_all` would leave it group-writable, and the later save
// then refuses to write a token-bearing file into it; the listener must
// build the tree owner-only like the save and the browse cache do.
#[cfg(unix)]
#[test]
fn a_listener_created_socket_directory_is_owner_only() {
    use std::os::unix::fs::PermissionsExt;

    let path = test_socket_path();
    let parent = path.parent().expect("the test path has a directory");
    let receiver = spawn_listener(&path).expect("the test listener should start");
    let mode = std::fs::metadata(parent)
        .expect("the socket directory should exist")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o700, "the socket directory must be owner-only");

    let _ = std::fs::remove_dir_all(parent);
    drop(receiver);
}

// `create_owner_only_dir` leaves an existing directory's mode alone, so a
// legacy group-writable settings directory (the same one the save refuses)
// stays writable by another account. That account could replace the socket
// path before `bind`'s path-based `set_permissions` follows it, or listen on
// the path itself. The listener must refuse to bind there and leave no socket
// behind, not trust a directory another account controls.
#[cfg(unix)]
#[test]
fn a_listener_refuses_a_socket_directory_other_accounts_can_write() {
    let path = test_socket_path_with_dir_mode(0o777);
    let parent = path.parent().expect("the test path has a directory");

    let error = spawn_listener(&path).expect_err("a shared directory must be refused");
    assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    assert!(
        error
            .to_string()
            .contains("writable by group or other accounts"),
        "{error}"
    );
    assert!(
        std::fs::symlink_metadata(&path).is_err(),
        "a refused listener must not leave a socket behind"
    );

    let _ = std::fs::remove_dir_all(parent);
}

// `bind` creates the socket with the umask's mode and chmods it to `0600`
// only afterwards. In a directory group or other accounts can search, one of
// them can connect during that window and keep the descriptor after the
// chmod, so the socket must not be bound there even though the directory is
// not writable by those accounts.
#[cfg(unix)]
#[test]
fn a_listener_refuses_a_socket_directory_other_accounts_can_search() {
    let path = test_socket_path_with_dir_mode(0o755);
    let parent = path.parent().expect("the test path has a directory");

    let error = spawn_listener(&path).expect_err("a searchable directory must be refused");
    assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    assert!(
        error
            .to_string()
            .contains("reachable by group or other accounts"),
        "{error}"
    );
    assert!(
        std::fs::symlink_metadata(&path).is_err(),
        "a refused listener must not leave a socket behind"
    );

    let _ = std::fs::remove_dir_all(parent);
}

// The listener's directory guard runs the settings save's whole-path check,
// not just the final directory's mode. A link planted in a group-writable
// ancestor can point at a private directory, whose own `0700` mode reveals
// nothing; binding through it would create the socket wherever the other
// account pointed. Refuse it and leave the target directory untouched.
#[cfg(unix)]
#[test]
fn a_listener_refuses_a_socket_path_through_a_group_writable_ancestor() {
    use std::os::unix::fs::symlink;

    let test_path = test_socket_path();
    let root = test_path
        .parent()
        .expect("the test path has a directory")
        .to_path_buf();
    let private = root.join("private");
    let shared = root.join("shared");
    std::fs::create_dir_all(&private).expect("the private directory should be created");
    std::fs::create_dir_all(&shared).expect("the shared directory should be created");
    for (directory, mode) in [(&root, 0o700), (&private, 0o700), (&shared, 0o775)] {
        crate::test_support::set_mode(directory, mode);
    }
    let link = shared.join("config");
    symlink(&private, &link).expect("the directory link should be created");
    let path = link.join(SOCKET_FILE_NAME);

    let error = spawn_listener(&path).expect_err("a writable ancestor must be refused");
    assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    assert!(
        error.to_string().contains("or a directory above it"),
        "{error}"
    );
    assert!(
        std::fs::symlink_metadata(private.join(SOCKET_FILE_NAME)).is_err(),
        "a refused listener must not create a socket through the link"
    );
    assert!(
        std::fs::symlink_metadata(&link).is_ok(),
        "the refused listener must leave the planted link alone"
    );

    let _ = std::fs::remove_dir_all(&root);
}

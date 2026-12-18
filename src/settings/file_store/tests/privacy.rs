//! Privacy of the settings file: foreign-owned links and directories
//! refused, the path checks through group-writable ancestors and link
//! targets, owner-created links followed, and the directory privacy rule.

use super::*;

// A link its owner created on purpose is still followed; only one another
// account owns is refused. The `/proc/self/exe` pair models the planted link
// on Linux: the link is root-owned while `/proc/self` resolves to this
// process's directory.
#[cfg(unix)]
#[test]
fn a_settings_symlink_is_foreign_only_when_another_account_owns_it() {
    use std::os::unix::fs::symlink;

    let root = scratch_dir("symlink-owner");
    let private = root.join("config");
    std::fs::create_dir_all(&private).unwrap();
    let target = root.join("target.ini");
    std::fs::write(&target, "volume=0.25\n").unwrap();
    let link = private.join("settings.ini");
    symlink(&target, &link).unwrap();
    assert!(!settings_symlink_is_foreign(&link).unwrap());

    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::MetadataExt;

        let system_link = Path::new("/proc/self/exe");
        let system_dir = Path::new("/proc/self");
        if let (Ok(link_metadata), Ok(directory_metadata)) = (
            std::fs::symlink_metadata(system_link),
            std::fs::metadata(system_dir),
        ) && link_metadata.is_symlink()
            && link_metadata.uid() != directory_metadata.uid()
        {
            assert!(settings_symlink_is_foreign(system_link).unwrap());
        }
    }
}

// The guard must compare a link's owner with this process's effective user,
// not with the settings directory's owner: a directory owned by another
// account is writable by that account even when its mode is 0755, so a link
// it planted is not owner-intended. The `/proc/1` pair models that shape on
// Linux, where the link and its directory are both root-owned while this test
// runs as an ordinary user. Skipped when `/proc/1` is not readable or when the
// test itself runs as root.
#[cfg(target_os = "linux")]
#[test]
fn a_settings_symlink_owned_by_a_foreign_directory_owner_is_still_foreign() {
    use std::os::unix::fs::MetadataExt;

    let link = Path::new("/proc/1/exe");
    let directory = Path::new("/proc/1");
    let (Ok(link_metadata), Ok(directory_metadata)) = (
        std::fs::symlink_metadata(link),
        std::fs::metadata(directory),
    ) else {
        return;
    };
    if !link_metadata.is_symlink()
        || link_metadata.uid() == rustix::process::geteuid().as_raw()
        || link_metadata.uid() != directory_metadata.uid()
    {
        return;
    }

    assert!(settings_symlink_is_foreign(link).unwrap());
}

// The production directory guard applies the owner rule to real metadata:
// `/proc/1` is the kernel's root-owned process directory, foreign to an
// ordinary test user and carrying no group or other write bit, so the old
// mode-only rule called it private. Skipped where `/proc/1` is unavailable or
// this test runs as root.
#[cfg(unix)]
#[test]
fn settings_directory_is_private_refuses_a_directory_owned_by_another_account() {
    use std::os::unix::fs::MetadataExt;

    let directory = Path::new("/proc/1");
    let Ok(metadata) = std::fs::metadata(directory) else {
        return;
    };
    if metadata.uid() == rustix::process::geteuid().as_raw()
        || metadata.mode() & 0o022 != 0
        || !metadata.is_dir()
    {
        return;
    }

    assert!(!settings_directory_is_private(directory).unwrap());
}

// The final directory can be private and owned by this account while the
// path to it runs through an ancestor another account can write. Such an
// account can replace the next component with a link to a directory of its
// choosing, so the save must refuse the path even though the link's target
// itself looks private.
#[cfg(unix)]
#[test]
fn file_store_refuses_a_settings_path_through_a_group_writable_ancestor() {
    use std::os::unix::fs::symlink;

    let root = scratch_dir("ancestor-link");
    let private = root.join("private");
    let shared = root.join("shared");
    std::fs::create_dir_all(&private).unwrap();
    std::fs::create_dir_all(&shared).unwrap();
    for (directory, mode) in [(&private, 0o700), (&shared, 0o775)] {
        set_mode(directory, mode);
    }
    std::fs::write(private.join("settings.ini"), "volume=0.9\n").unwrap();
    let link = shared.join("config");
    symlink(&private, &link).unwrap();
    let path = link.join("settings.ini");

    FileStore::at(path.clone()).save(&varied_settings());

    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "volume=0.9\n",
        "a save through a writable ancestor must leave the target alone"
    );
    assert_eq!(FileStore::at(path).load(), None);
}

// A link this account owns can still point into a directory another account
// can write. That account can plant the target, or a link to the private file
// it wants overwritten, so the save must refuse to follow the link out of the
// private tree; the load must refuse it too. Before the target-directory
// check, the save canonicalized through the planted link and replaced the
// private target with the settings text.
#[cfg(unix)]
#[test]
fn file_store_refuses_a_settings_link_into_a_group_writable_target_directory() {
    use std::os::unix::fs::symlink;

    let root = scratch_dir("unsafe-target-dir");
    let private = root.join("config");
    let shared = root.join("shared");
    let victim = root.join("victim");
    for directory in [&private, &victim] {
        std::fs::create_dir_all(directory).unwrap();
        set_mode(directory, 0o700);
    }
    std::fs::create_dir_all(&shared).unwrap();
    set_mode(&shared, 0o775);

    let target = victim.join("settings.ini");
    std::fs::write(&target, "volume=0.9\n").unwrap();
    let planted = shared.join("settings.ini");
    symlink(&target, &planted).unwrap();
    let path = private.join("settings.ini");
    symlink(&planted, &path).unwrap();

    let store = FileStore::at(path.clone());
    let mut settings = varied_settings();
    settings.set_music_kit_user_token(Some("x.y.z".to_string()));
    store.save(&settings);

    assert_eq!(
        std::fs::read_to_string(&target).unwrap(),
        "volume=0.9\n",
        "a save through a writable target directory must leave the target alone"
    );
    assert!(
        std::fs::symlink_metadata(&path).unwrap().is_symlink(),
        "the refused save must leave the owner's link in place"
    );
    assert_eq!(FileStore::at(path).load(), None);
}

// A symlink may name its target relative to its own directory rather than to
// the process's current directory. The target-directory guard must resolve
// every relative hop against the link that names it: a chain that leaves the
// private tree through a group-writable directory is refused at that hop, not
// resolved against the cwd and followed past it.
#[cfg(unix)]
#[test]
fn settings_link_target_directory_if_unsafe_resolves_relative_link_targets() {
    use std::os::unix::fs::symlink;

    let root = scratch_dir("relative-link-chain");
    let private = root.join("config");
    let middle = root.join("middle");
    let shared = root.join("shared");
    for directory in [&private, &middle] {
        std::fs::create_dir_all(directory).unwrap();
        set_mode(directory, 0o700);
    }
    std::fs::create_dir_all(&shared).unwrap();
    set_mode(&shared, 0o775);
    std::fs::write(shared.join("settings.ini"), "volume=0.9\n").unwrap();

    // The outer link is relative to `config`, the inner one to `middle`.
    symlink("../shared/settings.ini", middle.join("settings.ini")).unwrap();
    let path = private.join("settings.ini");
    symlink("../middle/settings.ini", &path).unwrap();

    let unsafe_directory = settings_link_target_directory_if_unsafe(&path)
        .expect("the relative chain resolves")
        .expect("the chain leaves the private tree through the shared directory");
    assert_eq!(
        std::fs::canonicalize(unsafe_directory).unwrap(),
        std::fs::canonicalize(&shared).unwrap(),
        "a relative target must be resolved against its own link's directory"
    );
}

// A chain longer than the guard's hop cap must be refused instead of walked
// forever. Every link here is owned by this account and resolves inside the
// private directory, and the chain ends at a regular file, so the only reason
// to reject it is the cap itself: without the cap the walk would reach the
// file and answer `None`.
#[cfg(unix)]
#[test]
fn settings_link_target_directory_if_unsafe_refuses_a_chain_past_the_hop_cap() {
    use std::os::unix::fs::symlink;

    const LINKS: usize = 100;

    let root = scratch_dir("too-many-link-hops");
    let config = root.join("config");
    std::fs::create_dir_all(&config).unwrap();
    set_mode(&config, 0o700);
    std::fs::write(config.join("settings.ini"), "volume=0.9\n").unwrap();
    for index in 0..LINKS {
        let target = if index + 1 == LINKS {
            "settings.ini".to_string()
        } else {
            format!("link{}", index + 1)
        };
        symlink(target, config.join(format!("link{index}"))).unwrap();
    }

    let error = settings_link_target_directory_if_unsafe(&config.join("link0"))
        .expect_err("a chain past the hop cap must be refused");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    assert!(
        error.to_string().contains("too many symbolic links"),
        "the refusal must name the hop cap, got {error}"
    );
}

// A link its owner created on purpose is followed when every component is
// safe, including a directory link, which the ancestor walk must not reject.
#[cfg(unix)]
#[test]
fn an_owner_created_directory_link_in_a_private_tree_is_still_private() {
    use std::os::unix::fs::symlink;

    let root = scratch_dir("owner-dir-link");
    let config = root.join("config");
    let dotfiles = root.join("dotfiles");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::create_dir_all(&dotfiles).unwrap();
    set_mode(&config, 0o700);
    set_mode(&dotfiles, 0o700);
    let link = config.join("nostalgia");
    symlink(&dotfiles, &link).unwrap();

    assert!(settings_directory_is_private(&link).unwrap());
}

// A sticky ancestor component is trusted even though group and other accounts
// can write it: sticky lets only its owner (already trusted) rename or remove
// entries, so those accounts cannot replace the component with a link of their
// choosing. The non-sticky 0775 ancestor above is refused for the same shape
// of path; the sticky bit alone is what flips this one.
#[cfg(unix)]
#[test]
fn a_sticky_ancestor_component_is_trusted_despite_group_and_other_write() {
    let root = scratch_dir("sticky-ancestor");
    let sticky = root.join("sticky");
    std::fs::create_dir(&sticky).unwrap();
    set_mode(&sticky, 0o1775);
    let config = sticky.join("config");
    std::fs::create_dir_all(&config).unwrap();
    set_mode(&config, 0o700);

    assert!(settings_directory_is_private(&config).unwrap());
}

// The directory privacy rule needs both properties: no group or other write
// bit, and an owner that is this process's effective user. A foreign-owned
// 0755 directory has no write bit for group or other, yet its owner can plant
// or replace the token-bearing settings file inside it, so it must not be
// treated as private.
#[cfg(unix)]
#[test]
fn directory_privacy_requires_the_effective_owner_and_no_group_or_other_write() {
    assert!(directory_is_private(true, 0o700, 1000, 1000));
    assert!(directory_is_private(true, 0o755, 1000, 1000));
    assert!(!directory_is_private(true, 0o700, 1001, 1000));
    assert!(!directory_is_private(true, 0o770, 1000, 1000));
    assert!(!directory_is_private(true, 0o702, 1000, 1000));
    assert!(!directory_is_private(false, 0o700, 1000, 1000));
}

// The socket directory guard is stricter than the save's: `bind` creates the
// socket with the umask's mode and only then chmods it to `0600`, so a
// directory group or other accounts can *search* — even with no write bit —
// lets one of them connect during that window and keep the descriptor after
// the chmod. The search rule covers either bit on its own: a directory only
// group-searchable (0750) or only other-searchable (0705) must be refused
// just like one both classes can search (0755), while the owner-only mode
// stays acceptable. The save's own guard accepts all three searchable modes,
// which is what makes the socket guard's refusal its own property.
#[cfg(unix)]
#[test]
fn socket_directory_privacy_refuses_each_group_or_other_search_bit() {
    let root = scratch_dir("socket-dir-search-bits");
    for (mode, socket_private) in [
        (0o700, true),  // owner-only: private for both guards
        (0o755, false), // group and other can search
        (0o750, false), // only group can search
        (0o705, false), // only other can search
    ] {
        let directory = root.join(format!("mode-{mode:o}"));
        std::fs::create_dir_all(&directory).unwrap();
        set_mode(&directory, mode);
        assert_eq!(
            socket_directory_is_private(&directory).unwrap(),
            socket_private,
            "mode {mode:o}"
        );
        // The save's guard keeps its own rule: no group or other write bit is
        // enough for it, searchable or not.
        assert!(
            settings_directory_is_private(&directory).unwrap(),
            "mode {mode:o} must stay acceptable for the save"
        );
    }
}

// The foreign-link guard must not reject the supported case: a settings file
// symlinked by its owner in a private directory still saves through to the
// target it names.
#[cfg(unix)]
#[test]
fn file_store_still_saves_through_a_symlink_its_owner_created() {
    use std::os::unix::fs::symlink;

    let root = scratch_dir("owned-symlink");
    let private = root.join("config");
    std::fs::create_dir_all(&private).unwrap();
    set_mode(&private, 0o700);
    let target = root.join("real.ini");
    std::fs::write(&target, "volume=0.25\n").unwrap();
    let path = private.join("settings.ini");
    symlink(&target, &path).unwrap();
    let store = FileStore::at(path.clone());

    let mut settings = varied_settings();
    settings.set_music_kit_user_token(Some("x.y.z".to_string()));
    store.save(&settings);

    assert!(std::fs::symlink_metadata(&path).unwrap().is_symlink());
    assert_eq!(store.load(), Some(settings));
}

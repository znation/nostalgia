//! Guards against committed backup artifacts riding along in the repository.

use std::path::{Path, PathBuf};

/// Editor and tool backups (`*.bak`, `*.orig`, `*~`, reject and swap files)
/// must not ride along in commits: they are stale duplicates of tracked text
/// and rot.
#[test]
fn no_backup_artifacts_ship_in_the_repository() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    collect_backup_artifacts(root, &mut found);
    assert!(
        found.is_empty(),
        "stray backup artifacts in the repository: {found:?}"
    );
}

/// The checkout above is clean, so it exercises only the empty result. This
/// fixture pins the walk itself: it must report every backup name, and
/// nothing under `.git` or `target`. Both are known from the inputs, not
/// from the walk, so a walk that stopped detecting (or recursing) fails
/// here instead of staying green.
#[test]
fn collect_backup_artifacts_reports_artifacts_and_skips_git_and_target() {
    let root = scratch_dir();
    for file in [
        "clean.txt",
        "draft.md~",
        "lock.swp",
        "main.rs.orig",
        "nested/deep/keep.txt",
        "nested/plan.bak",
        "notes.bak",
        "patch.rej",
        "session.swo",
        ".git/config.bak",
        "target/debug/build.bak",
    ] {
        let path = root.join(file);
        let parent = path.parent().expect("every fixture file has a parent");
        std::fs::create_dir_all(parent).expect("fixture directories are creatable");
        std::fs::write(&path, b"fixture").expect("fixture files are writable");
    }

    let mut found = Vec::new();
    collect_backup_artifacts(&root, &mut found);
    let mut relative: Vec<String> = found
        .iter()
        .map(|path| {
            Path::new(path)
                .strip_prefix(&root)
                .expect("the walk reports paths under its root")
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    relative.sort_unstable();

    let expected: Vec<String> = [
        "draft.md~",
        "lock.swp",
        "main.rs.orig",
        "nested/plan.bak",
        "notes.bak",
        "patch.rej",
        "session.swo",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(relative, expected);

    std::fs::remove_dir_all(&root).expect("the fixture directory is removable");
}

/// A per-process scratch directory under the system temp dir, never inside
/// the checkout the other test walks.
fn scratch_dir() -> PathBuf {
    let root = std::env::temp_dir().join(format!("nostalgia-repo-hygiene-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("the scratch directory is creatable");
    root
}

/// Depth-first walk collecting backup filenames, skipping `.git` and `target`.
fn collect_backup_artifacts(dir: &Path, found: &mut Vec<String>) {
    let mut entries: Vec<_> = match std::fs::read_dir(dir) {
        Ok(entries) => entries.flatten().collect(),
        Err(_) => return,
    };
    entries.sort_unstable_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let path = entry.path();
        if path.is_dir() && (name == ".git" || name == "target") {
            continue;
        }
        if is_backup_artifact(&name) {
            found.push(path.to_string_lossy().into_owned());
        }
        if path.is_dir() {
            collect_backup_artifacts(&path, found);
        }
    }
}

fn is_backup_artifact(name: &str) -> bool {
    name.ends_with(".bak")
        || name.ends_with(".orig")
        || name.ends_with(".rej")
        || name.ends_with(".swp")
        || name.ends_with(".swo")
        || name.ends_with('~')
}

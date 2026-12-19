//! The e2e scratch-directory guard's contract, end to end through the
//! filesystem: `common::scratch_dir` hands out a directory that removes
//! itself when dropped — panics included — so no call site carries a manual
//! `remove_dir_all` line. The guard is a copy of the one in
//! `src/test_support/fs.rs`, which pins this same contract with the two
//! cases below; the copy earns the same two.

mod common;

#[test]
fn a_scratch_dir_removes_its_directory_when_dropped() {
    let path = {
        let dir = common::scratch_dir("guard-drop");
        let path = dir.join("settings.ini");
        std::fs::write(&path, b"volume=0.25").expect("the scratch settings file writes");
        assert!(
            dir.is_dir(),
            "the scratch directory exists while the guard is held"
        );
        path
    };
    assert!(
        !path.exists(),
        "dropping the guard removed the directory and its file"
    );
}

#[test]
fn a_scratch_dir_cleans_up_even_when_its_scope_panics() {
    let recorded = std::cell::Cell::new(None::<std::path::PathBuf>);
    let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let dir = common::scratch_dir("guard-panic");
        let path = dir.join("settings.ini");
        recorded.set(Some(path.clone()));
        std::fs::write(&path, b"volume=0.25").expect("the scratch settings file writes");
        panic!("the simulated test failure");
    }));
    assert!(panicked.is_err(), "the guarded scope panicked as intended");
    let path = recorded
        .into_inner()
        .expect("the guarded scope recorded its path");
    assert!(
        !path.exists(),
        "unwinding dropped the guard, which removed the directory"
    );
}

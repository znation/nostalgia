//! The read-only settings load the local print flags go through
//! (`FileStore::load_from_environment`): it must answer exactly the resolved
//! path's own load, stay silent when no path resolves, and never write the
//! file.
//!
//! The helper reads the process environment, and the suite never mutates it in
//! process (edition 2024 makes `set_var` unsafe and the tests run in
//! parallel), so each case runs in a child test-binary process carrying the
//! environment it needs — the same re-exec shape the FIFO read-guard test
//! uses. The parent asserts the child's exit status, its stderr, and the file
//! the child must have left alone.

use super::*;

// The marker the parent sets on each child to name the case it runs.
const CHILD: &str = "NOSTALGIA_LOAD_FROM_ENV_CHILD";

// The child-side rule: the helper is the resolved path's load and nothing
// else. `valid` and `malformed` carry a settings path the parent wrote;
// `missing` and `unresolved` must answer no snapshot.
fn run_child_case(case: &str) {
    match case {
        "valid" | "malformed" => {
            let path = PathBuf::from(
                std::env::var_os("NOSTALGIA_SETTINGS_PATH")
                    .expect("the parent sets the settings path for this case"),
            );
            let via_environment = FileStore::load_from_environment();
            let via_resolved_path = FileStore::at(path).load();
            assert_eq!(
                via_environment, via_resolved_path,
                "the helper must answer exactly the resolved path's own load"
            );
            if case == "valid" {
                let loaded = via_environment.expect("a valid settings file loads");
                assert!(
                    loaded
                        .saved_playlists()
                        .iter()
                        .any(|list| list.name == "Morning Drive"),
                    "the loaded snapshot must carry the file's saved list"
                );
            }
        }
        "missing" | "unresolved" => {
            assert!(
                FileStore::load_from_environment().is_none(),
                "no file to read means no snapshot"
            );
        }
        other => panic!("unknown case {other:?}"),
    }
}

// The print flags read the settings file through this helper, so its documented
// rule is theirs: the resolved path's load, the silent resolver (an
// unresolvable environment prints no persistence-disabled report), a missing
// file prints nothing, a malformed file carries only the loader's own stderr
// report, and the file is never written or created.
#[test]
fn load_from_environment_reads_the_resolved_file_silently_and_never_writes() {
    // Child mode: the marker names the case; the assertions above run and the
    // process ends, so the parent judges it by its status, stderr, and the
    // files it left behind.
    if let Some(case) = std::env::var_os(CHILD) {
        run_child_case(case.to_str().expect("the case marker is valid UTF-8"));
        return;
    }

    const TEST_NAME: &str = "settings::file_store::tests::environment::load_from_environment_reads_the_resolved_file_silently_and_never_writes";
    let stderr_of =
        |output: &std::process::Output| String::from_utf8_lossy(&output.stderr).into_owned();

    let root = scratch_dir("load-from-env");

    // A valid file loads through the helper exactly as the resolved path's own
    // load does, adds nothing to stderr, and is not rewritten.
    let path = root.join("settings.ini");
    let bytes = b"user_playlist=Morning Drive:song-1,song-2\n".to_vec();
    std::fs::write(&path, &bytes).unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", TEST_NAME, "--nocapture"])
        .env(CHILD, "valid")
        .env("NOSTALGIA_SETTINGS_PATH", &path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "the valid case's child failed: {}",
        stderr_of(&output)
    );
    assert!(
        output.stderr.is_empty(),
        "a clean load adds nothing to stderr: {}",
        stderr_of(&output)
    );
    assert_eq!(
        std::fs::read(&path).unwrap(),
        bytes,
        "the read-only load must not rewrite the file"
    );

    // A missing file is the normal first run: no snapshot, nothing printed,
    // and the file is not created.
    let absent = root.join("absent.ini");
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", TEST_NAME, "--nocapture"])
        .env(CHILD, "missing")
        .env("NOSTALGIA_SETTINGS_PATH", &absent)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "the missing case's child failed: {}",
        stderr_of(&output)
    );
    assert!(
        output.stderr.is_empty(),
        "a missing file prints nothing: {}",
        stderr_of(&output)
    );
    assert!(
        !absent.exists(),
        "the read-only load must not create the settings file"
    );

    // A malformed file still answers the resolved path's load, and the only
    // stderr is the loader's own report of the unusable line.
    let malformed = root.join("malformed.ini");
    std::fs::write(&malformed, "volume=abc\n").unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", TEST_NAME, "--nocapture"])
        .env(CHILD, "malformed")
        .env("NOSTALGIA_SETTINGS_PATH", &malformed)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "the malformed case's child failed: {}",
        stderr_of(&output)
    );
    assert!(
        stderr_of(&output).contains("volume"),
        "the loader's own report of the malformed line must stand: {}",
        stderr_of(&output)
    );

    // No path resolving is silent: the helper is the *silent* resolver plus
    // the load, so an environment where nothing resolves prints no
    // persistence-disabled report — the one `from_environment` prints.
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", TEST_NAME, "--nocapture"])
        .env(CHILD, "unresolved")
        .env_remove("NOSTALGIA_SETTINGS_PATH")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("HOME")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "the unresolved case's child failed: {}",
        stderr_of(&output)
    );
    assert!(
        output.stderr.is_empty(),
        "an unresolvable environment must stay silent, got {}",
        stderr_of(&output)
    );

    std::fs::remove_dir_all(&root).unwrap();
}

//! Where the settings file resolves from: the override, `$XDG_CONFIG_HOME`, and `$HOME`.

use super::*;

#[test]
fn settings_parent_checks_a_bare_file_name_in_the_current_directory() {
    assert_eq!(
        settings_parent(Path::new("settings.ini")),
        Some(Path::new("."))
    );
    assert_eq!(
        settings_parent(Path::new("/settings.ini")),
        Some(Path::new("/"))
    );
    assert_eq!(settings_parent(Path::new("")), None);
}

#[test]
fn settings_path_resolves_override_then_xdg_then_home_then_none() {
    let override_path = Some(OsString::from("/custom/settings.ini"));
    // `/xdg` is rooted but not absolute on Windows, so use a drive path there.
    let xdg_dir = if cfg!(windows) { r"C:\xdg" } else { "/xdg" };
    let xdg = Some(OsString::from(xdg_dir));
    let home = Some(OsString::from("/home/user"));

    assert_eq!(
        FileStore::resolve_path(override_path, xdg.clone(), home.clone()),
        Some(PathBuf::from("/custom/settings.ini"))
    );
    assert_eq!(
        FileStore::resolve_path(Some(OsString::new()), xdg, home.clone()),
        Some(
            PathBuf::from(xdg_dir)
                .join("nostalgia")
                .join("settings.ini")
        )
    );
    assert_eq!(
        FileStore::resolve_path(
            None,
            Some(OsString::new()),
            Some(OsString::from("/home/user")),
        ),
        Some(PathBuf::from("/home/user/.config/nostalgia/settings.ini"))
    );
    assert_eq!(
        FileStore::resolve_path(None, None, Some(OsString::new())),
        None
    );
}

// The `--settings-path` diagnostic prints one stdout line: the resolved path
// rendered, or the launch's persistence-disabled report when nothing resolves
// — byte-identical to the stderr line, so the two cannot drift.
#[test]
fn settings_location_line_renders_the_path_or_the_no_path_report() {
    assert_eq!(
        FileStore::settings_location_line(Some(Path::new("/custom/settings.ini"))),
        "/custom/settings.ini"
    );
    let line = FileStore::settings_location_line(None);
    assert_eq!(
        Some(line.as_str()),
        disabled_persistence_report(None).as_deref()
    );
    assert!(!line.contains('\n'), "the diagnostic is exactly one line");
}

// The XDG Base Directory spec requires XDG_CONFIG_HOME to be absolute. A
// relative value must be ignored rather than resolving under the current
// directory, so resolution continues to `$HOME` (or to no path at all)
// instead of moving the settings file with the launch directory.
#[test]
fn settings_path_ignores_a_relative_xdg_config_home() {
    assert!(starts_relative(Path::new("relative/config")));
    assert!(starts_relative(Path::new(".")));
    assert!(starts_relative(Path::new("..")));
    #[cfg(unix)]
    assert!(!starts_relative(Path::new("/xdg")));
    #[cfg(windows)]
    {
        for relative in ["C:config", "C:", "/xdg"] {
            assert!(starts_relative(Path::new(relative)));
            assert_eq!(
                FileStore::resolve_path(
                    None,
                    Some(OsString::from(relative)),
                    Some(OsString::from("/home/user")),
                ),
                Some(PathBuf::from("/home/user/.config/nostalgia/settings.ini"))
            );
            assert_eq!(
                FileStore::resolve_path(None, Some(OsString::from(relative)), None),
                None
            );
        }
        assert!(!starts_relative(Path::new(r"C:\config")));
        assert!(!starts_relative(Path::new(r"\\server\share\config")));
    }
    let home = Some(OsString::from("/home/user"));
    assert_eq!(
        FileStore::resolve_path(None, Some(OsString::from("relative/config")), home.clone()),
        Some(PathBuf::from("/home/user/.config/nostalgia/settings.ini"))
    );
    assert_eq!(
        FileStore::resolve_path(None, Some(OsString::from("relative/config")), None),
        None
    );
    assert_eq!(
        FileStore::resolve_path(
            None,
            Some(OsString::from("relative/config")),
            Some(OsString::from("relative/home")),
        ),
        Some(PathBuf::from(
            "relative/home/.config/nostalgia/settings.ini"
        ))
    );
}

use std::ffi::OsString;

use crate::ipc::{Command, SortField, ViewName};
use crate::settings::{Settings, VisualizerMode, library_view::LibraryView};

use super::*;

mod add_to_list_commands;
mod eq_arguments;
mod extra_arguments;
mod extra_arguments_valued;
mod flag_argument_text;
mod remote_flags;

fn run(args: &[&str]) -> CliAction {
    parse(args.iter().map(OsString::from))
}

/// The shared shape of the `*_argument_text` tests whose flags build their
/// wording through `errors.rs`'s `free_text_argument_text`: the missing-value
/// text names the flag and its noun, the blank-value text quotes the typed
/// value, and the refusal is two lines. Each flag's own test still pins its
/// own flag string and noun; only the assertion shape is shared.
fn assert_free_text_rule(build: fn(&Option<String>) -> String, flag: &str, noun: &str) {
    let missing = build(&None);
    assert!(missing.contains(flag), "{missing}");
    assert!(missing.contains(noun), "{missing}");
    let refused = build(&Some("   ".to_string()));
    assert!(refused.contains(flag), "{refused}");
    assert!(refused.contains("\"   \""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
}

#[test]
fn no_arguments_runs_the_player() {
    assert_eq!(run(&[]), CliAction::Run);
}

#[test]
fn version_flags_print_the_version() {
    assert_eq!(run(&["--version"]), CliAction::PrintVersion);
    assert_eq!(run(&["-V"]), CliAction::PrintVersion);
}

#[test]
fn help_flags_print_the_help() {
    assert_eq!(run(&["--help"]), CliAction::PrintHelp);
    assert_eq!(run(&["-h"]), CliAction::PrintHelp);
}

#[test]
fn settings_path_flag_prints_the_settings_location() {
    assert_eq!(run(&["--settings-path"]), CliAction::PrintSettingsPath);
    // The flag shares every unit flag's trailing-argument rule: a second
    // argument is extra, never unrecognized.
    assert_eq!(
        run(&["--settings-path", "extra"]),
        CliAction::ExtraArgument {
            flag: "--settings-path".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_lists_flag_prints_the_saved_list_names() {
    assert_eq!(run(&["--print-lists"]), CliAction::PrintLists);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-lists", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-lists".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_list_flag_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--print-list", "  Morning Drive  "]),
        CliAction::PrintList("Morning Drive".to_string())
    );
    assert_eq!(
        run(&["--print-list", "Morning Drive?"]),
        CliAction::PrintList("Morning Drive?".to_string())
    );
    assert_eq!(run(&["--print-list"]), CliAction::PrintListArgument(None));
    for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
        assert_eq!(
            run(&["--print-list", value]),
            CliAction::PrintListArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
    // A second argument is extra, never unrecognized — the shared rule.
    assert_eq!(
        run(&["--print-list", "Mix", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-list".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_eq_flag_prints_the_saved_eq_state() {
    assert_eq!(run(&["--print-eq"]), CliAction::PrintEq);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-eq", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-eq".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_preset_flag_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--print-preset", "  Warm  "]),
        CliAction::PrintPreset("Warm".to_string())
    );
    assert_eq!(
        run(&["--print-preset", "Warm?"]),
        CliAction::PrintPreset("Warm?".to_string())
    );
    assert_eq!(
        run(&["--print-preset"]),
        CliAction::PrintPresetArgument(None)
    );
    for value in ["", "   ", "\t", "Wa\trm", "Wa\nrm"] {
        assert_eq!(
            run(&["--print-preset", value]),
            CliAction::PrintPresetArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
    // A second argument is extra, never unrecognized — the shared rule.
    assert_eq!(
        run(&["--print-preset", "Warm", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-preset".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn eq_state_text_renders_the_saved_eq_state() {
    // The file's booleans are `true`/`false` — the writer's own `format!` of
    // the flags — while the output lines read `eq on`/`auto off`; band *n*
    // shows the file's `eq_band_{n-1}` gain, numbered 1–10 to match
    // `--eq-band <1-10>` and the GUI, and each gain uses the f32 `Display`
    // format the writer's `eq_preamp=`/`eq_band_*` lines use.
    let settings = Settings::from_text(
        "eq_enabled=true\neq_auto=false\neq_preamp=3.5\n\
eq_band_0=0\neq_band_1=1\neq_band_2=2\neq_band_3=3\neq_band_4=4\n\
eq_band_5=5\neq_band_6=6\neq_band_7=7\neq_band_8=8\neq_band_9=9\n\
eq_preset=Rock\n",
    );
    assert_eq!(
        eq_state_text(Some(&settings)),
        "eq on\nauto off\npreset Rock\npreamp 3.5 dB\n\
band 1 0 dB\nband 2 1 dB\nband 3 2 dB\nband 4 3 dB\nband 5 4 dB\n\
band 6 5 dB\nband 7 6 dB\nband 8 7 dB\nband 9 8 dB\nband 10 9 dB\n"
    );
}

#[test]
fn autoscroll_state_text_renders_the_saved_flag() {
    // The file's boolean is `true`/`false` — the writer's own `format!` of
    // the flag — while the output line reads `autoscroll on`/`autoscroll
    // off`, the same `on`/`off` words the eq AUTO line uses.
    assert_eq!(
        autoscroll_state_text(Some(&Settings::from_text("autoscroll=true\n"))),
        "autoscroll on\n"
    );
    assert_eq!(
        autoscroll_state_text(Some(&Settings::from_text("autoscroll=false\n"))),
        "autoscroll off\n"
    );
}

#[test]
fn autoscroll_state_text_renders_the_default_without_settings() {
    // No settings loaded — no path resolves, or the file is missing,
    // unreadable, or timed out — prints the default the next launch resumes
    // with: the autoscroll flag defaults to on.
    assert_eq!(autoscroll_state_text(None), "autoscroll on\n");
    // A valid settings file with no `autoscroll=` line loads the same
    // default, as does a malformed one: the loader leaves the slot
    // unchanged and reports the line on its own stderr.
    assert_eq!(
        autoscroll_state_text(Some(&Settings::default())),
        "autoscroll on\n"
    );
    assert_eq!(
        autoscroll_state_text(Some(&Settings::from_text("autoscroll=abc\n"))),
        "autoscroll on\n"
    );
}

#[test]
fn eq_state_text_renders_the_default_eq_state_without_settings() {
    // No settings loaded — no path resolves, or the file is missing,
    // unreadable, or timed out — prints the defaults the next launch resumes
    // with.
    let default = "eq off\nauto off\npreset none\npreamp 0 dB\n\
band 1 0 dB\nband 2 0 dB\nband 3 0 dB\nband 4 0 dB\nband 5 0 dB\n\
band 6 0 dB\nband 7 0 dB\nband 8 0 dB\nband 9 0 dB\nband 10 0 dB\n";
    assert_eq!(eq_state_text(None), default);
    // A valid settings file with no eq keys loads the same defaults.
    assert_eq!(eq_state_text(Some(&Settings::default())), default);
}

#[test]
fn eq_state_text_renders_a_malformed_band_as_its_default() {
    // The loader skips a `NaN` band line — its own stderr report stands — so
    // band 4 (the file's `eq_band_3`) shows the default 0 while the other
    // bands show the file's values.
    let settings = Settings::from_text("eq_enabled=true\neq_band_3=NaN\neq_band_4=4\n");
    assert_eq!(
        eq_state_text(Some(&settings)),
        "eq on\nauto off\npreset none\npreamp 0 dB\n\
band 1 0 dB\nband 2 0 dB\nband 3 0 dB\nband 4 0 dB\nband 5 4 dB\n\
band 6 0 dB\nband 7 0 dB\nband 8 0 dB\nband 9 0 dB\nband 10 0 dB\n"
    );
}

#[test]
fn manual_advance_state_text_renders_the_saved_flag() {
    // The file's boolean is `true`/`false` — the writer's own `format!` of
    // the flag — while the output line reads `manual advance on`/`off`, the
    // `on`/`off` words `eq_state_text` uses.
    let on = Settings::from_text("manual_advance=true\n");
    assert_eq!(manual_advance_state_text(Some(&on)), "manual advance on\n");
    let off = Settings::from_text("manual_advance=false\n");
    assert_eq!(
        manual_advance_state_text(Some(&off)),
        "manual advance off\n"
    );
}

#[test]
fn manual_advance_state_text_renders_the_default_off_without_settings() {
    // No settings loaded — no path resolves, or the file is missing,
    // unreadable, or timed out — prints the default the next launch resumes
    // with, the `eq_state_text` no-settings shape rather than the empty
    // case, because the flag is a `bool` the boot restore always applies.
    let default = "manual advance off\n";
    assert_eq!(manual_advance_state_text(None), default);
    // A valid settings file with no `manual_advance=` line loads the same
    // default — and so does an unusable one: the loader skips the line, its
    // own stderr report stands.
    assert_eq!(
        manual_advance_state_text(Some(&Settings::default())),
        default
    );
    let malformed = Settings::from_text("manual_advance=abc\n");
    assert_eq!(manual_advance_state_text(Some(&malformed)), default);
}

#[test]
fn playlist_window_state_text_renders_the_saved_flag() {
    // The file's boolean is `true`/`false` — the writer's own `format!` of
    // the flag — while the output line reads `playlist window on`/`off`, the
    // `on`/`off` words `eq_state_text` uses, through the shared
    // `toggle_state_text` helper.
    let on = Settings::from_text("playlist_window_visible=true\n");
    assert_eq!(
        playlist_window_state_text(Some(&on)),
        "playlist window on\n"
    );
    let off = Settings::from_text("playlist_window_visible=false\n");
    assert_eq!(
        playlist_window_state_text(Some(&off)),
        "playlist window off\n"
    );
}

#[test]
fn playlist_window_state_text_renders_the_default_off_without_settings() {
    // The boot restore always applies this flag, so every no-value shape
    // prints `off`, the default the next launch resumes with — the
    // `eq_state_text` no-settings shape rather than the family's empty
    // case. With no settings loaded at all — no path resolves, or the file
    // is missing, unreadable, or timed out — that default prints:
    let default = "playlist window off\n";
    assert_eq!(playlist_window_state_text(None), default);
    // A valid settings file with no `playlist_window_visible=` line loads the
    // same default — and so does an unusable one: the loader skips the line,
    // its own stderr report stands.
    assert_eq!(
        playlist_window_state_text(Some(&Settings::default())),
        default
    );
    let malformed = Settings::from_text("playlist_window_visible=abc\n");
    assert_eq!(playlist_window_state_text(Some(&malformed)), default);
}

#[test]
fn visualization_window_state_text_renders_the_saved_flag() {
    // The file's boolean is `true`/`false` — the writer's own `format!` of
    // the flag — while the output line reads `visualization window on`/`off`,
    // the `on`/`off` words `eq_state_text` uses, over the shared
    // `toggle_state_text` helper the transport and window toggles render with.
    let on = Settings::from_text("visualization_window_visible=true\n");
    assert_eq!(
        visualization_window_state_text(Some(&on)),
        "visualization window on\n"
    );
    let off = Settings::from_text("visualization_window_visible=false\n");
    assert_eq!(
        visualization_window_state_text(Some(&off)),
        "visualization window off\n"
    );
}

#[test]
fn visualization_window_state_text_renders_the_default_off_without_settings() {
    // The no-settings case prints the `visualization_window_visible: false`
    // default — the state the player's boot restore resumes with when it
    // decides whether to reopen the visualization window.
    let default = "visualization window off\n";
    assert_eq!(visualization_window_state_text(None), default);
    // A valid settings file with no `visualization_window_visible=` line
    // loads the same default — and so does an unusable one: the loader skips
    // the line, its own stderr report stands.
    assert_eq!(
        visualization_window_state_text(Some(&Settings::default())),
        default
    );
    let malformed = Settings::from_text("visualization_window_visible=abc\n");
    assert_eq!(visualization_window_state_text(Some(&malformed)), default);
}

#[test]
fn eq_panel_state_text_renders_the_saved_flag() {
    // The file's boolean is `true`/`false` — the writer's own `format!` of
    // the flag — while the output line reads `eq panel on`/`off`, the
    // `on`/`off` words `eq_state_text` uses, through the shared
    // `toggle_state_text` helper, over the field the `--equalizer` wire
    // command's panel toggle persists.
    let on = Settings::from_text("eq_panel_visible=true\n");
    assert_eq!(eq_panel_state_text(Some(&on)), "eq panel on\n");
    let off = Settings::from_text("eq_panel_visible=false\n");
    assert_eq!(eq_panel_state_text(Some(&off)), "eq panel off\n");
}

#[test]
fn eq_panel_state_text_renders_the_default_on_without_settings() {
    // The panel flags default to true — unlike the transport toggles — so
    // every no-value shape prints `on`, the default the next launch resumes
    // with: a renderer that mapped `None` through `is_some_and` would print
    // `off` and fail here.
    let default = "eq panel on\n";
    assert_eq!(eq_panel_state_text(None), default);
    // A valid settings file with no `eq_panel_visible=` line loads the same
    // default — and so does an unusable one: the loader skips the line, its
    // own stderr report stands.
    assert_eq!(eq_panel_state_text(Some(&Settings::default())), default);
    let malformed = Settings::from_text("eq_panel_visible=abc\n");
    assert_eq!(eq_panel_state_text(Some(&malformed)), default);
}

#[test]
fn library_panel_state_text_renders_the_saved_flag() {
    // The library twin of `eq_panel_state_text_renders_the_saved_flag`: the
    // file stores `library_panel_visible=true`/`false`, the line prints
    // `library panel on`/`off`, and the field backs the `--library` wire
    // command's panel toggle.
    let on = Settings::from_text("library_panel_visible=true\n");
    assert_eq!(library_panel_state_text(Some(&on)), "library panel on\n");
    let off = Settings::from_text("library_panel_visible=false\n");
    assert_eq!(library_panel_state_text(Some(&off)), "library panel off\n");
}

#[test]
fn library_panel_state_text_renders_the_default_on_without_settings() {
    // Same default-on shape as the eq panel's renderer: no settings, no
    // `library_panel_visible=` line, or an unusable one all print `on`, the
    // `library_panel_visible: true` default the boot restore applies.
    let default = "library panel on\n";
    assert_eq!(library_panel_state_text(None), default);
    assert_eq!(
        library_panel_state_text(Some(&Settings::default())),
        default
    );
    let malformed = Settings::from_text("library_panel_visible=abc\n");
    assert_eq!(library_panel_state_text(Some(&malformed)), default);
}

#[test]
fn visualizer_mode_state_text_renders_the_saved_mode() {
    // The three saved words are the file's own `visualizer_mode=` values:
    // each prints back under the `visualizer` subject as `visualizer <word>`,
    // the mode word last on the line — a renderer stuck on the default, or
    // one that invented a toggle word for `off`, prints the wrong text.
    let spectrum = Settings::from_text("visualizer_mode=spectrum\n");
    assert_eq!(
        visualizer_mode_state_text(Some(&spectrum)),
        "visualizer spectrum\n"
    );
    let scope = Settings::from_text("visualizer_mode=scope\n");
    assert_eq!(
        visualizer_mode_state_text(Some(&scope)),
        "visualizer scope\n"
    );
    let off = Settings::from_text("visualizer_mode=off\n");
    assert_eq!(visualizer_mode_state_text(Some(&off)), "visualizer off\n");
}

#[test]
fn visualizer_mode_state_text_renders_the_default_spectrum_without_settings() {
    // With nothing loaded there is no saved drawing choice, so the line
    // carries the `VisualizerMode::Spectrum` default the boot restore
    // applies — the same word a valid file with no `visualizer_mode=` line
    // loads, and the same word an unusable line leaves behind once the
    // loader skips it with its own stderr report.
    let default = "visualizer spectrum\n";
    assert_eq!(visualizer_mode_state_text(None), default);
    assert_eq!(
        visualizer_mode_state_text(Some(&Settings::default())),
        default
    );
    let malformed = Settings::from_text("visualizer_mode=maybe\n");
    assert_eq!(visualizer_mode_state_text(Some(&malformed)), default);
}

#[test]
fn time_display_state_text_renders_the_saved_mode_and_the_default() {
    // The file stores the mode as its own two words — `remaining`/`elapsed` —
    // and the renderer prints those same words, the family's
    // `<setting> <value word>` shape, so no bool-to-word mapping is invented.
    let remaining = Settings::from_text("time_display=remaining\n");
    assert_eq!(
        time_display_state_text(Some(&remaining)),
        "time display remaining\n"
    );
    let elapsed = Settings::from_text("time_display=elapsed\n");
    assert_eq!(
        time_display_state_text(Some(&elapsed)),
        "time display elapsed\n"
    );
    // The `elapsed` default prints for every no-value shape: no settings at
    // all, a valid file with no `time_display=` line, and an unusable one
    // the loader skips with its own stderr report standing.
    let default = "time display elapsed\n";
    assert_eq!(time_display_state_text(None), default);
    assert_eq!(time_display_state_text(Some(&Settings::default())), default);
    let malformed = Settings::from_text("time_display=abc\n");
    assert_eq!(time_display_state_text(Some(&malformed)), default);
}

#[test]
fn library_view_state_text_renders_the_saved_view_and_the_default() {
    // The file stores the view as its own word — `all_songs`, `playlists`,
    // … — and the renderer prints that same word, so every one of the nine
    // views renders `library view` followed by its literal word: a renderer
    // that hardcodes, swaps, or mistranslates a word fails.
    let views = [
        (LibraryView::Artists, "artists"),
        (LibraryView::AllSongs, "all_songs"),
        (LibraryView::AllAlbums, "all_albums"),
        (LibraryView::RecentlyAdded, "recently_added"),
        (LibraryView::RecentlyPlayed, "recently_played"),
        (LibraryView::Playlists, "playlists"),
        (LibraryView::Genres, "genres"),
        (LibraryView::Years, "years"),
        (LibraryView::Composers, "composers"),
    ];
    for (view, word) in views {
        let mut settings = Settings::default();
        settings.set_library_view(view);
        assert_eq!(
            library_view_state_text(Some(&settings)),
            format!("library view {word}\n")
        );
    }
    // The `artists` default prints for every no-value shape: no settings at
    // all, a valid file with no `library_view=` line, and an unusable word
    // the loader skips with its own stderr report standing — the
    // `LibraryView::default()` word the next launch resumes with.
    let default = "library view artists\n";
    assert_eq!(library_view_state_text(None), default);
    assert_eq!(library_view_state_text(Some(&Settings::default())), default);
    let malformed = Settings::from_text("library_view=albums\n");
    assert_eq!(library_view_state_text(Some(&malformed)), default);
}

#[test]
fn shade_state_text_renders_the_saved_flag() {
    // The file's boolean is `true`/`false` — the writer's own `format!` of
    // the flag — while the output line reads `shade on`/`shade off`, the
    // `on`/`off` words `eq_state_text` uses, the phrase the `--shade` wire
    // command's own name carries.
    let on = Settings::from_text("shade=true\n");
    assert_eq!(shade_state_text(Some(&on)), "shade on\n");
    let off = Settings::from_text("shade=false\n");
    assert_eq!(shade_state_text(Some(&off)), "shade off\n");
}

#[test]
fn shade_state_text_renders_the_default_off_without_settings() {
    // No settings loaded — no path resolves, or the file is missing,
    // unreadable, or timed out — prints the default the next launch resumes
    // with, the `eq_state_text` no-settings shape rather than the empty
    // case, because the flag is a `bool` the boot restore always applies.
    let default = "shade off\n";
    assert_eq!(shade_state_text(None), default);
    // A valid settings file with no `shade=` line loads the same default —
    // and so does an unusable one: the loader skips the line, its own stderr
    // report stands.
    assert_eq!(shade_state_text(Some(&Settings::default())), default);
    let malformed = Settings::from_text("shade=abc\n");
    assert_eq!(shade_state_text(Some(&malformed)), default);
}

#[test]
fn playlist_window_shade_state_text_renders_the_saved_flag() {
    // The file's boolean is `true`/`false` — the writer's own `format!` of
    // the flag — while the output line reads `playlist window shade
    // on`/`off`, the `on`/`off` words `eq_state_text` uses, the phrase the
    // `--playlist-window-shade` wire command's own name carries.
    let on = Settings::from_text("playlist_window_shaded=true\n");
    assert_eq!(
        playlist_window_shade_state_text(Some(&on)),
        "playlist window shade on\n"
    );
    let off = Settings::from_text("playlist_window_shaded=false\n");
    assert_eq!(
        playlist_window_shade_state_text(Some(&off)),
        "playlist window shade off\n"
    );
}

#[test]
fn playlist_window_shade_state_text_renders_the_default_off_without_settings() {
    // No settings loaded — no path resolves, or the file is missing,
    // unreadable, or timed out — prints the default the next launch resumes
    // with, the `eq_state_text` no-settings shape rather than the empty
    // case, because the flag is a `bool` the boot restore always applies.
    let default = "playlist window shade off\n";
    assert_eq!(playlist_window_shade_state_text(None), default);
    // A valid settings file with no `playlist_window_shaded=` line loads the
    // same default — and so does an unusable one: the loader skips the line,
    // its own stderr report stands.
    assert_eq!(
        playlist_window_shade_state_text(Some(&Settings::default())),
        default
    );
    let malformed = Settings::from_text("playlist_window_shaded=abc\n");
    assert_eq!(playlist_window_shade_state_text(Some(&malformed)), default);
}

#[test]
fn saved_list_names_text_lists_every_name_one_per_line_in_stored_order() {
    // The names come from the settings file in stored order, one per line;
    // the file's own load order is pinned by the settings tests.
    let settings = Settings::from_text(
        "user_playlist=Morning Drive:song-1,song-2\nuser_playlist=Late Night:song-3\n",
    );
    assert_eq!(
        saved_list_names_text(Some(&settings)),
        "Morning Drive\nLate Night\n"
    );
    // No settings loaded — no path resolves, or the file is missing,
    // unreadable, or timed out — prints nothing.
    assert_eq!(saved_list_names_text(None), "");
    // A valid settings file with no saved lists prints nothing either.
    assert_eq!(saved_list_names_text(Some(&Settings::default())), "");
}

#[test]
fn print_list_text_prints_the_matched_lists_ids_and_refuses_other_names() {
    let settings =
        Settings::from_text("user_playlist=Mix:song-1,song-2\nuser_playlist=Rock:song-3\n");
    assert_eq!(
        print_list_text(Some(&settings), "Mix"),
        Ok("song-1\nsong-2\n".to_string())
    );
    // The match is case-insensitive like the saved-list lookup.
    assert_eq!(
        print_list_text(Some(&settings), "mix"),
        Ok("song-1\nsong-2\n".to_string())
    );
    assert_eq!(
        print_list_text(Some(&settings), "Rock"),
        Ok("song-3\n".to_string())
    );
    // First match wins: a repeated name shows the first line's ids.
    let repeated = Settings::from_text("user_playlist=Mix:song-1\nuser_playlist=Mix:song-2\n");
    assert_eq!(
        print_list_text(Some(&repeated), "Mix"),
        Ok("song-1\n".to_string())
    );
    // A name no saved list carries refuses with the near miss named.
    let refused = print_list_text(Some(&settings), "Mic").unwrap_err();
    assert!(
        refused.contains("--print-list takes a saved list name, not \"Mic\""),
        "{refused}"
    );
    assert!(refused.contains("did you mean \"Mix\""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
    // A far miss refuses without a suggestion.
    let far = print_list_text(Some(&settings), "zzzq").unwrap_err();
    assert!(
        far.contains("--print-list takes a saved list name, not \"zzzq\""),
        "{far}"
    );
    assert!(!far.contains("did you mean"), "{far}");
    assert_eq!(far.lines().count(), 2, "{far}");
    // No settings loaded refuses with no candidates — the flag is a local
    // diagnostic, so no running player can confirm the name either way.
    let none = print_list_text(None, "Mix").unwrap_err();
    assert!(
        none.contains("--print-list takes a saved list name, not \"Mix\""),
        "{none}"
    );
    assert!(!none.contains("did you mean"), "{none}");
    assert_eq!(none.lines().count(), 2, "{none}");
}

#[test]
fn print_preset_text_prints_the_matched_preset_curve_and_refuses_other_names() {
    let settings = Settings::from_text(
        "eq_custom_preset=Warm:2,1,0,-1,0,2,3,0,-2,-3,0\n\
eq_custom_preset=Bright:0,4,3,0,-2,-3,0,1,2,3,4\n",
    );
    let warm = "preset Warm\npreamp 2 dB\nband 1 1 dB\nband 2 0 dB\nband 3 -1 dB\n\
band 4 0 dB\nband 5 2 dB\nband 6 3 dB\nband 7 0 dB\nband 8 -2 dB\n\
band 9 -3 dB\nband 10 0 dB\n";
    assert_eq!(
        print_preset_text(Some(&settings), "Warm"),
        Ok(warm.to_string())
    );
    // The match is case-insensitive like the --delete-preset guard.
    assert_eq!(
        print_preset_text(Some(&settings), "warm"),
        Ok(warm.to_string())
    );
    // Band numbering and the preamp/band order are the file's own.
    assert_eq!(
        print_preset_text(Some(&settings), "Bright"),
        Ok(
            "preset Bright\npreamp 0 dB\nband 1 4 dB\nband 2 3 dB\nband 3 0 dB\n\
band 4 -2 dB\nband 5 -3 dB\nband 6 0 dB\nband 7 1 dB\nband 8 2 dB\n\
band 9 3 dB\nband 10 4 dB\n"
                .to_string()
        )
    );
    // First match wins: a repeated name shows the first line's curve.
    let repeated = Settings::from_text(
        "eq_custom_preset=Warm:2,1,0,-1,0,2,3,0,-2,-3,0\n\
eq_custom_preset=Warm:0,0,0,0,0,0,0,0,0,0,0\n",
    );
    assert_eq!(
        print_preset_text(Some(&repeated), "Warm"),
        Ok(warm.to_string())
    );
    // A name no saved custom carries refuses with the near miss named.
    let refused = print_preset_text(Some(&settings), "Warmm").unwrap_err();
    assert!(
        refused.contains("--print-preset takes a saved preset name, not \"Warmm\""),
        "{refused}"
    );
    assert!(refused.contains("did you mean \"Warm\""), "{refused}");
    assert_eq!(refused.lines().count(), 2, "{refused}");
    // A far miss refuses without a suggestion.
    let far = print_preset_text(Some(&settings), "zzzq").unwrap_err();
    assert!(
        far.contains("--print-preset takes a saved preset name, not \"zzzq\""),
        "{far}"
    );
    assert!(!far.contains("did you mean"), "{far}");
    assert_eq!(far.lines().count(), 2, "{far}");
    // No settings loaded refuses with no candidates — the flag is a local
    // diagnostic, so no running player can confirm the name either way.
    let none = print_preset_text(None, "Warm").unwrap_err();
    assert!(
        none.contains("--print-preset takes a saved preset name, not \"Warm\""),
        "{none}"
    );
    assert!(!none.contains("did you mean"), "{none}");
    assert_eq!(none.lines().count(), 2, "{none}");
}

#[test]
fn print_preset_text_escapes_a_format_character_in_a_saved_preset_name() {
    // The loader's `carries_control` gate rejects only `char::is_control`, so a
    // hand-edited line can save a name carrying a Unicode format character
    // (here a direction override); the renderer's own escape is the guard that
    // keeps it off the terminal raw — the escape `lines_text` applies to the
    // saved-item renderers.
    let settings =
        Settings::from_text("eq_custom_preset=Over\u{202e}ride:2,1,0,-1,0,2,3,0,-2,-3,0\n");
    let rendered = print_preset_text(Some(&settings), "Over\u{202e}ride").unwrap();
    assert_eq!(
        rendered,
        "preset Over\\u{202e}ride\npreamp 2 dB\nband 1 1 dB\nband 2 0 dB\nband 3 -1 dB\n\
band 4 0 dB\nband 5 2 dB\nband 6 3 dB\nband 7 0 dB\nband 8 -2 dB\n\
band 9 -3 dB\nband 10 0 dB\n"
    );
    assert!(!rendered.contains('\u{202e}'), "{rendered:?}");
}

#[test]
fn print_bookmarks_flag_prints_the_saved_bookmark_urls() {
    assert_eq!(run(&["--print-bookmarks"]), CliAction::PrintBookmarks);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-bookmarks", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-bookmarks".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_recently_played_flag_prints_the_saved_recently_played_ids() {
    assert_eq!(
        run(&["--print-recently-played"]),
        CliAction::PrintRecentlyPlayed
    );
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-recently-played", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-recently-played".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_playlist_window_size_flag_prints_the_saved_playlist_window_size() {
    assert_eq!(
        run(&["--print-playlist-window-size"]),
        CliAction::PrintPlaylistWindowSize
    );
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-playlist-window-size", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-playlist-window-size".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_visualization_window_size_flag_prints_the_saved_visualization_window_size() {
    assert_eq!(
        run(&["--print-visualization-window-size"]),
        CliAction::PrintVisualizationWindowSize
    );
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-visualization-window-size", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-visualization-window-size".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_notes_flag_prints_the_saved_notes() {
    assert_eq!(run(&["--print-notes"]), CliAction::PrintNotes);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-notes", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-notes".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_list_remotes_flag_prints_the_saved_list_remotes() {
    assert_eq!(run(&["--print-list-remotes"]), CliAction::PrintListRemotes);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-list-remotes", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-list-remotes".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_resume_positions_flag_prints_the_saved_resume_positions() {
    assert_eq!(
        run(&["--print-resume-positions"]),
        CliAction::PrintResumePositions
    );
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-resume-positions", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-resume-positions".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn saved_bookmark_urls_text_lists_every_url_one_per_line_in_saved_order() {
    // The URLs come from the settings file in saved order, one per line;
    // the file's own load order and skip rules are pinned by the settings
    // bookmark tests.
    let settings = Settings::from_text(
        "bookmark=https://one.example/live\nbookmark=https://two.example/stream\n",
    );
    assert_eq!(
        saved_bookmark_urls_text(Some(&settings)),
        "https://one.example/live\nhttps://two.example/stream\n"
    );
    // No settings loaded — no path resolves, or the file is missing,
    // unreadable, or timed out — prints nothing.
    assert_eq!(saved_bookmark_urls_text(None), "");
    // A valid settings file with no saved bookmarks prints nothing either.
    assert_eq!(saved_bookmark_urls_text(Some(&Settings::default())), "");
}

#[test]
fn saved_recently_played_ids_text_lists_every_id_one_per_line_in_saved_order() {
    // The ids come from the settings file in stored order — newest first, the
    // order the signed-out Recently Played view shows — one per line; the
    // file's own load order, skip rules, and cap are pinned by the settings
    // `recently_played` tests.
    let settings = Settings::from_text("recently_played=song-7,song-3\n");
    assert_eq!(
        saved_recently_played_ids_text(Some(&settings)),
        "song-7\nsong-3\n"
    );
    // No settings loaded — no path resolves, or the file is missing,
    // unreadable, or timed out — prints nothing.
    assert_eq!(saved_recently_played_ids_text(None), "");
    // A valid settings file with no saved ids prints nothing either.
    assert_eq!(
        saved_recently_played_ids_text(Some(&Settings::default())),
        ""
    );
    // A hand-edited all-empty-token line leaves the field at its default
    // empty list — the loader's arm emits no reports for it — so the flag
    // prints nothing too: the family's empty case, not a refusal.
    let empty = Settings::from_text("recently_played=,,\n");
    assert_eq!(saved_recently_played_ids_text(Some(&empty)), "");
}

#[test]
fn saved_recently_played_ids_text_escapes_control_characters_in_an_id() {
    // The loader keeps a `recently_played=` line's ids verbatim (it only
    // trims, skips blanks, and caps), so a hand-edited or seam-fed file can
    // carry an id with a control character (a bell, an ANSI escape). The
    // renderer is the last stop before stdout: it must debug-escape those
    // characters so they cannot drive the terminal, while ordinary text
    // passes through as-is.
    let settings = Settings::from_text("recently_played=song\u{7}7,song-3\n");
    assert_eq!(
        saved_recently_played_ids_text(Some(&settings)),
        "song\\u{7}7\nsong-3\n"
    );
    // Ordinary printable text, including quotes and backslashes, is unchanged.
    let plain = Settings::from_text("recently_played=song-1's,id\\2\n");
    assert_eq!(
        saved_recently_played_ids_text(Some(&plain)),
        "song-1's\nid\\2\n"
    );
}

#[test]
fn saved_window_size_text_renders_the_pair_or_nothing() {
    // The pair renders in the f32 `Display` vocabulary the settings writer
    // emits for the `playlist_window_size=` and `visualization_window_size=`
    // lines — whole numbers without a decimal point, a fractional half with
    // its one decimal — followed by one newline.
    assert_eq!(saved_window_size_text(Some((900.0, 500.0))), "900,500\n");
    assert_eq!(saved_window_size_text(Some((640.5, 480.0))), "640.5,480\n");
    // No settings loaded, no size line, or an unusable one — the loader
    // leaves the field unset — prints nothing: the family's empty case, not
    // a refusal and not an empty line.
    assert_eq!(saved_window_size_text(None), "");
}

#[test]
fn saved_notes_text_lists_every_note_one_per_line_in_song_id_order() {
    // The notes come from the settings file in song-id order, one
    // `<song-id>: <note>` line per note; the file's own load order and skip
    // rules are pinned by the settings note tests. The loaded map is a
    // BTreeMap, so `song-10` precedes `song-2` in byte order.
    let settings = Settings::from_text("note-song-2=Buy this one\nnote-song-10=Second note\n");
    assert_eq!(
        saved_notes_text(Some(&settings)),
        "song-10: Second note\nsong-2: Buy this one\n"
    );
    // No settings loaded — no path resolves, or the file is missing,
    // unreadable, or timed out — prints nothing.
    assert_eq!(saved_notes_text(None), "");
    // A valid settings file with no notes prints nothing either.
    assert_eq!(saved_notes_text(Some(&Settings::default())), "");
}

#[test]
fn saved_notes_text_escapes_control_characters_in_the_id_and_note() {
    // The loader keeps a `note-` row's id and value verbatim when both are
    // non-empty, so a hand-edited or seam-fed file can carry a row whose id or
    // note holds a control character (an ANSI escape, a bell). The renderer is
    // the last stop before stdout: it must debug-escape those characters so
    // they cannot drive the terminal, while ordinary text passes through as-is.
    let settings = Settings::from_text("note-song\u{1b}[2J=evil\u{7}note\n");
    assert_eq!(
        saved_notes_text(Some(&settings)),
        "song\\u{1b}[2J: evil\\u{7}note\n"
    );
    // Ordinary printable text, including quotes and backslashes, is unchanged.
    let plain = Settings::from_text("note-song-1=it's a \"test\"\\ ok\n");
    assert_eq!(
        saved_notes_text(Some(&plain)),
        "song-1: it's a \"test\"\\ ok\n"
    );
}

#[test]
fn saved_list_remotes_text_lists_every_remote_one_per_line_in_name_order() {
    // The remotes come from the settings file in name order, one
    // `<name>: <id>` line per remote; the file's own load order and skip
    // rules are pinned by the settings saved-list tests. The loaded map is a
    // BTreeMap, so `Mix` precedes `Road` in byte order, and a remote line
    // must follow the `user_playlist=` line naming it — the writer's order —
    // to load at all.
    let settings = Settings::from_text(
        "user_playlist=Road:song-1\nuser_playlist=Mix:song-2\n\
         user_playlist_remote=Road:p.1\nuser_playlist_remote=Mix:p.2\n",
    );
    assert_eq!(
        saved_list_remotes_text(Some(&settings)),
        "Mix: p.2\nRoad: p.1\n"
    );
    // No settings loaded — no path resolves, or the file is missing,
    // unreadable, or timed out — prints nothing.
    assert_eq!(saved_list_remotes_text(None), "");
    // A valid settings file with no remotes prints nothing too: no saved
    // list, or saved lists whose remote lines name no list (or arrive
    // before it — the loader skips those with its own report).
    assert_eq!(saved_list_remotes_text(Some(&Settings::default())), "");
    let no_remotes = Settings::from_text("user_playlist=Mix:song-1\n");
    assert_eq!(saved_list_remotes_text(Some(&no_remotes)), "");
    let out_of_order =
        Settings::from_text("user_playlist_remote=Mix:p.1\nuser_playlist=Mix:song-1\n");
    assert_eq!(saved_list_remotes_text(Some(&out_of_order)), "");
}

#[test]
fn saved_resume_positions_text_lists_every_position_one_per_line_in_song_id_order() {
    // The positions come from the settings file in song-id order, one
    // `<song-id>: <seconds>` line per position; the file's own load order
    // and skip rules are pinned by the settings resume tests. The loaded
    // map is a BTreeMap, so `song-10` precedes `song-2` in byte order, and
    // the seconds print as the stored u64 decimal — zero included.
    let settings = Settings::from_text("resume-song-2=41\nresume-song-10=0\n");
    assert_eq!(
        saved_resume_positions_text(Some(&settings)),
        "song-10: 0\nsong-2: 41\n"
    );
    // No settings loaded — no path resolves, or the file is missing,
    // unreadable, or timed out — prints nothing.
    assert_eq!(saved_resume_positions_text(None), "");
    // A valid settings file with no resume lines prints nothing either.
    assert_eq!(saved_resume_positions_text(Some(&Settings::default())), "");
    // A malformed seconds value prints no line and the loader's own report
    // stands; the usable row beside it still prints.
    let malformed = Settings::from_text("resume-song-3=abc\nresume-song-4=5\n");
    assert_eq!(saved_resume_positions_text(Some(&malformed)), "song-4: 5\n");
}

#[test]
fn saved_resume_positions_text_escapes_control_characters_in_an_id() {
    // The loader keeps a `resume-` line's song id verbatim (like the
    // `note-` rows), so a hand-edited or seam-fed file can carry an id with
    // a control character (an ANSI escape, a bell). The renderer is the last
    // stop before stdout: it must debug-escape those characters so they
    // cannot drive the terminal, while ordinary text passes through as-is.
    let settings = Settings::from_text("resume-song\u{1b}[2J=42\n");
    assert_eq!(
        saved_resume_positions_text(Some(&settings)),
        "song\\u{1b}[2J: 42\n"
    );
    // Ordinary printable text, including quotes and backslashes, is unchanged
    // — in the id, since the seconds value must parse as a whole number.
    let plain = Settings::from_text("resume-id\\2's=9\n");
    assert_eq!(saved_resume_positions_text(Some(&plain)), "id\\2's: 9\n");
}

#[test]
fn print_list_text_escapes_control_characters_in_the_song_ids() {
    // A saved list's id tokens are kept verbatim by the loader (only the name
    // is control-checked), so `--print-list`'s renderer must debug-escape a
    // control-bearing id rather than let it reach the terminal raw.
    let settings = Settings::from_text("user_playlist=Mix:song\u{1b}[2J,ok\n");
    assert_eq!(
        print_list_text(Some(&settings), "Mix").unwrap(),
        "song\\u{1b}[2J\nok\n"
    );
}

#[test]
fn print_keys_flag_prints_the_saved_key_overrides() {
    assert_eq!(run(&["--print-keys"]), CliAction::PrintKeys);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-keys", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-keys".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn saved_key_overrides_text_lists_every_override_one_per_line_in_action_name_order() {
    // The overrides come from the keymap in action-name order, one
    // `<action> <keysym>` line each, the keysym in the canonical form the
    // settings writer stores: the uppercase-input row `key-play=CTRL+alt+p`
    // prints `play ctrl+alt+p`, and the empty value is the explicit unbind
    // the panel's `Clear` button writes. The literal words are pinned here,
    // not derived from `KeyChord::parse`/`Display`; the file's own load rules
    // are pinned by the settings keymap tests.
    let settings = Settings::from_text("key-play=CTRL+alt+p\nkey-shuffle=\n");
    assert_eq!(
        saved_key_overrides_text(Some(&settings)),
        "play ctrl+alt+p\nshuffle unbound\n"
    );
    // No settings loaded — no path resolves, or the file is missing,
    // unreadable, or timed out — prints nothing.
    assert_eq!(saved_key_overrides_text(None), "");
    // A valid settings file with no `key-` rows prints nothing either: the
    // default table is never listed.
    assert_eq!(saved_key_overrides_text(Some(&Settings::default())), "");
}

#[test]
fn saved_key_overrides_text_omits_the_row_the_loader_refused() {
    // The loader refuses an unknown action with its own stderr report and
    // leaves the action's default alone, so the keymap never holds the row
    // and the text carries no line for it — the same contract as
    // `--print-bookmarks`/`--print-notes`.
    let settings = Settings::from_text("key-not-an-action=x\nkey-play=p\n");
    assert_eq!(saved_key_overrides_text(Some(&settings)), "play p\n");
}

#[test]
fn print_devices_flag_prints_the_host_device_names() {
    assert_eq!(run(&["--print-devices"]), CliAction::PrintDevices);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-devices", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-devices".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn output_device_names_text_lists_every_name_one_per_line_in_order() {
    // The names come from the host's enumeration in enumeration order, one
    // per line — the same order the Preferences device row lists them in and
    // the order `--set-output-device` matches against.
    let names = [
        "Speakers".to_string(),
        "WH-1000XM4".to_string(),
        "BlackHole 2ch".to_string(),
    ];
    assert_eq!(
        output_device_names_text(&names),
        "Speakers\nWH-1000XM4\nBlackHole 2ch\n"
    );
    // A host that reports no devices prints nothing.
    assert_eq!(output_device_names_text(&[]), "");
}

#[test]
fn output_device_names_text_escapes_control_characters_in_a_name() {
    // The device names come from the platform audio daemon and are kept
    // verbatim, so a wedged endpoint can hand the renderer a name carrying a
    // control character (a bell, an ANSI escape). The shared line renderer is
    // the last stop before stdout: it must debug-escape those characters so
    // they cannot drive the terminal, while ordinary text passes through as-is.
    let names = ["Wed\u{7}ged\u{1b}[2J".to_string()];
    assert_eq!(output_device_names_text(&names), "Wed\\u{7}ged\\u{1b}[2J\n");
    let plain = ["it's a \"test\"\\ ok".to_string()];
    assert_eq!(output_device_names_text(&plain), "it's a \"test\"\\ ok\n");
}

#[test]
fn print_title_format_flag_prints_the_saved_title_format() {
    assert_eq!(run(&["--print-title-format"]), CliAction::PrintTitleFormat);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-title-format", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-title-format".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_skin_flag_prints_the_saved_skin_path() {
    assert_eq!(run(&["--print-skin"]), CliAction::PrintSkin);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-skin", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-skin".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn saved_setting_value_text_renders_the_value_or_nothing() {
    // `None` is the family's empty case — no settings file, no such line, or
    // an empty value — and renders no text at all.
    assert_eq!(saved_setting_value_text(None), "");
    // A saved value renders as one line with its trailing newline; ordinary
    // printable text, including quotes and backslashes, is unchanged.
    assert_eq!(saved_setting_value_text(Some("x")), "x\n");
    assert_eq!(
        saved_setting_value_text(Some("it's a \"test\"\\ ok")),
        "it's a \"test\"\\ ok\n"
    );
    // The loader keeps a `skin=` line's text verbatim, so a hand-edited file
    // can carry a control character there; the renderer is the last stop
    // before stdout and must debug-escape it rather than let it reach the
    // terminal raw.
    assert_eq!(
        saved_setting_value_text(Some("evil\u{7}pack\u{1b}[2J.wsz")),
        "evil\\u{7}pack\\u{1b}[2J.wsz\n"
    );
}

#[test]
fn saved_setting_value_text_renders_the_loaded_scalar_settings() {
    // The flags read the saved value through the loader: `title_format=Rock`
    // is the string `--set-title-format` stores and the Preferences
    // title-format box shows, `skin=` is the pack path `--set-skin`
    // stores, and `last_play_url=` is the stream URL a successful
    // `--play-url <url>` play records, each rendering as one line. An empty
    // value is the loader's `non_empty` rule's `None`, so it renders nothing —
    // the family's empty case, not a refusal.
    let settings = Settings::from_text(
        "title_format=Rock\nskin=/path/pack.wsz\n\
         last_play_url=https://example.com/live?x=1&y=2\n",
    );
    assert_eq!(saved_setting_value_text(settings.title_format()), "Rock\n");
    assert_eq!(
        saved_setting_value_text(settings.skin()),
        "/path/pack.wsz\n"
    );
    assert_eq!(
        saved_setting_value_text(settings.last_play_url()),
        "https://example.com/live?x=1&y=2\n"
    );
    let empty = Settings::from_text("title_format=\nskin=\nlast_play_url=\n");
    assert_eq!(saved_setting_value_text(empty.title_format()), "");
    assert_eq!(saved_setting_value_text(empty.skin()), "");
    assert_eq!(saved_setting_value_text(empty.last_play_url()), "");
    // A control-bearing hand-edited `skin=` or `last_play_url=` line loads
    // verbatim and reaches the renderer debug-escaped, while a
    // control-bearing `title_format=` line is refused at load and leaves no
    // value.
    let control = Settings::from_text(
        "skin=/path\u{1b}[2J.wsz\ntitle_format=a\u{7}b\n\
         last_play_url=https://example.com/\u{7}live\n",
    );
    assert_eq!(
        saved_setting_value_text(control.skin()),
        "/path\\u{1b}[2J.wsz\n"
    );
    assert_eq!(saved_setting_value_text(control.title_format()), "");
    assert_eq!(
        saved_setting_value_text(control.last_play_url()),
        "https://example.com/\\u{7}live\n"
    );
}

#[test]
fn print_fade_out_flag_prints_the_saved_fade_length() {
    assert_eq!(run(&["--print-fade-out"]), CliAction::PrintFadeOut);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-fade-out", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-fade-out".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_output_device_flag_prints_the_saved_device_name() {
    assert_eq!(
        run(&["--print-output-device"]),
        CliAction::PrintOutputDevice
    );
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-output-device", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-output-device".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_volume_flag_prints_the_saved_volume_level() {
    assert_eq!(run(&["--print-volume"]), CliAction::PrintVolume);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-volume", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-volume".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_balance_flag_prints_the_saved_balance_level() {
    assert_eq!(run(&["--print-balance"]), CliAction::PrintBalance);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-balance", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-balance".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_repeat_flag_prints_the_saved_repeat_toggle() {
    assert_eq!(run(&["--print-repeat"]), CliAction::PrintRepeat);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-repeat", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-repeat".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_shuffle_flag_prints_the_saved_shuffle_toggle() {
    assert_eq!(run(&["--print-shuffle"]), CliAction::PrintShuffle);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-shuffle", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-shuffle".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_always_on_top_flag_prints_the_saved_always_on_top_state() {
    assert_eq!(run(&["--print-always-on-top"]), CliAction::PrintAlwaysOnTop);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-always-on-top", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-always-on-top".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn repeat_state_text_renders_the_saved_toggle_and_the_default() {
    // The file stores Rust booleans; the renderer prints the family's on/off
    // words — the wording `eq_state_text` uses for the eq and auto toggles.
    let on = Settings::from_text("repeat=true\n");
    assert_eq!(repeat_state_text(Some(&on)), "repeat on\n");
    let off = Settings::from_text("repeat=false\n");
    assert_eq!(repeat_state_text(Some(&off)), "repeat off\n");
    // A missing or unusable line keeps the loader's default, and no settings
    // at all prints the same default the next launch resumes with — the
    // `eq_state_text` no-file shape, not an empty string.
    assert_eq!(
        repeat_state_text(Some(&Settings::default())),
        "repeat off\n"
    );
    assert_eq!(repeat_state_text(None), "repeat off\n");
}

#[test]
fn shuffle_state_text_renders_the_saved_toggle_and_the_default() {
    let on = Settings::from_text("shuffle=true\n");
    assert_eq!(shuffle_state_text(Some(&on)), "shuffle on\n");
    let off = Settings::from_text("shuffle=false\n");
    assert_eq!(shuffle_state_text(Some(&off)), "shuffle off\n");
    assert_eq!(
        shuffle_state_text(Some(&Settings::default())),
        "shuffle off\n"
    );
    assert_eq!(shuffle_state_text(None), "shuffle off\n");
}

#[test]
fn always_on_top_state_text_renders_the_saved_toggle_and_the_default() {
    // The file stores a Rust boolean; the renderer prints the family's
    // on/off words over the `--always-on-top` command's own three-word
    // subject, so the state is always the line's last word.
    let on = Settings::from_text("always_on_top=true\n");
    assert_eq!(always_on_top_state_text(Some(&on)), "always on top on\n");
    let off = Settings::from_text("always_on_top=false\n");
    assert_eq!(always_on_top_state_text(Some(&off)), "always on top off\n");
    assert_eq!(
        always_on_top_state_text(Some(&Settings::default())),
        "always on top off\n"
    );
    assert_eq!(always_on_top_state_text(None), "always on top off\n");
}

#[test]
fn print_manual_advance_flag_prints_the_saved_manual_advance_state() {
    assert_eq!(
        run(&["--print-manual-advance"]),
        CliAction::PrintManualAdvance
    );
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-manual-advance", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-manual-advance".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_playlist_window_flag_prints_the_saved_playlist_window_state() {
    assert_eq!(
        run(&["--print-playlist-window"]),
        CliAction::PrintPlaylistWindow
    );
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-playlist-window", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-playlist-window".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_autoscroll_flag_prints_the_saved_autoscroll_state() {
    assert_eq!(run(&["--print-autoscroll"]), CliAction::PrintAutoscroll);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-autoscroll", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-autoscroll".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_time_display_flag_prints_the_saved_time_display_mode() {
    assert_eq!(run(&["--print-time-display"]), CliAction::PrintTimeDisplay);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-time-display", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-time-display".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_shade_flag_prints_the_saved_shade_state() {
    assert_eq!(run(&["--print-shade"]), CliAction::PrintShade);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-shade", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-shade".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_visualization_window_flag_prints_the_saved_visualization_window_state() {
    assert_eq!(
        run(&["--print-visualization-window"]),
        CliAction::PrintVisualizationWindow
    );
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-visualization-window", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-visualization-window".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_playlist_window_shade_flag_prints_the_saved_shade_state() {
    assert_eq!(
        run(&["--print-playlist-window-shade"]),
        CliAction::PrintPlaylistWindowShade
    );
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-playlist-window-shade", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-playlist-window-shade".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_eq_panel_flag_prints_the_saved_eq_panel_state() {
    assert_eq!(run(&["--print-eq-panel"]), CliAction::PrintEqPanel);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized — and the name is
    // distinct from `--print-eq` and from the `--equalizer` wire flag.
    assert_eq!(
        run(&["--print-eq-panel", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-eq-panel".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_library_panel_flag_prints_the_saved_library_panel_state() {
    assert_eq!(
        run(&["--print-library-panel"]),
        CliAction::PrintLibraryPanel
    );
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized — and the name is
    // distinct from the `--library` wire flag.
    assert_eq!(
        run(&["--print-library-panel", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-library-panel".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_visualizer_mode_flag_prints_the_saved_visualizer_mode() {
    assert_eq!(
        run(&["--print-visualizer-mode"]),
        CliAction::PrintVisualizerMode
    );
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-visualizer-mode", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-visualizer-mode".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_library_view_flag_prints_the_saved_library_view() {
    assert_eq!(run(&["--print-library-view"]), CliAction::PrintLibraryView);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-library-view", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-library-view".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_current_track_flag_prints_the_saved_current_track_id() {
    assert_eq!(
        run(&["--print-current-track"]),
        CliAction::PrintCurrentTrack
    );
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-current-track", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-current-track".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_last_play_url_flag_prints_the_saved_last_play_url() {
    assert_eq!(run(&["--print-last-play-url"]), CliAction::PrintLastPlayUrl);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-last-play-url", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-last-play-url".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_window_position_flag_prints_the_saved_window_position() {
    assert_eq!(
        run(&["--print-window-position"]),
        CliAction::PrintWindowPosition
    );
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-window-position", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-window-position".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_playlist_window_position_flag_prints_the_saved_playlist_window_position() {
    assert_eq!(
        run(&["--print-playlist-window-position"]),
        CliAction::PrintPlaylistWindowPosition
    );
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-playlist-window-position", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-playlist-window-position".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_visualization_window_position_flag_prints_the_saved_visualization_window_position() {
    assert_eq!(
        run(&["--print-visualization-window-position"]),
        CliAction::PrintVisualizationWindowPosition
    );
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-visualization-window-position", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-visualization-window-position".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn saved_fade_out_secs_text_renders_the_seconds_as_one_decimal_line() {
    // The loader guarantees a usable value — a missing file, a missing line,
    // or an unusable one falls back to the default — so the renderer's input
    // is always a whole number of seconds and the text is that number plus
    // one newline: the same number the Preferences fade-out box shows and
    // `--fade-out` stores.
    assert_eq!(saved_fade_out_secs_text(20), "20\n");
    assert_eq!(saved_fade_out_secs_text(1), "1\n");
    assert_eq!(saved_fade_out_secs_text(10), "10\n");
    // The default a first run shows.
    assert_eq!(
        saved_fade_out_secs_text(crate::settings::DEFAULT_FADE_OUT_SECS),
        "2\n"
    );
}

#[test]
fn saved_output_device_text_renders_the_name_and_escapes_controls() {
    // The settings loader keeps an `audio_device=` line's text verbatim, so a
    // hand-edited file can carry a control character there; the renderer is
    // the last stop before stdout and must debug-escape it the way the shared
    // `lines_text` renderer does, while ordinary printable text — quotes and
    // backslashes included — passes through unchanged.
    assert_eq!(saved_output_device_text("x"), "x\n");
    assert_eq!(saved_output_device_text("Office DAC"), "Office DAC\n");
    assert_eq!(
        saved_output_device_text("bad\u{1b}[31m\nline"),
        "bad\\u{1b}[31m\\nline\n"
    );
    assert_eq!(
        saved_output_device_text("it's a \"test\"\\ ok"),
        "it's a \"test\"\\ ok\n"
    );
}

#[test]
fn saved_mixer_level_text_renders_the_clamped_rounded_level() {
    // The volume mapping: the exact inverse of the dispatch wire mapping
    // (`level / 100.0` stored), through the same `clamp_volume` the player
    // applies at restore. Expectations come from the dispatch mapping and the
    // clamp's documented range, not from the renderer's own output.
    let volume = |fraction: f32| crate::state::clamp_volume(fraction) * 100.0;
    assert_eq!(saved_mixer_level_text(0.73, volume), "73\n");
    // The default a first run shows: half volume.
    assert_eq!(saved_mixer_level_text(0.5, volume), "50\n");
    // A slider-set fraction prints the nearest whole level.
    assert_eq!(saved_mixer_level_text(0.256, volume), "26\n");
    // A hand-edited out-of-range line prints the level the player would hold
    // at restore, inside the vocabulary.
    assert_eq!(saved_mixer_level_text(5.0, volume), "100\n");
    assert_eq!(saved_mixer_level_text(-2.0, volume), "0\n");
    // The round-trip: every whole level the setter accepts prints back as
    // itself through the dispatch mapping.
    for level in 0..=100u8 {
        let fraction = f32::from(level) / 100.0;
        assert_eq!(
            saved_mixer_level_text(fraction, volume),
            format!("{level}\n")
        );
    }

    // The balance mapping: the dispatch wire mapping's inverse
    // (`level / 50.0 - 1.0` stored), through `clamp_balance`.
    let balance = |fraction: f32| (crate::state::clamp_balance(fraction) + 1.0) * 50.0;
    // Center prints 50; the ends print 0 and 100.
    assert_eq!(saved_mixer_level_text(0.0, balance), "50\n");
    assert_eq!(saved_mixer_level_text(-1.0, balance), "0\n");
    assert_eq!(saved_mixer_level_text(1.0, balance), "100\n");
    // A slider-set fraction prints the nearest whole level.
    assert_eq!(saved_mixer_level_text(0.3, balance), "65\n");
    // A hand-edited out-of-range line clamps inside the vocabulary.
    assert_eq!(saved_mixer_level_text(-2.0, balance), "0\n");
    assert_eq!(saved_mixer_level_text(3.0, balance), "100\n");
    for level in 0..=100u8 {
        let fraction = f32::from(level) / 50.0 - 1.0;
        assert_eq!(
            saved_mixer_level_text(fraction, balance),
            format!("{level}\n")
        );
    }
}

#[test]
fn saved_window_position_text_renders_the_pair_or_nothing() {
    // `None` is the family's empty case — no settings file, no position line,
    // or a line the loader leaves unusable — and renders no text at all.
    assert_eq!(saved_window_position_text(None), "");
    // The saved pair renders in the writer's `{x},{y}` f32 vocabulary — the
    // spelling the `window_position=` line carries — so a saved position
    // prints back as the file holds it: a negative coordinate (a monitor left
    // of or above the primary) keeps its minus sign, and a whole coordinate
    // prints without a decimal point.
    assert_eq!(
        saved_window_position_text(Some((-3.5, 200.0))),
        "-3.5,200\n"
    );
    assert_eq!(saved_window_position_text(Some((0.0, 0.0))), "0,0\n");
    // A fractional y keeps its decimal point.
    assert_eq!(
        saved_window_position_text(Some((120.0, -40.5))),
        "120,-40.5\n"
    );
    // The visualization window's saved position — the `visualization_window_position=`
    // line — renders the same way: a negative x keeps its minus sign, and a
    // fractional y keeps its decimal point.
    assert_eq!(
        saved_window_position_text(Some((-30.0, 80.5))),
        "-30,80.5\n"
    );
}

#[test]
fn print_eq_presets_flag_prints_the_preset_names() {
    assert_eq!(run(&["--print-eq-presets"]), CliAction::PrintEqPresets);
    // The flag shares every unit flag's trailing-argument rule: a second
    // argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-eq-presets", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-eq-presets".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_views_flag_prints_the_view_words() {
    assert_eq!(run(&["--print-views"]), CliAction::PrintViews);
    // The flag shares every unit flag's trailing-argument rule: a second
    // argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-views", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-views".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_sort_fields_flag_prints_the_sort_field_words() {
    assert_eq!(run(&["--print-sort-fields"]), CliAction::PrintSortFields);
    // The flag shares every unit flag's trailing-argument rule: a second
    // argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-sort-fields", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-sort-fields".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_visualizers_flag_prints_the_mode_words() {
    assert_eq!(run(&["--print-visualizers"]), CliAction::PrintVisualizers);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-visualizers", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-visualizers".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn print_actions_flag_prints_the_action_names() {
    assert_eq!(run(&["--print-actions"]), CliAction::PrintActions);
    // The flag takes no value and shares every unit flag's trailing-argument
    // rule: a second argument is extra, never unrecognized.
    assert_eq!(
        run(&["--print-actions", "extra"]),
        CliAction::ExtraArgument {
            flag: "--print-actions".into(),
            extra: "extra".into(),
        }
    );
}

#[test]
fn an_unknown_argument_is_unrecognized() {
    assert_eq!(run(&["--hlep"]), CliAction::Unrecognized("--hlep".into()));
    assert_eq!(
        run(&["song.mp3"]),
        CliAction::Unrecognized("song.mp3".into())
    );
}

#[test]
fn a_second_argument_is_extra_not_unrecognized() {
    assert_eq!(
        run(&["--help", "--version"]),
        CliAction::ExtraArgument {
            flag: "--help".into(),
            extra: "--version".into(),
        }
    );
    assert_eq!(
        run(&["-V", "extra"]),
        CliAction::ExtraArgument {
            flag: "-V".into(),
            extra: "extra".into(),
        }
    );
}

#[cfg(unix)]
#[test]
fn a_non_utf8_argument_is_reported_lossily() {
    use std::os::unix::ffi::OsStringExt;
    let arg = OsString::from_vec(vec![0x66, 0xff]);
    assert_eq!(
        parse([arg]),
        CliAction::Unrecognized("f\u{FFFD}".to_string())
    );
}

#[test]
fn version_text_names_the_package_version() {
    assert_eq!(
        VERSION_TEXT,
        format!("nostalgia {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn quit_flag_parses_to_the_quit_command() {
    assert_eq!(run(&["--quit"]), CliAction::Remote(Command::Quit));
}

#[test]
fn dismiss_flag_parses_to_the_dismiss_command() {
    assert_eq!(run(&["--dismiss"]), CliAction::Remote(Command::Dismiss));
}

#[test]
fn volume_takes_a_whole_number_from_zero_to_one_hundred() {
    assert_eq!(
        run(&["--volume", "0"]),
        CliAction::Remote(Command::Volume(0))
    );
    assert_eq!(
        run(&["--volume", "100"]),
        CliAction::Remote(Command::Volume(100))
    );
    for value in ["101", "-1", "loud", "12.5"] {
        assert_eq!(
            run(&["--volume", value]),
            CliAction::VolumeArgument(Some(value.to_string())),
            "{value}"
        );
    }
    assert_eq!(run(&["--volume"]), CliAction::VolumeArgument(None));
}

#[test]
fn balance_takes_a_whole_number_from_zero_to_one_hundred() {
    assert_eq!(
        run(&["--balance", "0"]),
        CliAction::Remote(Command::Balance(0))
    );
    assert_eq!(
        run(&["--balance", "50"]),
        CliAction::Remote(Command::Balance(50))
    );
    assert_eq!(
        run(&["--balance", "100"]),
        CliAction::Remote(Command::Balance(100))
    );
    for value in ["101", "255", "-1", "center", "12.5"] {
        assert_eq!(
            run(&["--balance", value]),
            CliAction::BalanceArgument(Some(value.to_string())),
            "{value}"
        );
    }
    assert_eq!(run(&["--balance"]), CliAction::BalanceArgument(None));
}

#[test]
fn seek_takes_a_non_negative_whole_number_of_seconds() {
    assert_eq!(run(&["--seek", "0"]), CliAction::Remote(Command::Seek(0)));
    assert_eq!(run(&["--seek", "42"]), CliAction::Remote(Command::Seek(42)));
    assert_eq!(
        run(&["--seek", "18446744073709551615"]),
        CliAction::Remote(Command::Seek(u64::MAX))
    );
    for value in ["1:35", "-1", "loud", "12.5"] {
        assert_eq!(
            run(&["--seek", value]),
            CliAction::SeekArgument(SeekProblem::NotWhole(value.to_string())),
            "{value}"
        );
    }
    assert_eq!(
        run(&["--seek"]),
        CliAction::SeekArgument(SeekProblem::Missing)
    );
}

#[test]
fn seek_names_a_whole_number_too_large_for_the_position() {
    for value in [
        "18446744073709551616",
        "99999999999999999999999999",
        "+18446744073709551616",
    ] {
        assert_eq!(
            run(&["--seek", value]),
            CliAction::SeekArgument(SeekProblem::TooLarge(value.to_string())),
            "{value}"
        );
    }
    assert_eq!(
        run(&["--seek", "+42"]),
        CliAction::Remote(Command::Seek(42)),
        "a leading plus stays an accepted whole number"
    );
}

#[test]
fn select_row_takes_a_whole_number_from_one_up() {
    assert_eq!(
        run(&["--select-row", "1"]),
        CliAction::Remote(Command::SelectRow(1))
    );
    assert_eq!(
        run(&["--select-row", "42"]),
        CliAction::Remote(Command::SelectRow(42))
    );
    for value in ["0", "-2", "1.5", "abc"] {
        assert_eq!(
            run(&["--select-row", value]),
            CliAction::SelectRowArgument(Some(value.to_string())),
            "{value}"
        );
    }
    assert_eq!(run(&["--select-row"]), CliAction::SelectRowArgument(None));
}

#[test]
fn fade_out_takes_a_whole_number_from_one_to_ten() {
    assert_eq!(
        run(&["--fade-out", "1"]),
        CliAction::Remote(Command::FadeOut(1))
    );
    assert_eq!(
        run(&["--fade-out", "5"]),
        CliAction::Remote(Command::FadeOut(5))
    );
    assert_eq!(
        run(&["--fade-out", "10"]),
        CliAction::Remote(Command::FadeOut(10))
    );
    for value in ["0", "11", "1.5", "soon", "256"] {
        assert_eq!(
            run(&["--fade-out", value]),
            CliAction::FadeOutArgument(Some(value.to_string())),
            "{value}"
        );
    }
    assert_eq!(run(&["--fade-out"]), CliAction::FadeOutArgument(None));
}

#[test]
fn visualizer_takes_one_of_the_three_saved_mode_words() {
    assert_eq!(
        run(&["--visualizer", "spectrum"]),
        CliAction::Remote(Command::Visualizer(VisualizerMode::Spectrum))
    );
    assert_eq!(
        run(&["--visualizer", "scope"]),
        CliAction::Remote(Command::Visualizer(VisualizerMode::Scope))
    );
    assert_eq!(
        run(&["--visualizer", "off"]),
        CliAction::Remote(Command::Visualizer(VisualizerMode::Off))
    );
    for value in ["loud", "Spectrum", "spectrum,scope", ""] {
        assert_eq!(
            run(&["--visualizer", value]),
            CliAction::VisualizerArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
    assert_eq!(run(&["--visualizer"]), CliAction::VisualizerArgument(None));
}

#[test]
fn view_takes_one_of_the_eight_root_names() {
    for name in ViewName::ALL {
        assert_eq!(
            run(&["--view", name.key()]),
            CliAction::Remote(Command::View(name)),
            "{}",
            name.key()
        );
    }
    for value in ["songs", "Genres", "all_songs", ""] {
        assert_eq!(
            run(&["--view", value]),
            CliAction::ViewArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
    assert_eq!(run(&["--view"]), CliAction::ViewArgument(None));
}

#[test]
fn sort_field_keys_are_the_words_the_sort_flags_accept() {
    // The --print-sort-fields flag prints exactly these words, one per line,
    // in SortField::ALL order; the literals pin the vocabulary, including
    // `track` for TrackNumber and the lowercase spelling.
    let keys: Vec<&str> = SortField::ALL.iter().map(|field| field.key()).collect();
    assert_eq!(keys, ["name", "artist", "album", "track", "length", "year"]);
}

#[test]
fn sort_flags_carry_the_field_and_direction() {
    for field in SortField::ALL {
        assert_eq!(
            run(&["--sort", field.key()]),
            CliAction::Remote(Command::Sort(field)),
            "{}",
            field.key()
        );
        assert_eq!(
            run(&["--sort-desc", field.key()]),
            CliAction::Remote(Command::SortDescending(field)),
            "{}",
            field.key()
        );
    }
    for flag in ["--sort", "--sort-desc"] {
        assert_eq!(
            run(&[flag]),
            CliAction::SortArgument {
                flag: flag.to_string(),
                value: None,
            }
        );
        for value in ["tempo", "Artist", "track-number", ""] {
            assert_eq!(
                run(&[flag, value]),
                CliAction::SortArgument {
                    flag: flag.to_string(),
                    value: Some(value.to_string()),
                },
                "{flag} {value:?}"
            );
        }
        assert_eq!(
            run(&[flag, "artist", "desc"]),
            CliAction::ExtraArgument {
                flag: flag.to_string(),
                extra: "desc".to_string(),
            }
        );
    }
}

#[test]
fn play_url_takes_one_non_empty_url() {
    assert_eq!(
        run(&["--play-url", "https://example.com/live.mp3"]),
        CliAction::Remote(Command::PlayUrl("https://example.com/live.mp3".to_string()))
    );
    assert_eq!(run(&["--play-url"]), CliAction::PlayUrlArgument(None));
    for value in ["", "   ", "\t"] {
        assert_eq!(
            run(&["--play-url", value]),
            CliAction::PlayUrlArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn delete_bookmark_takes_one_non_empty_url() {
    assert_eq!(
        run(&["--delete-bookmark", "  https://radio.example/live  "]),
        CliAction::Remote(Command::DeleteBookmark(
            "https://radio.example/live".to_string()
        ))
    );
    assert_eq!(
        run(&["--delete-bookmark"]),
        CliAction::DeleteBookmarkArgument(None)
    );
    for value in ["", "   ", "\t"] {
        assert_eq!(
            run(&["--delete-bookmark", value]),
            CliAction::DeleteBookmarkArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
    for value in [
        "https://radio.example/a\nb",
        "https://radio.example/a\rb",
        "https://radio.example/a\tb",
        "https://radio.example/a\u{7f}b",
    ] {
        assert_eq!(
            run(&["--delete-bookmark", value]),
            CliAction::DeleteBookmarkArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

// The listener's parser trims the URL off the wire line and echoes the
// trimmed `ok`, so the client must build the command from the trimmed URL;
// otherwise a padded URL plays but the client reports it as refused. Inner
// spaces are part of the URL and survive.
#[test]
fn play_url_trims_surrounding_whitespace_from_the_url() {
    assert_eq!(
        run(&["--play-url", "  https://example.com/live.mp3  "]),
        CliAction::Remote(Command::PlayUrl("https://example.com/live.mp3".to_string()))
    );
    assert_eq!(
        run(&["--play-url", "\thttps://example.com/a b\t\n"]),
        CliAction::Remote(Command::PlayUrl("https://example.com/a b".to_string()))
    );
}

// The socket protocol carries one command per line, so a URL containing a
// control character (a newline especially) cannot round-trip: the listener
// would act on the part before the newline while the client compared the
// whole URL with the echoed `ok` and reported the command refused.
#[test]
fn play_url_refuses_control_characters_inside_the_url() {
    for value in [
        "https://example.com/a\nb",
        "https://example.com/a\rb",
        "https://example.com/a\tb",
        "https://example.com/a\u{7f}b",
    ] {
        assert_eq!(
            run(&["--play-url", value]),
            CliAction::PlayUrlArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn bookmark_takes_one_non_blank_url_with_no_control_characters() {
    assert_eq!(
        run(&["--bookmark", "https://radio.example/live"]),
        CliAction::Remote(Command::Bookmark("https://radio.example/live".to_string()))
    );
    assert_eq!(run(&["--bookmark"]), CliAction::BookmarkArgument(None));
    for value in ["", "   ", "\t"] {
        assert_eq!(
            run(&["--bookmark", value]),
            CliAction::BookmarkArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
    assert_eq!(
        run(&["--bookmark", "  https://radio.example/live  "]),
        CliAction::Remote(Command::Bookmark("https://radio.example/live".to_string()))
    );
    for value in [
        "https://radio.example/a\nb",
        "https://radio.example/a\rb",
        "https://radio.example/a\tb",
        "https://radio.example/a\u{7f}b",
    ] {
        assert_eq!(
            run(&["--bookmark", value]),
            CliAction::BookmarkArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn eq_preset_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--eq-preset", "  Full Bass & Treble  "]),
        CliAction::Remote(Command::EqPreset("Full Bass & Treble".to_string()))
    );
    assert_eq!(
        run(&["--eq-preset", "rock"]),
        CliAction::Remote(Command::EqPreset("rock".to_string()))
    );
    assert_eq!(run(&["--eq-preset"]), CliAction::EqPresetArgument(None));
    for value in ["", "   ", "\t", "Rock\tPop", "Rock\nPop"] {
        assert_eq!(
            run(&["--eq-preset", value]),
            CliAction::EqPresetArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn rename_preset_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--rename-preset", "  Fuzz Supreme  "]),
        CliAction::Remote(Command::RenamePreset("Fuzz Supreme".to_string()))
    );
    assert_eq!(
        run(&["--rename-preset", "fuzz supreme"]),
        CliAction::Remote(Command::RenamePreset("fuzz supreme".to_string()))
    );
    assert_eq!(
        run(&["--rename-preset"]),
        CliAction::RenamePresetArgument(None)
    );
    for value in ["", "   ", "\t", "Fuzz\tSupreme", "Fuzz\nSupreme"] {
        assert_eq!(
            run(&["--rename-preset", value]),
            CliAction::RenamePresetArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn delete_preset_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--delete-preset", "  My Studio  "]),
        CliAction::Remote(Command::DeletePreset("My Studio".to_string()))
    );
    assert_eq!(
        run(&["--delete-preset", "My Studio?"]),
        CliAction::Remote(Command::DeletePreset("My Studio?".to_string()))
    );
    assert_eq!(
        run(&["--delete-preset"]),
        CliAction::DeletePresetArgument(None)
    );
    for value in ["", "   ", "\t", "My\tStudio", "My\nStudio"] {
        assert_eq!(
            run(&["--delete-preset", value]),
            CliAction::DeletePresetArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn open_list_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--open-list", "  Morning Drive  "]),
        CliAction::Remote(Command::OpenList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--open-list", "Morning Drive?"]),
        CliAction::Remote(Command::OpenList("Morning Drive?".to_string()))
    );
    assert_eq!(run(&["--open-list"]), CliAction::OpenListArgument(None));
    for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
        assert_eq!(
            run(&["--open-list", value]),
            CliAction::OpenListArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn play_list_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--play-list", "  Morning Drive  "]),
        CliAction::Remote(Command::PlayList("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--play-list", "Morning Drive?"]),
        CliAction::Remote(Command::PlayList("Morning Drive?".to_string()))
    );
    assert_eq!(run(&["--play-list"]), CliAction::PlayListArgument(None));
    for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
        assert_eq!(
            run(&["--play-list", value]),
            CliAction::PlayListArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn rename_list_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--rename-list", "  Commute  "]),
        CliAction::Remote(Command::RenameList("Commute".to_string()))
    );
    assert_eq!(
        run(&["--rename-list", "Evening Drive?"]),
        CliAction::Remote(Command::RenameList("Evening Drive?".to_string()))
    );
    assert_eq!(run(&["--rename-list"]), CliAction::RenameListArgument(None));
    for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
        assert_eq!(
            run(&["--rename-list", value]),
            CliAction::RenameListArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn save_list_as_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--save-list-as", "  Morning Drive  "]),
        CliAction::Remote(Command::SaveListAs("Morning Drive".to_string()))
    );
    assert_eq!(
        run(&["--save-list-as", "Morning Drive?"]),
        CliAction::Remote(Command::SaveListAs("Morning Drive?".to_string()))
    );
    assert_eq!(
        run(&["--save-list-as"]),
        CliAction::SaveListAsArgument(None)
    );
    for value in ["", "   ", "\t", "Morning\tDrive", "Morning\nDrive"] {
        assert_eq!(
            run(&["--save-list-as", value]),
            CliAction::SaveListAsArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn save_preset_as_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--save-preset-as", "  My Studio  "]),
        CliAction::Remote(Command::SavePresetAs("My Studio".to_string()))
    );
    assert_eq!(
        run(&["--save-preset-as", "My Studio?"]),
        CliAction::Remote(Command::SavePresetAs("My Studio?".to_string()))
    );
    assert_eq!(
        run(&["--save-preset-as"]),
        CliAction::SavePresetAsArgument(None)
    );
    for value in ["", "   ", "\t", "My\tStudio", "My\nStudio"] {
        assert_eq!(
            run(&["--save-preset-as", value]),
            CliAction::SavePresetAsArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn set_note_takes_one_non_blank_note() {
    assert_eq!(
        run(&["--set-note", "  Great take!  "]),
        CliAction::Remote(Command::SetNote("Great take!".to_string()))
    );
    assert_eq!(
        run(&["--set-note", "Great take?"]),
        CliAction::Remote(Command::SetNote("Great take?".to_string()))
    );
    assert_eq!(run(&["--set-note"]), CliAction::SetNoteArgument(None));
    for value in ["", "   ", "\t", "Great\ttake", "Great\ntake"] {
        assert_eq!(
            run(&["--set-note", value]),
            CliAction::SetNoteArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn set_key_takes_one_non_blank_action_keysym_value() {
    // The pair rides the wire whole, trimmed of surrounding whitespace but
    // with its own `=` and sides untouched — the handler splits and trims
    // them there. The pair's own rules are `main`'s pre-socket refusal's,
    // pinned by `set_key_refusal_*` in `flag_argument_text.rs` and the
    // binary tests in `tests/refusal_arms.rs`.
    assert_eq!(
        run(&["--set-key", "  next=j  "]),
        CliAction::Remote(Command::SetKey("next=j".to_string()))
    );
    assert_eq!(
        run(&["--set-key", "next=ctrl+alt+p"]),
        CliAction::Remote(Command::SetKey("next=ctrl+alt+p".to_string()))
    );
    assert_eq!(run(&["--set-key"]), CliAction::SetKeyArgument(None));
    for value in ["", "   ", "\t", "next=\tj", "next=\nj"] {
        assert_eq!(
            run(&["--set-key", value]),
            CliAction::SetKeyArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn set_title_format_takes_one_non_blank_format() {
    assert_eq!(
        run(&["--set-title-format", "  %a - %t  "]),
        CliAction::Remote(Command::SetTitleFormat("%a - %t".to_string()))
    );
    assert_eq!(
        run(&["--set-title-format", "%b %y"]),
        CliAction::Remote(Command::SetTitleFormat("%b %y".to_string()))
    );
    assert_eq!(
        run(&["--set-title-format"]),
        CliAction::SetTitleFormatArgument(None)
    );
    for value in ["", "   ", "\t", "%a\t- %t", "%a\n- %t"] {
        assert_eq!(
            run(&["--set-title-format", value]),
            CliAction::SetTitleFormatArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn set_output_device_takes_one_non_blank_name() {
    assert_eq!(
        run(&["--set-output-device", "  Headphones  "]),
        CliAction::Remote(Command::SetOutputDevice("Headphones".to_string()))
    );
    assert_eq!(
        run(&["--set-output-device", "Studio Monitors"]),
        CliAction::Remote(Command::SetOutputDevice("Studio Monitors".to_string()))
    );
    assert_eq!(
        run(&["--set-output-device"]),
        CliAction::SetOutputDeviceArgument(None)
    );
    for value in ["", "   ", "\t", "Head\tphones", "Head\nphones"] {
        assert_eq!(
            run(&["--set-output-device", value]),
            CliAction::SetOutputDeviceArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn set_skin_takes_one_non_blank_path() {
    assert_eq!(
        run(&["--set-skin", "  /packs/classic pack.wsz  "]),
        CliAction::Remote(Command::SetSkin("/packs/classic pack.wsz".to_string()))
    );
    assert_eq!(run(&["--set-skin"]), CliAction::SetSkinArgument(None));
    for value in [
        "",
        "   ",
        "\t",
        "/packs\tclassic.wsz",
        "/packs\nclassic.wsz",
    ] {
        assert_eq!(
            run(&["--set-skin", value]),
            CliAction::SetSkinArgument(Some(value.to_string())),
            "{value:?}"
        );
    }
}

#[test]
fn set_skin_pack_text_names_the_typed_path_and_the_reason() {
    let text = set_skin_pack_text("/packs/missing.wsz", "skin pack: could not read");
    assert!(text.contains("--set-skin"), "{text}");
    assert!(text.contains("\"/packs/missing.wsz\""), "{text}");
    assert!(text.contains("could not read"), "{text}");
    assert_eq!(text.lines().count(), 2, "{text}");
}

#[test]
fn search_flags_take_one_non_blank_query() {
    assert_eq!(
        run(&["--search", "  far away?  "]),
        CliAction::Remote(Command::Search("far away?".to_string()))
    );
    assert_eq!(
        run(&["--catalog-search", "  catalog hit"]),
        CliAction::Remote(Command::CatalogSearch("catalog hit".to_string()))
    );
    for flag in ["--search", "--catalog-search"] {
        assert_eq!(
            run(&[flag]),
            CliAction::SearchArgument {
                flag: flag.to_string(),
                value: None,
            }
        );
        for value in ["", "   ", "\t", "echo\tart", "echo\nart", "echo\u{7f}art"] {
            assert_eq!(
                run(&[flag, value]),
                CliAction::SearchArgument {
                    flag: flag.to_string(),
                    value: Some(value.to_string()),
                },
                "{flag} {value:?}"
            );
        }
    }
}

#[test]
fn help_text_names_every_flag_and_variable() {
    // The long flags are checked against the parser's own match arms by
    // `inventory::the_parser_and_help_text_name_the_same_flags`; this
    // pins the spellings that are not `--long` flags and the environment
    // variables, which that scan does not cover.
    for needle in [
        "-h",
        "-V",
        "--bookmark",
        "APPLE_MUSIC_DEVELOPER_TOKEN",
        "NOSTALGIA_SETTINGS_PATH",
    ] {
        assert!(HELP_TEXT.contains(needle), "{needle}");
    }
}

#[test]
fn unrecognized_text_names_the_argument_and_help() {
    let text = unrecognized_text("--bogus");
    assert!(text.contains("--bogus"));
    assert!(text.contains("nostalgia --help"));
}

// A typo in a long flag names the flag the reader most likely meant, on the
// same first line, so the message still ends with the help hint and stays two
// lines.
#[test]
fn unrecognized_text_suggests_a_near_miss_flag() {
    let text = unrecognized_text("--volum");
    assert!(text.contains("unrecognized argument \"--volum\""), "{text}");
    assert!(text.contains("did you mean \"--volume\""), "{text}");
    assert_eq!(text.lines().count(), 2);
}

// An argument that is not a near miss of any accepted long flag is reported
// exactly as before, with no speculative suggestion.
#[test]
fn unrecognized_text_suggests_nothing_for_a_different_word() {
    let text = unrecognized_text("--bogus");
    assert!(!text.contains("did you mean"), "{text}");
    assert_eq!(text.lines().count(), 2);
}

// The flag the parser recognized must not be called unrecognized: the
// message names the extra argument as the problem and quotes the flag as
// typed, so `--versio` after `--help` is the word the reader fixes. The
// extra argument is escaped by the same `Debug` rule, and the message
// stays two lines.
#[test]
fn extra_argument_text_names_the_extra_argument_and_the_flag() {
    let text = extra_argument_text("--help", "--versio");
    assert!(text.contains("unexpected argument \"--versio\""), "{text}");
    assert!(text.contains("after \"--help\""), "{text}");
    assert!(!text.contains("unrecognized"), "{text}");
    assert!(text.contains("nostalgia --help"));
    let escaped = extra_argument_text("-V", "a\u{1b}b\n");
    assert!(!escaped.contains('\u{1b}'));
    assert_eq!(escaped.lines().count(), 2);
}

// An argument echoing to the terminal is escaped like the play path's
// track id: a control character must not land in the stream raw, so a
// newline cannot forge a second output line and an escape sequence
// cannot rewrite the terminal's state. A Unicode format character
// (`\u{202e}`) is escaped too, as `char::is_control` never fires on the
// `Cf` category. The message stays two lines, and no raw byte escapes.
#[test]
fn unrecognized_text_escapes_control_and_format_characters() {
    let text = unrecognized_text("evil\u{1b}]0;pwnd\u{7}\na \u{202e}b");
    assert!(!text.contains('\u{1b}'));
    assert!(!text.contains('\u{7}'));
    assert!(!text.contains('\u{202e}'));
    // The only newline is the one between the error line and the Try
    // line, so the argument's own newline cannot forge an extra line.
    assert_eq!(text.lines().count(), 2);
    assert!(text.contains("nostalgia --help"));
}

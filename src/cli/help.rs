//! The user-facing `--help` text; `inventory` keeps it in step with the
//! parser's flags.

/// The text `--help` prints.
pub const HELP_TEXT: &str = "Usage: nostalgia [--help | --version | <command>]

  -h, --help                                 Print this help and exit
  -V, --version                              Print the version and exit
      --settings-path                        Print the settings file location and exit
      --print-lists                          Print the saved playlist names and exit
      --print-list <name>                    Print one saved list's song ids and exit
      --print-bookmarks                      Print the saved bookmark URLs and exit
      --print-recently-played                Print the saved Recently Played song ids and exit
      --print-notes                          Print the saved song notes and exit
      --print-list-remotes                   Print the saved lists' remote playlist ids and exit
      --print-resume-positions               Print the saved resume positions and exit
      --print-keys                           Print the saved keyboard overrides and exit
      --print-title-format                   Print the saved title-format string and exit
      --print-skin                           Print the saved skin pack path and exit
      --print-eq                             Print the saved equalizer state and exit
      --print-eq-presets                     Print the equalizer preset names and exit
      --print-preset <name>                  Print one saved preset's curve and exit
      --print-views                          Print the words --view accepts and exit
      --print-sort-fields                    Print the words --sort and --sort-desc accept and exit
      --print-visualizers                    Print the visualizer mode words and exit
      --print-actions                        Print the action names --set-key accepts and exit
      --print-devices                        Print the output device names and exit
      --print-fade-out                       Print the saved fade-out length and exit
      --print-output-device                  Print the saved output device name and exit
      --print-volume                         Print the saved volume level and exit
      --print-balance                        Print the saved balance level and exit
      --print-repeat                         Print the saved repeat toggle and exit
      --print-shuffle                        Print the saved shuffle toggle and exit
      --print-always-on-top                  Print the saved always-on-top toggle and exit
      --print-manual-advance                 Print the saved manual-advance flag and exit
      --print-autoscroll                     Print the saved autoscroll state and exit
      --print-time-display                   Print the saved time-display mode and exit
      --print-shade                          Print the saved shade state and exit
      --print-playlist-window                Print the saved playlist-window state and exit
      --print-playlist-window-shade          Print the saved playlist-window shade state and exit
      --print-playlist-window-size           Print the saved playlist-window size and exit
      --print-visualization-window-size      Print the saved visualization-window size and exit
      --print-visualization-window           Print the saved visualization-window open flag and exit
      --print-eq-panel                       Print the saved equalizer-panel visibility and exit
      --print-library-panel                  Print the saved library-panel visibility and exit
      --print-library-view                   Print the saved library view and exit
      --print-visualizer-mode                Print the saved visualizer mode and exit
      --print-current-track                  Print the saved current-track id and exit
      --print-last-play-url                  Print the saved last-played stream URL and exit
      --print-window-position                Print the saved main-window position and exit
      --print-playlist-window-position       Print the saved playlist-window position and exit
      --print-visualization-window-position  Print the saved visualization-window position and exit
      --print-signed-in                      Print whether a MusicKit sign-in is saved and exit

Remote control (sent to the running player):
  --play, --pause, --stop, --fade-stop, --quit
  --next, --prev, --next-album, --prev-album, --first-track, --last-track
  --back-10, --forward-10, --back, --reload-library, --clear-cache
  --now-playing  Print the current track and transport state, then exit
  --shade, --unshade
  --playlist-window, --playlist-window-shade, --playlist-window-unshade, --visualization-window
  --visualization-fullscreen, --visualization-windowed
  --equalizer, --library
  --eq-processing, --eq-auto, --eq-bands <db>
  --eq-preset <name>, --rename-preset <name>, --delete-preset <name>
  --eq-preamp <-12..12>, --eq-band <1-10> <db>
  --options, --sort-menu
  --save-list, --save-list-as <name>, --save-preset, --save-preset-as <name>
  --remove-selected, --play-album, --play-artist, --play-group, --play-next, --remove-all, --remove-duplicates, --crop
  --reverse-browse, --randomize-browse
  --move-row-up, --move-row-down, --move-row-to-top, --move-row-to-bottom
  --move-list-up, --move-list-down, --move-list-to-top, --move-list-to-bottom, --delete-list
  --move-selection-up, --move-selection-down, --select-row <row>
  --open-selected, --open-browse-context, --dismiss
  --scroll-top, --scroll-bottom, --scroll-page-up, --scroll-page-down
  --view <all-songs|all-albums|recently-added|recently-played|playlists|genres|years|composers>
  --sort <name|artist|album|track|length|year>
  --sort-desc <name|artist|album|track|length|year>
  --file-info, --set-note <text>, --clear-note, --preferences, --sign-out
  --set-title-format <format>, --clear-title-format
  --set-output-device <name>, --clear-output-device
  --set-skin <path>, --clear-skin
  --jump-time, --jump-file, --about, --bookmarks, --clear-bookmarks, --reset-keys, --set-key <action>=<keysym>
  --delete-bookmark <url>
  --repeat, --shuffle, --always-on-top
  --stop-after-current, --manual-advance
  --time-display, --autoscroll
  --volume <0-100>, --volume-up, --volume-down
  --balance <0-100>, --balance-left, --balance-right
  --seek <seconds>
  --seek-back, --seek-forward
  --fade-out <seconds>
  --visualizer <spectrum|scope|off>
  --play-url <url>
  --bookmark <url>
  --open-list <name>
  --play-list <name>
  --export-list <path>
  --import-list <path>
  --add-to-list <name>
  --add-current-to-list <name>
  --add-all-to-list <name>
  --add-album-to-list <name>
  --add-artist-to-list <name>
  --add-list-to-list <name>
  --add-group-to-list <name>
  --rename-list <name>
  --search <query>, --catalog-search <query>, --clear-search

Environment:
  APPLE_MUSIC_DEVELOPER_TOKEN  Starts MusicKit sign-in when set
  NOSTALGIA_SETTINGS_PATH      Overrides the settings file path

See docs/usage.md for the controls.";

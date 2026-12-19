# Usage

The full control reference for the running app: what each part of the window does, every
keyboard and mouse binding, and how settings, Apple Music sign-in, and playback behave. The
project's summary, status, screenshots, and build instructions stay in
[README.md](../README.md).

Build and run with `cargo run`; the player opens an iced window showing the Now Playing bar (a
small `O A I D V` strip down the LCD's left edge, whose `O` opens the options menu, whose `A`
toggles always-on-top, whose `I` opens the File info panel (like Alt+3: for the selected song
row, or the current track without one), and whose `V` hides and restores the
visualizer (clicking the visualizer strip itself cycles its drawing: spectrum → oscilloscope →
hidden) while `D` stays decorative; each live letter is lit while its mode is on (`O` while
the options menu is open, `A` for always-on-top, `I` while File info is open, `V` while the
visualizer is shown) and dim otherwise, and `D` stays dim).
The LCD's display area reproduces the base skin's readout stack, top to bottom: the classic
spectrum analyzer field — a loaded preview drives a fine-grained analyzer,
78 one-pixel-wide columns across the LCD's analyzer field, like the base skin's —
shaded from dark green at the rail through yellow to orange at its peaks and updating
about four times a second while playback runs. A thin gray peak marker above each bar jumps up
with the bar and then drops back slowly. The bars also jump up at once but sink back over about a
second when a band goes quiet, faster than their markers. Pause freezes the bars and markers at their
last levels, Stop and a new selection clear them, and the field stays blank (with its height)
when no preview reports a spectrum. The field's `V` hides the current drawing and shows it
again from the still-stored spectrum, so the poll keeps running while it is hidden. Clicking the
field itself cycles the drawing: the spectrum's bars, then a green oscilloscope (one one-pixel
marker per column, following the newest window's decimated waveform around the strip's midline),
then hidden, then back to the bars; then the title line — the playing track's 1-based position
in the list it was played from (`1. The Sample Band - Opening`) followed by its artist and title
(or "Nothing" when nothing is current), scrolled across the display when the line is longer than
it (repeating after a `  ***  ` separator, like Winamp), with the time readout at the right end
of that line; pressing on a scrolling title and dragging left or right scrolls it by hand, one
character per 10 pixels, pausing the automatic scroll until you release, which then resumes from
there, like Winamp. The transport glyph at the title line's start is a green `▶` while playing, a
green `II` while paused, and a red `■` while stopped.
The time readout at the title line's right end shows a loaded preview's elapsed time as
zero-padded `MM:SS`, shown while
playing or paused and blank
(though it keeps its space)
while stopped, except that the `--:--` placeholder stays visible when stopped with no current
track or no known time. While paused it blinks once per second at its frozen position; it stays
steady while playing and clears while stopped. Clicking it while playing or paused switches it to
the track's remaining time (`-02:37`) and back; the choice stays until clicked again. The compact
`elapsed/total` readouts in the library footer and the shade strip blink with it while paused, and
are click targets too while playing or paused, switching the same mode; a stopped readout ignores
the click. Beneath the title line, a loaded preview's average bitrate and sample rate
appear at the left of a small status row, with `MONO` and `STEREO` side by side
at its right; the reported mode is lit green and the other dim. The prefix (`256 KBPS  44 KHZ`)
appears only when the backend reports a format, falling back to the sample rate alone (`44 KHZ`)
when it cannot compute the bitrate; with no reported format both labels stay dim and the prefix is
absent. At the bottom of the display area, a thin seek groove
spans the loaded preview's own length and tracks its playback position; dragging moves
the thumb and previews that
position in the time readout (counting down from it when the readout shows remaining
time), and releasing seeks to it. The seek groove is blank (but keeps its height) until the
backend reports both a playback position and a preview length, such as on the silent fallback;
its scale is the preview's length, not the catalog track's length the compact strips show. The bar sits above Previous,
Play, Pause, Stop, and Next glyph controls with word tooltips: Play starts or resumes
the loaded preview (restarting it from its start while it is already playing, like Winamp) and Pause pauses it, or resumes it while paused, like Winamp (stopping a track whose source supplied no preview),
then the Repeat and Shuffle
toggles (each a small square glyph-only button whose glyph lights green while its flag is on and
engraves dark while off, while the button chrome stays raised at rest in either state), a volume
slider and a balance slider that draw the classic sunken groove with the chrome thumb, with no
colored rail,
an equalizer panel (a plain `EQ` on/off button and a plain `AUTO` on/off button, each sunken
while on and carrying no state word in its label, a small sunken preset field that names the
applied curve and opens the preset menu when pressed — or with Alt+P — no dropdown arrow — above a response curve
that eases smoothly
between the stored band gains over ten band
sliders, with a vertical preamp slider and a `+12 dB` / `0 dB` / `-12 dB` scale to their left; the
plot marks the 0 dB midline and the ten bands with dim guides behind the green trace, and the
preset field reads `Custom` when no preset is applied, whether
on a fresh launch or after a slider move makes the curve your own, and its menu offers the
`Save preset…` row and the curves saved through it after the built-ins),
an options button (`≡` — the glyph the pixel-font split swapped the lightning `⚡` for so the
shape face draws it crisp) at the end of the row,
and a browse list whose song rows read `artist - title` (or the title alone when the source
supplies no artist), with a trailing ` E` on a track Apple Music reports as explicit, and a
trailing ` N` on a song carrying a saved note — the File info panel's `Notes:` text, saved
through its `Edit note` box or `--set-note` — the ` E` first when both apply (`Title E N`),
a blank note drawing no marker, and show
each track's length at the right, whose album rows read
`artist - title` (or the title alone when the source supplies no artist) and show the album's
release year, when known, and total running time at the right (`2001  10:30`; `10:30` when
the year is unknown; and `--:--` in place of the time when the source supplied no songs, so
`2001  --:--` when only the year is known), and whose
artist rows show their album count at the right (`2 albums`, `1 album`, and no count for an
artist with none), with each song list showing its song count and total playing time beneath
the rows (while a song row is selected, the footer shows that song's length before the total,
`2 songs - 3:30/4:15`, like Winamp's playlist editor; a total covering a song with no known
length, or such a selected song's length, gets a trailing `+`, as in `2 songs - 3:30+`), album lists showing
their album count and total playing time beneath theirs (`3 albums - 45:30`, with the same
trailing `+` when an album has no known running time; while an album row is selected, the footer
shows that album's running time before the total, `3 albums - 10:30/45:30`), the artists list showing its
artist count and the total of its rows' album counts beneath it (`3 artists - 5 albums`, or just
`3 artists` when no artist has a counted album; while an artist with albums is selected, the footer
shows its album count before the total, `3 artists - 2/5 albums`), the Genres, Years, and Composers lists showing their count and total playing time beneath
theirs (`2 genres - 7:10`, with the same trailing `+`; while a row is selected, the footer
shows that group's playing time before the total, `2 genres - 3:30/7:10`), and playlist lists showing their item
count beneath theirs. Each list draws that count-and-time line in LCD green inside a dedicated sunken
black status strip beneath the rows, like the playlist editor's status strip, and the footer
transport's elapsed-over-total readout sits in a pure-black socket inset into the strip. An `EQ` button beside the balance slider shows and
hides the equalizer panel, which is open on a first launch and then reopens as last left;
hiding it gives its height to the browse list without changing EQ processing. A `PL` button
directly beside `EQ` opens and closes the separate playlist editor window — an undecorated
window that opens at 550×320 with its own `NOSTALGIA PLAYLIST` title bar — without disturbing the main window or its
docked library. It shows the same browse controls, search box, list, and transport footer as the
docked library, and selections and playback are shared with the main window. Drag its title bar
to move it, and press its `✕` button (or `PL` again, or close it through the window manager) to
close it and raise the button. Press its `□` button (or double-click the title bar) to roll it up
to a 14px strip carrying the current track's number, artist, title, and length in LCD green;
press the strip's `□` (or double-click the strip) to restore the full window at its resized size,
and its
`✕` closes the window. The window remembers whether it was open, where it sat, and whether it
was rolled up: the next launch reopens it when it was open, at its saved spot clamped on screen,
and rolled up as the 14px strip when it was left that way; closing it and reopening it in the
same run also keeps the rolled-up state, and reopening it keeps a resized window's size too. The
bottom-right corner carries the base skin's diagonal resize grip: drag it to make the window
larger, never smaller than 550×320; the browse rows and footer reflow to fill the new size, and
shading a wider window rolls it up to that width × 14px. Moving it leaves the main window's saved
position alone (and vice versa). Dragging the playlist window until one of its sides comes within
12 pixels of the main window's opposite side snaps it flush to that side, on the left, right, top,
or bottom, and the snapped spot is the one remembered for the next launch; a rolled-up playlist
strip docks by its 14px height and a rolled-up main window is treated as its 14px strip. The snap
is one-way: moving the main window moves nothing else, and the playlist window never snaps to the
visualization window. The options menu's `Visualization window: Shown/Hidden` row opens
or closes a separate undecorated visualization window titled `NOSTALGIA VISUALIZATION` at 480×270,
leaving the main window and its saved position alone; pressing the row again, the window's `✕`
title-bar button, or Ctrl+Shift+E (the rebindable `visualization-window` action) closes it. The window remembers whether it was open and where it sat: the next
launch reopens it when it was open, at its saved spot clamped on screen, and moving it leaves the
main and playlist windows' saved positions alone (and vice versa). Dragging the window until one of
its sides comes within 12 pixels of the main window's opposite side snaps it flush to that side,
and the snapped spot is the one remembered for the next launch; a fullscreen visualization window
never docks. Like the playlist window, the snap is one-way and never pulls the main or playlist
window. The window's title band is draggable to move only that window, and
the band frames the live visualization field: the same fine analyzer the LCD draws, scaled to the
window with its green→yellow→orange ramp and gray peak markers, or the oscilloscope waveform when
the LCD is switched to Scope, and black while the LCD is Off. The window's bottom-right corner
carries the base skin's diagonal resize grip: drag it to resize the window, never below 240×135,
and the analyzer or waveform field reflows to the new bounds. Closing and reopening the window,
in the same run or after a relaunch, keeps the resized size: a resized window reopens at that
size clamped on screen, never below 240×135, while an untouched window reopens at 480×270.
Double-click the field to switch the window
to fullscreen, where the field fills the screen and no grip is drawn; double-click again, or press
Escape, to return to the resized windowed size, and a resize reported while fullscreen does not
replace it. The remote `--visualization-fullscreen` and `--visualization-windowed` commands enter
and leave fullscreen exactly like the field's double-click and Escape: each is idempotent, changes
nothing when the window is already in that mode, and does nothing while the window is closed,
leaving the next open windowed. Neither opens, closes, moves, or resizes a window, and neither
changes the remembered windowed size and position. A fullscreen transition does not replace the spot the window remembers, so
closing the window while it is fullscreen reopens it windowed at the next launch where it last sat
in windowed mode. The main window's docked library section is controlled by the options menu's
`Library: Shown/Hidden` row, which shows and hides the `NOSTALGIA LIBRARY` band, browse
controls, search box, list, and footer while the title bar, Now Playing bar, seek bar,
transport row, and equalizer stay drawn; the docked library is open on a first
launch and then reopens as last left, that toggle changes no playback,
equalizer, browse, or search state, and it does not resize the window. A
compact transport strip sits beneath the browse list with Previous, Play, Pause, Stop, Next,
an elapsed-over-total time readout, and a volume slider. Play starts or resumes and Pause pauses
or resumes a paused preview, like the main row. The readout shows the elapsed (or remaining) time over the track's
total (`00:53/3:30`) and shows just the elapsed string when no total is known, so the empty
state reads the plain `--:--`.
Each
equalizer band slider and the preamp slider draw the base skin's sunken-groove chrome with a
blocky chrome thumb, untinted by the gain they carry, so a band's position reads from the thumb
alone. The 12px app bar paints the base skin's dark navy (`#212131`) and
sets the white `NOSTALGIA` label between gold tape strips, and the equalizer
and browse sections are each introduced by a matching 12px title band — `NOSTALGIA
EQUALIZER` above the equalizer panel and `NOSTALGIA LIBRARY` above the browse list.
Every browse list numbers its rows from 1 like a Winamp playlist and draws ordinary rows in green
text, with the playing song marked by `▶` before its number and drawn in white without a bar. A
click selects a row and paints its deep blue (#0000BC) bar with white text, without opening it; a second click
on the selected row (a double-click), Enter, or the `Open` button
opens it — drilling into an artist, album, or playlist, or playing a song — while Back still
climbs out. Back keeps the row you opened selected and scrolls it into view; a parent that was
sorted, reversed, shuffled, or row-moved returns to library order with that row still selected at
its restored position. Back from a search, and Back with no parent row selected, still land at the
top. A `Search library` box above the browse list searches the library when you
press Enter, replacing the list with the matching songs (with no Apple Music session, matching,
for each whitespace-separated word of the query, case-insensitively against a song's title, artist, album title, genre, composer, or release year, in any order, so `rock 2001` finds the 2001 rock songs); Back leaves a
search for the artists
list. A `Search catalog` button beside the search box submits the same typed query
against Apple Music's catalog instead of your library — the storefront your sign-in names — so a
song you do not own can be found and played like any other row; it needs an Apple Music session
(signed out, it reports that instead of results). A `Clear` button beside the search box empties
the typed query; when a search is showing it
also returns to the artists list exactly as Back does, and otherwise it changes only the box's
text. `nostalgia --clear-search` runs the same Clear from the command line: with a search
showing it empties the query and returns to Artists exactly as Back and the Clear button do, and
otherwise it changes only the box's text, fetching nothing and changing no other list or playback. The Artists list also has `All Songs`, `All Albums`, `Playlists`, `Genres`, `Years`, `Composers`, `Recently Added`, and `Recently Played` buttons in one row: the first
opens a flat list of every song in the library, whose rows play like any other song row, the
second opens a flat list of every album, sorted by album title then artist ignoring case when signed in (signed out, the sample library's albums stay in library order), whose rows open that album's songs, the third opens a
flat list of every playlist, whose rows open that playlist's songs (the song lists you saved with
`Save list` list beneath them, each opening its saved songs, numbered from 1 and counted in the
footer like any song list, and Back from them returns to Playlists; a saved list's row also shows
how many song ids it stores at the right — `1 song` or `N songs` — while a library playlist row
keeps `View Songs`, and the count follows a save, an `Add to list` append, and a delete from the
opened list; a saved list's row also offers
`Rename list` and `Delete list` in its right-click menu — `Rename list` opens a `RENAME LIST`
panel holding that list's stored name, selected so typing replaces it, and renaming keeps the
list's songs and stored position — while a library playlist row offers neither, and the Save list
panel's `Delete` button is the by-name way to remove a saved list), the fourth lists the
library's genres (described below), the fifth lists the library's release years (described below), the sixth lists the library's composers (described below), the seventh lists the library's
recently added albums newest first (the sample library's albums in reverse order when
signed out), whose rows open that album's songs, and the eighth lists the songs you played most recently
first (while signed out, the songs whose plays committed this run, newest first — the sample
library's songs in reverse order until something has played this run, and the list saved in the
settings file after a relaunch — and the service's own list once signed in), whose rows play like
any other song row. Every open of the list recomputes it, like the other flat lists, so newly
played songs take their spots at the top the next time you reopen it. `Genres` lists the library's genres by name, each with its song count and total playing time and any
songs without a genre, or whose genre is spelled `Unknown` in any case, under `Unknown` last;
opening a genre lists its songs, which play like any
other song row, and its context menu's `Play genre` row plays the whole genre directly, while, once
at least one saved list exists, its `Add genre to list` row opens the append panel with every song
of that genre in its stored order without starting playback. `Years` lists the library's release years oldest first, each with its song count and total playing time and
any songs without a year under `Unknown` last; opening a year lists its songs, which play like any
other song row, and its context menu's `Play year` row plays the whole year directly, while, once at
least one saved list exists, its `Add year to list` row opens the append panel with every song of
that year in its stored order without starting playback. `Composers` lists the library's composers by name ignoring case, each with its song
count and total playing time and any songs without a composer, or whose composer is spelled `Unknown` in any
case, under `Unknown` last; opening a composer lists its songs,
which play like any other song row, and its context menu's `Play composer` row plays the whole
composer directly, while, once at least one saved list exists, its `Add composer to list` row opens
the append panel with every song of that composer in its stored order without starting playback. Back from any of these lists
returns to the artists list, Back from songs opened through All Albums returns to All Albums, Back from songs opened through
Recently Added returns to Recently Added, Back
from songs opened through Playlists returns to Playlists, Back from a genre's songs returns to Genres, Back from a year's songs returns to Years, Back from a composer's songs returns to Composers, and Next/Previous step through the flat
song list (All Songs or Recently Played) while it is showing. A `Top` button above every browse list returns it to its first row,
and opening a list starts it at the top. A right-click on any browse row selects that row and opens a
transient context menu over the list; Shift+F10 opens the same menu for the row the showing list
already has selected, on every browse level, and does nothing when no row is selected — Winamp's
playlist right-click, on Nostalgia's lists: the menu
headings read `BROWSE`, and its rows are actions the browse view already offers. While the menu is
open, Up and Down move its row highlight, clamping at the first and last row, and Enter runs the
highlighted row exactly like clicking it; reopening the menu starts the highlight at the first row.
Every level offers
`Open`, `Sort`, and `Reload`; the `Artists` level also offers `Play artist` directly after `Open`,
which loads every song of that artist's albums in album order into the Songs view and starts the
first one, and when at least one saved list exists it also offers `Add artist to list` directly
after `Play artist`, which loads that artist's songs and opens the append panel for all of them
without starting playback; the `Genres`, `Years`, and `Composers` levels also offer `Play genre`, `Play year`, and
`Play composer` directly after `Open`, which load that row's songs into the Songs view and start the
first one, exactly as opening the row does (a group with no songs shows an empty Songs list and
starts nothing); when at least one saved list exists they also offer `Add genre to list`,
`Add year to list`, and `Add composer to list` directly after that play row, which open the append
panel for that group's already-loaded songs in stored order without fetching, switching view,
changing the selection, or starting playback; the album levels (`Albums`, `All Albums`, and Recently Added) also
offer `Play album` directly after `Open`, which loads that album's songs and starts its first one;
when at least one saved list exists they also offer `Add album to list` directly after `Play album`,
which loads that album's songs and opens the append panel for all of them without starting playback.
The Playlists level also offers `Play list` directly after `Open`, on both a library playlist row
and a saved list's row: it loads that list's songs into the Songs view and starts its first one,
while `Open` still loads the songs without starting playback. A saved list's row also offers `Add
list to list` directly after `Play list` — never on a library playlist row: it opens the append
panel carrying that saved list's stored song ids in stored order, without opening the list,
switching view, changing the selection, or starting playback, and its `Save` appends those ids to
the named saved list exactly like the other bulk appends.
The song lists (`Songs`, `All Songs`, and Recently Played) also offer
`File info`, which opens the File info panel for the row you right-clicked — the same panel Alt+3
toggles — and the other levels omit it. Those three song lists also offer `Play next` directly after
`File info`: it queues the right-clicked row to play on the next forward step — the Next button, its
key, or a preview that finishes — ahead of Shuffle, Repeat, and the list's end. While a queue
waits, the queued row's right-aligned length label on those three lists reads `Next` before the
length (`Next  3:30`, or `Next  --:--` when the length is unknown); queueing another row moves
that marker, and playing or cancelling the queued row removes it. Right-clicking the
queued row again labels the row `Cancel play next`, and choosing it clears the queue. `Stop after
current` and Manual playlist advance still stop a natural end and leave the row queued for a later
Next, Previous ignores it, and the queue is not saved. A view change, reload, sort, reverse, delete,
or a different song at the queued row drops it unplayed and draws no marker, so the next step
follows the ordinary rule. `Save list` appears on all three song lists (`Songs`,
`All Songs`, and `Recently Played`), while `Remove` (the `Delete` key), `Crop`, `Clear` (the
`Ctrl+Shift+Delete` action), and `Remove duplicates` remain the shared `Songs` list's alone, and no
other level draws them. When at least one saved list exists, `Add to list` follows
`Save list` on those same three song levels and opens the append panel described below, and `Add all
to list` follows `Add to list`; with no saved list both rows are absent, so the menu never offers an
append with nowhere to go. The selected row itself also offers `Move row up`, `Move row down`, `Move row to top`, and `Move row to bottom` between `Add all to list` and `Sort`: each row appears only when that move would change the row order, so a to-edge row is absent when the one-place row already reaches the same edge. Choosing one closes the menu and moves the selected row exactly like Alt+Up, Alt+Down, Alt+Shift+Up, or Alt+Shift+Down — keeping the row selected and revealed, reordering no other list, and leaving the view, search, and playback unchanged; a move in a saved list's songs shown in stored order also rewrites that list's stored order, as the row-move rules below describe. The Playlists level also offers `Rename list`, `Move list up`, `Move list down`, `Move list to
top`, `Move list to bottom`, and `Delete list` on a saved list's row — one of the saved lists below
the library's playlists — and not on a library playlist row: `Rename list` opens the naming panel
prefilled with that list's stored name, `Move list up` and `Move list down` swap it with the
neighbouring saved list in stored order and keep it selected, `Move list to top` and `Move list to
bottom` move it to the first or last stored position, shift the lists they pass one place the other
way, and keep it selected, and each move persists the new order — a saved-list row also
drag-reorders by mouse drag, as the row-drag rule above describes, while `Delete list` closes the
menu and removes exactly that saved list and its Playlists row and persists the shortened list;
these rows appear only while the Playlists rows are in stored order, the one-place rows are absent
at the first and last saved list, and a to-edge row is absent when the one-place row already
reaches that edge, so a lone saved list draws none of the four moves and all are absent while the
Playlists rows are sorted, reversed, shuffled, or row-moved. None of these sends anything to Apple
Music, and a row whose list is not saved locally is offered none of them; a saved list's row keeps
its move-list rows and draws none of the generic row moves. Choosing a row closes the menu and does exactly what that
action does everywhere else — `Open` opens the row you right-clicked (playing the song on a song list, drilling in
elsewhere, and loading a playlist without starting playback), `Play artist` on `Artists` loads every
song of that artist's albums in album order into the Songs view and starts its first song; Back
returns to `Artists` with that artist's row still selected, and an artist with no albums shows an
empty Songs list and starts nothing, `Add artist to list` on `Artists` loads that artist's songs
into the Songs view and opens the `ADD TO LIST` panel with every song in album order without
starting playback, `Add genre to list`, `Add year to list`, and `Add composer to list` on those
group levels open the `ADD TO LIST` panel with every song of the right-clicked group in its stored
order without fetching, switching view, changing the selection, or starting playback, `Play album` on an album level loads that album's songs into
the Songs view and starts its first song exactly as opening the album and opening its first row do,
`Play list` on the Playlists level loads that library or saved list's songs and starts its first
song, `Add album to list` on an
album level loads that album's songs into the Songs view and opens the `ADD TO LIST` panel with
every song in album order without starting playback, `File info` opens the File info panel for that row's song with playback unchanged,
`Sort` opens the Sort panel over the same list without reordering anything, `Save list` opens the
naming panel, `Add to list` opens the append panel for the row you right-clicked, `Add all to list`
opens it with every song the list draws in showing order, `Rename list` opens that panel prefilled with the saved list's name, `Move list up` and `Move list down` swap the saved list with its stored neighbour, `Move list to top` and `Move list to bottom` move it to the first or last stored position, `Move row up`, `Move row down`, `Move row to top`, and `Move row to bottom` move the selected row like their Alt chords, `Delete list`
removes that saved list and its row, `Remove` drops the right-clicked row, `Crop` keeps only the right-clicked row, `Clear` empties the list, `Remove duplicates` keeps the first copy of each song, `Reload`
refetches the library and returns to Artists — and each action keeps its own rules, so `Save list` over
a loading list opens nothing. The right press itself plays and fetches nothing and changes no view: it
selects the row and opens the menu, and a press rendered before the list was replaced selects nothing
and opens nothing. `Close`, a click on the backdrop, or Escape closes the menu without running an
action, and opening any other panel (or right-clicking another row) replaces it. The right-click that
opens the `OPTIONS` menu covers the player chrome (title bar, LCD, seek strip, transport row,
equalizer, shade strip) and never the library, so a browse row's right press opens only the row menu.
A `Sort` button beside `Top` opens a transient Sort panel
listing the fields that level can reorder by, each as an ascending and a descending row: song
lists (`Songs`, `All Songs`, Recently Played) offer `Title`, `Artist`, `Album`, `Track #`, and
`Length`; album lists (`Albums`, `All Albums`, Recently Added) offer `Title`, `Artist`, `Year`, and
`Length`; the artist, playlist, genre, year, and composer lists offer `Name`. Choosing a row
reorders the showing list by that field in that direction and closes the panel — `Title` and
`Name` are the row's rendered text compared ignoring case, and a row with no reported track
number, year, or length sorts last either way, so a descending sort keeps those unknown rows at
the end rather than leading them. While the panel is open, Up and Down move its row highlight,
clamping at the first and last row, and Enter runs the highlighted row exactly like clicking it;
reopening the panel starts the highlight at the first row. Every reorder is one-shot, so reopening the list restores the
library's order; Ctrl+Shift+1 still sorts by rendered text ascending straight from the keyboard,
like Winamp's playlist editor. Ctrl+R reverses the showing list's order the same
one-shot way, like Winamp's playlist editor, and Ctrl+Shift+R shuffles it into a random order the
same one-shot way. Alt+Up and Alt+Down move the selected row of the showing list one place up or
down, the same one-shot way, keeping the row selected and scrolling the list only as far as needed
to keep it in view, and Alt+Shift+Up and Alt+Shift+Down move the selected row all the way to the
first or last row of the showing list, with the same no-op rules (nothing selected, already at
that edge, or a loading or failed list). A song-list row also reorders by mouse drag: press a row,
drag over another song row, and release, and the row lands where the cursor was, selected and
revealed, exactly like the Alt chords above — a saved list shown in stored order keeps the new
order through reopen and restart the same way Alt+Up/Down does. A saved-list row in the Playlists
view drag-reorders the same way: press a saved row, drag over another saved row, and release, and
the dragged list lands at the hovered list's old stored position, selected and revealed, and the
new stored order persists through closing and reopening the Playlists view and through restart
exactly like the `Move list up` and `Move list down` rows above — no Apple Music request goes out,
because a saved list's order has no remote counterpart. A press and release on one row
reorders nothing, and moving the cursor out of the window cancels the drag with the selection back
on the pressed row; a drag exists on the song-level lists (Songs, All Songs, Recently
Played) and on the Playlists view's saved-list rows — only while its rows are still in stored
order, so a sorted, reversed, loading, or failed Playlists view starts none — in both the library
and the playlist editor window, and album, artist, group, and library-playlist rows keep the plain
press behavior: pressing a library-playlist row selects it, a second press opens it, and releasing
a drag over one reorders nothing and leaves the selection on it. On a saved list's songs opened from its Playlists row
with no search active, a move also rewrites that list's stored order to the shown order, so
reopening it and the next launch keep the move; when signed in with a recorded Apple Music copy,
the move replaces that remote copy with the new order (create the replacement, then remove the
old copy), under the same stale-reply guard as a removal. A sorted, reversed, shuffled, or
searched view, and a list with a stored id that did not resolve into a row, stay one-shot: the
stored order and the remote copy are untouched. Delete removes the selected song row from the showing list,
Winamp's playlist editor's "Remove selected". On a saved list's songs — opened from its Playlists
row, not a search result over it — the deletion also drops the song's first stored id from that
saved list in place, keeping the list's name, stored position, and the order of its surviving ids,
and the next settings save carries the shortened list, so reopening the list and the next launch
show it shortened; a duplicated id loses one occurrence, and deleting the last song removes the
now-empty saved list and its Playlists row. When signed in and that list has a recorded Apple
Music copy, the deletion also replaces that remote copy with one holding the surviving ids in
stored order: the replacement is created first and then the old copy is removed, so the list keeps
one current copy. A failed request is logged and leaves the shortened local list and the old remote
copy as they were, and deleting the list's last song removes the local list while leaving its remote
copy untouched. On every other source — an album's, a library
playlist's, a genre's, a year's, a composer's, search results, All Songs, Recently Played — the
deletion touches only the showing list, and the sorted order composes with it so Back-style
restores still return library order minus the deleted row; refetching or reopening such a list
rebuilds the rows from the library. It is a no-op with no selection or on any list the shared
songs buffer does not show. `Remove duplicates` in that same shared `Songs` list's context menu
keeps the first copy of each song and drops every later one, leaving the surviving songs in their
showing order; on a saved list's songs — opened from its Playlists row, not a search result over
it" — it shortens that saved list in place the same way Delete does, so reopening the list and the
next launch show the deduplicated list, and when signed in with a recorded Apple Music copy it also
replaces that remote copy with one holding the surviving ids in stored order — the replacement is
created first and then the old copy is removed, and a failed request is logged and leaves the
shortened local list and the old remote copy as they were — while a signed-out list, an unmirrored
list, a search result over the saved list, and every other source deduplicate only the showing rows
and send no Apple Music request. It drops the selection and is a no-op when the list has
no duplicate song or on any list the shared songs buffer does not show. `Crop` directly after
`Remove` in that same shared `Songs` list's context menu keeps only the right-clicked song: every
other row drops, the kept song becomes the list's first row and stays selected, and playback, the
played history, and every other list are untouched, while a press rendered before the crop selects
nothing. On a saved list's songs — opened from its Playlists row, not a search result over it — it
also shortens that saved list to the kept song in place when the list stores more than that one id,
so its Playlists row counts one song and reopening the list and the next launch show it, and when
signed in with a recorded Apple Music copy it replaces that remote copy with one holding the kept
song under the same create-then-remove, failed-request-logged rules as Delete; a signed-out list,
an unmirrored list, a search result over the saved list, and every other source crop only the
showing rows and send no Apple Music request. It is a no-op with no selection, on a one-row list, on
a loading or failed list, and on any list the shared songs buffer does not show. Alt+3 opens a transient File info panel naming the showing song list's
selected row's song when one is picked (the browsed album's or playlist's songs, a search-result
list sharing that song list, All Songs, or Recently Played — the selection decides, not the
playing track) and the current track otherwise — its title, artist, album, year, genre, track
number, disc number, composer, content rating (`Rating: Explicit` or `Rating: Clean`), and
length, and the track's saved note on a `Notes:` line when one is saved, like Winamp (the album, year, genre, track-number, disc-number, composer, and rating lines are left out when the source supplies none, and so is the note when the track has none). When the source supplies cover art, the panel draws the album image beside those lines; while the image is still being fetched or the fetch fails, the panel stays text-only, so a missing image never blocks the metadata, and a failed fetch prints one line on stderr naming the URL and the cause (a transient failure also says the next open will retry it). A successfully fetched cover is cached in `artwork-cache.bin` beside the settings file, so covers persist across relaunches and an offline launch shows the covers a previous launch fetched, served from disk without a network fetch; the disk cache keeps the 32 most recent covers, oldest first out. The remote `--clear-cache` command removes this file and empties the in-memory cover cache beside the offline browse cache, so the one command clears every persistent cache the player keeps, and the next File info open fetches the cover again — a cover fetch already running when the clear lands may still store its cover afterward, a stored cover is always the cover of its own URL, and a later `--clear-cache` removes it again. A selected row's panel shows no `Format:`
line, because no preview is loaded for it; a current track's panel adds the `Format:` line
(`256 KBPS  44 KHZ STEREO`) while a loaded preview reports its format and `44 KHZ MONO` when it
reports no bitrate. Its `Close` button, a click on the backdrop, or Alt+3 again closes it, and it
opens only with a song row selected in a showing song list or a current track. Opening it never
plays the selected row and does not change the Now Playing bar, the marquee, or the window title. When the track's artist matches a row of the cached artists list under that exact display name, the `Artist:` line draws as a button that jumps the library to that artist's albums — closing the panel — and when the track's album matches a row of the album list the current view resolves (the Albums view's own list, All Albums, or Recently Added; the per-artist Albums list on any other view), the `Album:` line does the same against that album's songs; both jumps reuse the row-press path, so the view switch and fetch behave exactly as opening the same row from the list, and a press whose row the list no longer answers changes nothing; when the name matches no row — or the list is empty, loading, or failed — the line stays the plain text it otherwise is. An `Edit note` button beside `Close` opens a transient `EDIT NOTE` box over the panel, prefilled with the named track's saved note (empty when none is saved): Enter or `Save` stores what the box holds as that song's note — an empty or blank box deletes the note — and closes the box, landing back on File info with the `Notes:` line showing what was saved; a note carrying a line break keeps the box open with an inline `Use one line` note and saves nothing, a note longer than 4096 bytes keeps it open with an inline `Note is too long` note and saves nothing, and typing clears either note; `Close`, a click on the backdrop, or `Edit note` again closes just the box. The note persists in the settings file (see below). The same note write is remote: `nostalgia --set-note <text>` stores the trimmed text as the note of the song File info would name — the showing song list's selected row, otherwise the current track — replacing an existing note and opening neither note panel, while `nostalgia --clear-note` removes that song's note with the same target rule; both leave the selection, view, playback, and every other note alone, and are silent successes when there is no target or, for `clear-note`, no saved note. Ctrl+J opens a transient Jump to time panel whose box opens holding the current position (`1:35`), selected so typing replaces it (empty when no position is known): type seconds
(`95`) or `M:SS` (`1:35`) and press Enter or `Jump` to seek the loaded preview there (clamped to its
length) and close the panel; a query that is not one of those forms leaves the panel open and shows
an inline note under the box (`Type a time` when the box is empty, `Use a time like 95 or 1:35`
otherwise) that retyping clears, and `Close`, a click on the backdrop, Ctrl+J again, `Stop`,
selecting another song, or a preview that stops reporting a length closes it; it opens only while
a preview with a known length is loaded. Plain `J` opens a transient Jump to File
panel over the showing song list (a browsed album or playlist's songs, search results, or All
Songs): each row is numbered like the browse list, typing filters its cached row titles
(each typed word must appear in the row's artist-and-title text, in any order, case-insensitively), Up and Down move the selection bar through the matches (the first
match until you move it), and Page Up and Page Down move it one page of visible matches at a
time, clamped like Up and Down; every highlight move scrolls the panel's list only as far as
needed to keep the row in view, and Enter or `Jump` plays the highlighted row — or a row click plays
that row — closing the panel; the panel's button row reads `Jump`, `Enqueue`, `Close`, and
`Enqueue` queues the highlighted row to play on the next forward step (the same one-row queue the
browse menu's `Play next` fills), closes the panel, and plays nothing now, while with no matching
row it changes nothing and leaves the panel open; `Close` or a click on the backdrop closes it, and
it opens only on those song lists. A `Reload` button beside `Sort`
refetches the library's artists list and returns to the Artists list, clearing any active search
while leaving the typed query in the search box. A `Save list` button beside `Reload` opens a
transient naming panel over the showing list, like Winamp's playlist editor's Save list button:
type a name and press Enter (or the panel's `Save` button) to save the showing song list's song
ids under that name in showing order — the rows themselves are not copied — with an empty box
keeping the panel open with an inline `Type a name` note, a name containing `:` showing
`Use it without a colon` (the settings line's separator is the colon), a name carrying a line
break (a multi-line paste can put one in the box) showing `Use one line`, and a name carrying any
other control character showing `Use plain text`, and a trimmed name longer than 4096 bytes
showing `Use a shorter name`; typing clears the note.
Saving over an existing list's name (any case) keeps one saved list and replaces only its ids,
keeping the name as first saved, and the showing list is left showing. With no Apple Music session
stored, the save is local only and the panel closes with it. With a session stored, the panel stays
open while the list is also offered to the user's Apple Music library: its note line shows
`Saving to Apple Music…` while the create request runs, then `Saved to Apple Music` when the
playlist was created (it appears the next time the Playlists level is fetched — opening it
with the `Playlists` button shows it), or
`Apple Music save failed` — `Apple Music save failed — sign in again` when Apple Music rejected the
request as unauthorized, typically a developer token without the write scope, or
`Apple Music save failed — rate-limited, try again` when Apple Music answered HTTP 429 and the
save can simply be retried — when it did not, with the failure's verbatim report on the terminal. When the saved list already has an Apple
Music copy, the save creates the replacement first and then removes the old playlist, so
re-saving keeps a single copy instead of adding another; a failed create leaves the old copy and
shows the failure note, and a failed removal is reported on the terminal while the new copy stays
recorded. The saved list stays local either way; pressing
`Save` again saves and offers it again, and the panel's backdrop, `Close` button, or Escape closes
it once the note is showing. The remote `--save-list-as <name>` command saves the same showing
ids under the trimmed name through the same replace-or-append and Apple Music create path without
opening, closing, or editing this panel; a colon-bearing name, a non-song view, and an empty,
loading, or failed list are silent no-ops there. The panel's button row reads
`Save`, `Delete`, `Close`: the box's Enter keeps submitting `Save`, and deleting is the button only
— typing a saved list's name (any case) and pressing `Delete` removes that list, keeping every
other saved list in stored order, and the shortened list survives relaunches. A Playlists list
already loaded keeps the removed list's row until that view is fetched again; the next fetch
rebuilds the rows without it. A name carrying a line break (a multi-line paste can put one in the
box) shows the same `Use one line` note the save flow uses, any other control character shows
`Use plain text`, and a trimmed name longer than 4096 bytes shows `Use a shorter name`. An
unmatching name shows an inline
`No such playlist` note and removes nothing (with the panel staying open, like every other refused
name); deleting a list whose songs are showing changes nothing about the showing rows or
playback — it touches only the saved list. The panel's backdrop, `Close` button, or Escape closes
it without saving, and opening any other panel closes it too.
The same naming chrome draws the `RENAME LIST` panel: choosing `Rename list` on a saved list's
Playlists row prefills the box with that list's stored name (selected so typing replaces it), and
`Save` or Enter renames it in place — its song ids and stored position stay, its Playlists row
updates immediately, and a name another saved list already carries shows `A list has that name`
and changes nothing. When you are signed in and the list has an Apple Music copy, the same
rename also renames that playlist to the new name — without creating a second playlist or moving
its songs; a failed rename is logged and keeps the old remote name while the local rename stands,
and two renames that finish out of order send the newest name again so the copy converges.
Signed out, or for a list never saved to Apple Music, the rename sends nothing, so an older remote
copy keeps its old name. The renamed list survives relaunches.
The same naming chrome draws the `ADD TO LIST` panel: choosing `Add to list` on a song row opens
it with an empty `Playlist name` box and only `Save` and `Close`, holding the right-clicked row's
song rather than the playing track; the OPTIONS menu's `Add to list` row opens the same panel for
the current track instead — playing, paused, or restored stopped — and opens nothing when no track
is current, the current track is a stream URL, or no saved list exists; the remote-control
`--add-current-to-list <name>` command appends that same track to a named saved list without
opening the panel. Every one of the seven append flags — `--add-to-list` and its six siblings —
refuses a name no saved list carries on the client before the socket is resolved — the usage
error names the nearest saved name when one is a near miss — so a mistyped name cannot ride the
wire to a silent no-op. `Add album to list` on an
album row opens it with every song that album's fetch returns, in album order, and starts no
playback. `Add artist to list` on an artist row opens it with every song of that artist's albums,
in album order, and starts no playback. `Add genre to list`, `Add year to list`, and
`Add composer to list` on a group row open it with every song of that group in stored order and
start no playback. `Add list to list` on a saved list's Playlists row opens it with that saved
list's stored song ids in stored order, without opening the list, switching view, changing the
selection, or starting playback; a library playlist row, another level, no selected row, or a
saved list storing no ids opens nothing. `Add all to list` opens the same
panel with no row selected,
holding every song the showing `Songs`, `All Songs`, or `Recently Played` list draws in showing
order; a loading, failed, or empty list opens nothing. Beneath the box, every saved list draws in
stored order as a pick list; clicking one fills the box with its full stored name without appending
anything (and clears any earlier refusal note), leaving `Save` or Enter to append exactly as typing
does. While the panel is open, the plain Up and Down keys do the same by keyboard: they move the
row highlight over the saved lists and fill the box with the highlighted list's full stored name,
exactly as a click does, and the highlighted row draws with the same row-highlight style the OPTIONS
menu uses. From no highlight, Down picks the first saved list and Up the last, stepping one list at
a time and stopping at either end; a move that leaves the highlighted row out of the fixed-height
list scrolls it fully into view. Typing in the box clears the highlight and keeps the typed text,
and Enter and `Save` are unchanged — they still append the box's name (typed or picked) exactly
once, and a pick move never appends on its own. A name longer than 28 characters draws clipped with a trailing `…`, though the click still
fills the full name, and a long saved-list set scrolls in a fixed-height list while `Save` and
`Close` stay drawn below it. Type a saved list's name (any case) and
press Enter or `Save` to append the captured song ids to the list in its stored position — the
list keeps its name, its earlier ids keep their order, the appended ids follow in showing order,
and a duplicate id adds a second copy, as Winamp's playlist editor does; every other saved list is
untouched and the panel closes. An empty box shows
`Type a name`, a name containing `:` shows `Use it without a colon`, a name carrying a line break
shows `Use one line`, any other control character shows `Use plain text`, a trimmed name longer
than 4096 bytes shows `Use a shorter name`, and a name no saved list
carries shows `No such playlist`; each keeps the
panel open and adds nothing. When you are signed in and the list has an Apple Music copy, the
same append also adds the song to that playlist — without creating a second playlist, renaming
it, or refetching anything. An `Add all to list` append adds every captured id in one request, in
showing order. A failed addition is logged and the list's Apple Music copy is then replaced from
its stored songs, so the two copies converge instead of the remote one staying without the
appended songs.
Signed out, or for a list never saved to Apple Music, the append sends nothing, so that remote
copy stays unchanged until the next save. The append refetches nothing, and the showing rows,
selection, playback, and current view are untouched. `Close`, a click
on the backdrop, or Escape closes it and clears its song, name, and note so the next open starts
empty. The press saves the shared `Songs` list and the flat All Songs and Recently Played lists. It
changes nothing on the other eight levels (Artists, Albums, All Albums, Recently Added,
Playlists, Genres, Years, and Composers) or when the showing list is empty, loading, or failed —
like Sort's no-ops, no panel opens, nothing is persisted, and no fetch is disturbed. The title bar's `M` button (or `Ctrl+F1`) opens
a transient About panel naming the app, showing its `v`-prefixed package version, the line
`The classic Winamp look, rebuilt in Rust — with Apple Music as the library.`, and the active
library source (`Library: Apple Music` once a MusicKit session is stored, `Library: Sample
library` otherwise); `M` (through the backdrop over its slot), `Ctrl+F1`, the panel's `Close`
button, or a click on the backdrop outside the panel closes it, and opening it while the window is
rolled up restores the window first. The OPTIONS menu's `Play URL...` row (between `Jump to file`
and `Bookmarks...`) opens a transient `PLAY URL` panel that plays a URL the library does not name —
an internet radio stream, say: the box opens holding the last URL a play succeeded with, already
selected so typing replaces it (it is empty before any URL succeeds); type an `https://` URL and
press Enter (or the panel's `Save` button) to play it directly through the audio backend (a submit
mid-fade ends the fade and restores the saved volume, like any other play), and a successful play
stores that URL as the next open's seed, closes the panel, and clears the box (the Now Playing bar,
the window title, and the `--now-playing` query all name the stream by its URL — the `url:` prefix
is an internal marker that never shows). A submit starts the readout over — the previous song's
elapsed/total, status-row format, and seek bar clear, and the poll fills them again from the URL
(or, for a refused URL, from the source still playing). The remote control's
`--play-url <url>` opens this same panel seeded with the URL and submits it, so the remote route
closes on success and keeps the panel open with the inline report on failure exactly like a typed
URL, and a remote success updates the remembered URL the same way. A URL that answers
with an open-ended mp3 stream — an internet radio stream — plays as it downloads, until the server
closes it: the seek bar stays empty and the status row reports no length or format for it, since a
live stream has no end to measure, while the visualizer keeps following the audio. A stream that
sends its response headers and then no audio data for 30 seconds fails the play with a stderr
report naming the stream URL, rather than leaving the player waiting on it. That abandoned read
keeps its connection until the server sends or closes; once 16 stalled stream reads are still
waiting, a further streaming play is refused at once with a stderr report naming the limit instead
of starting another, and plays normally again once one of the stalled reads ends. A blank box keeps the
panel open with an inline `Type a URL` note and calls nothing, a URL longer than 4096 bytes keeps it
open with `URL is too long` and calls nothing — a successful play would store the URL verbatim as
the remembered last URL, so an unbounded URL could make every later save refuse past the settings
file's one-MiB cap — and a non-`https` URL keeps it open
with the same wording the preview validation reports (typing clears the note, and the failure is
also logged to stderr); neither a blank, over-long, nor a refused submit changes the remembered URL, and a
submit another play supersedes leaves the panel open without changing it either, so the next open
shows the last one that did succeed. The panel's `Bookmark` button saves the box's trimmed URL as
a stream bookmark even before it plays, as one `bookmark=<url>` line in the settings file, in the
order saved, so it survives a relaunch. A blank box shows `Type a URL`, a URL the play validation
refuses (a non-`https` URL or an internal address) shows that same wording, and a URL already
saved shows `Already bookmarked`; a URL longer than 2048 bytes shows `URL is too long`, and a
list already holding 256 saved URLs shows `Bookmark list is full`; none of these writes a line or
changes playback, and the panel stays open and keeps its text in every case. The remote control's
`--bookmark <url>` appends the trimmed URL to the same saved bookmarks without opening the Play
URL or BOOKMARKS panel or playing anything; a blank, play-refused, already-saved, over-long, or
full-list URL changes nothing. The panel's button
row reads `Save`, `Bookmark`,
`Close` — no `Delete`. `Close`, a click on
the backdrop, or Escape closes the panel without
playing, and opening any other panel closes it too.
The OPTIONS menu's `Bookmarks...` row (between `Play URL...` and `Preferences...`) opens a
transient `BOOKMARKS` panel listing every saved stream URL by its label — the `https://` scheme
dropped, and a label longer than 28 characters clipped to 28 with a trailing `…`. Choosing a row
plays that URL through the same Play URL route a typed URL takes: a successful play closes both
panels and becomes the remembered last URL, while a refused URL leaves the Play URL panel open
with the same inline report. Each row's `Delete` removes only that URL and keeps the panel open
with the other rows in order. While the panel is open, Up and Down move the row highlight over the
saved URLs, clamping at the first and last row, and the highlighted row's play button draws with
the OPTIONS menu's row highlight; Enter plays the highlighted URL exactly like clicking its play
button, and Delete removes the highlighted bookmark exactly like clicking its `Delete` button,
leaving the highlight on the row that shifted into the deleted row's place — or the new last row
when the deleted row was last — and an empty list reads `No bookmarks` with every one of those
keys inert; reopening the panel starts the highlight at the first row. With the panel closed,
plain Delete keeps removing the showing songs list's selected row.
`Clear all` empties the whole saved list in one press, leaving the panel open
on `No bookmarks` with playback, the Play URL panel and its box, and the
last-played URL untouched; `Close`, a click on the
backdrop, or Escape closes it. The remote `--delete-bookmark <url>` removes a saved URL without
opening the panel: the trimmed URL must equal a saved entry, the other rows keep their order, an
unknown URL is a silent no-op, and the panel's own open or closed state is untouched. The remote
`--clear-bookmarks` empties the whole saved list the same way without opening or needing the
panel, leaving its open or closed state, the Play URL panel and its box, the last-played URL, and
playback untouched. Ctrl+D closes and opens the panel like the OPTIONS row (the
configurable `bookmarks` action; Nostalgia's own binding). The panel is not saved, so a relaunch
does not reopen it.
The OPTIONS menu's `Preferences...` row
(between `Bookmarks...` and `File info`) opens a transient `PREFERENCES` panel with five saved
settings. Its `Fade out (seconds):` box holds the saved fade-out length (two seconds until you
change it): type a whole number from 1 to 10 and press Enter to save it — the next Shift+V,
`Stop with fadeout`, or remote `--fade-out` fades over that many seconds (a remote fade sets the
same saved length), and a fade already running keeps the length it
started with — while any other text keeps the panel open with the inline note
`Enter a whole number of seconds (1-10)`. Its `Title format:` box holds the saved track-name
format, or an empty box for the built-in `<number><artist> - <title>` naming: type a format using
`%a` (artist), `%t` (title), `%n` (number), `%l` (length), `%b` (album), `%y` (year), `%g`
(genre), `%c` (composer), `%d` (disc number), `%r` (rating, `Explicit` or `Clean`), and `%%` (a
percent sign) and press
Enter to save it — the window title and the scrolling Now Playing title use it, and an unknown
token or a trailing `%` is shown verbatim rather than refused, while an empty box restores the
built-in naming. A format carrying a line break keeps the panel open with `Use one line`, since
the settings file stores the format on one row; any other control character keeps it open with
`Use plain text`, matching the settings loader and the remote commands; a format longer than 4096
bytes keeps it open with an inline `Format is too long` note and saves nothing, and typing clears
any of these notes. A token whose source supplies no value renders empty. The token hint beneath the box is followed by a `Preview:` line that renders the
box text against the playing track — or the sample library's first song when nothing is playing —
so it updates as you type; an empty or all-spaces box previews the built-in naming against the
same track. The preview saves nothing: Enter still saves the trimmed box text as before.
Its `Skin file:` box holds the saved `.wsz` skin pack path, or an empty box for
the base skin: type a path and press Enter to save it — a readable pack is saved by its
canonical absolute path, so a relative path typed now still names the pack at the next launch
from another directory; an unreadable
or unparseable path keeps the previous pick with a note naming the error, and an empty box clears
the saved path. A path carrying a line break keeps the panel open with `Use one line` and starts
no check, since the settings file stores the path on one row and the writer would otherwise flatten
the break into a different path the next launch reads; a link whose canonical target adds a control
character is refused by the check with the pack's error, so the saved path always stays on one row.
The pack is checked on a background task,
so the window keeps responding while a large pack is read and decoded; the row shows `Checking the
skin pack` while the check runs, and a new submit replaces a pending one. A check still running after 30 seconds — a pack on a filesystem
whose read never returns, say — is reported like an unreadable pack and keeps the previous pick. A saved or cleared path shows `The skin applies at the next
launch`, because the palette is installed before the first view. A pack's `pledit.txt` supplies its `Normal`, `Current`,
and `SelectedBG` row colors and its `NormalBG` list-well fill, so `NormalBG` replaces the base
skin's pure-black browse and playlist well. The panel's `Key action:` pick list selects one of
the configurable classic actions from the keyboard table below, `Current:` shows that action's
binding — a saved keysym, `Unbound` for a saved empty binding, or the classic chord followed by
`(default)` (an action with two classic chords reads `a or ctrl+a (default)`) — and the `New
binding:` box takes one keysym. `Set`, or Enter in the box, binds the selected action through the
same parser the `key-<action>=` settings rows use, so the binding applies to the running window
at once and is saved as the matching row. A malformed keysym keeps the panel open with
`Enter a keysym (one key with optional ctrl+, shift+, alt+, or logo+)`, a chord another saved
override already claims shows `Already set to <action>` naming the action that holds it, and an
empty `Set` shows `Type a key`; none of them changes the keymap. `Clear` unbinds the action
(`Unbound`, and nothing answers its old chord), `Default` drops only that action's override and
restores its classic binding, and `Reset all` drops every override so the whole classic table
returns — and the remote `--reset-keys` command performs the same step with the panel closed or
open, leaving the panel's open state, boxes, and notes untouched. The remote `--set-key <action>=<keysym>` command performs the key row's `Set` step the same way — the binding applies to the running window at once and is saved as the matching `key-<action>=` row — while a value the keymap would not accept is refused: `--set-key` refuses it before the socket is resolved, and a hand-built wire value that reaches the player gets the player's own one-line refusal and leaves the map untouched. The panel's `Output device:` row lists the host's
output devices and highlights the saved one; the list is looked up on a background task, so the
window keeps responding while the backend answers (the row shows `Looking up the output devices;
the audio backend has not answered yet` until then). Clicking a name routes playback there and
restarts the current preview from its beginning, leaving a paused preview paused (a button reads
`Default` when the host reports no names, and selecting it returns to the default device). A
`Refresh` button beside the row's label re-lists the host's devices without closing the panel,
so a device connected or removed since the panel opened appears or disappears; the lookup runs on a background task too, so the window
keeps responding while the backend answers, it clears a failed-enumeration note and leaves the
saved pick and any pending switch alone, while a failed refresh shows the same enumeration note. A
refused name keeps the current device playing,
draws the backend's error as the row's note, and leaves the saved pick unchanged; a name no host
device answers reports that name and, when the host reported any, lists the host's device names
and counts any devices the host could not name, so a typo or a renamed device shows what can be
picked instead. When no
output device opened at startup, the launch notes that it fell back to silence, that playback
will be silent, and that fixing the audio device and restarting recovers sound; every device
pick is then refused with that reason instead of reporting a switch. A switch the
backend cannot answer within its bound — typically a pick queued behind a preview still loading —
saves the pick and notes `The output device change is pending; the audio backend has not answered
yet`; the row says the same while the answer is in flight, and the rest of the window keeps
responding. The worker applies the queued command when it reaches it. When a MusicKit session is
stored, a `Sign out` button draws after the device rows: pressing it clears the stored session
and the saved `music_kit_user_token=` line (even one this launch reused), shows
`Signed out; using the sample library`, and switches the browse behind the panel to the sample
library's artists while leaving the panel open and playback, volume, equalizer, and the current
preview untouched. It also forgets which Apple Music playlist each saved list mirrored, because
those ids belong to the account just signed out of; the local saved lists stay. Its cached library
rows go too, so a signed-out fetch that fails cannot show the previous account's songs. The remote
command `nostalgia --sign-out` performs the same effect with the panel closed, and changes
nothing with no stored session or a sign-in pending. After that
sign-out the `Sign out` row is replaced by a `Sign in again` row:
pressing it reopens the browser sign-in with the same developer token the cleared session
carried and marks the flow pending, so a second press while it runs does nothing. The press
forgets the recorded playlist ids before the flow starts, so a flow that reaches a different
account cannot edit the previous account's copies. A successful
flow restores the signed-in library, drops the signed-out note, and saves a fresh
`music_kit_user_token=` line; a failed one keeps the row and the note to try again. A launch
sign-in that fails, or whose thread cannot start, keeps the developer token it tried in memory
instead of dropping it: opening Preferences then draws a `Sign in` row after the device rows, and
pressing it reruns the same browser flow. A successful flow restores the signed-in library and
replaces the row with `Sign out`; a failed one keeps the `Sign in` row. No account row draws while
a retry is pending, and the browse panel's `Sign in again` has the same retained token to repeat
in that run. The developer token is kept only in memory, so relaunching after a sign-out still
starts on the sample library with no saved token. A saved device
is restored on the next launch; a saved name the backend refuses at launch is logged with its
error and stays in the settings file. `Close`, a click on the backdrop, or Escape closes the
panel without saving, and opening any other panel closes it too. The LCD's `O` letter, Alt+O, the options button at the
end of the transport row, or a right-click anywhere on the player (title bar, LCD, seek strip,
transport row, equalizer, or the rolled-up shade strip, but not the library), like Winamp's
main-window menu, opens an `OPTIONS` menu over the player listing `Always on Top: On/Off`,
`Time: Remaining/Elapsed`, `Autoscroll song name: On/Off`, `Visualizer: Shown/Hidden`, `Visualization window: Shown/Hidden`, `Playlist window: Shown/Hidden`,
`Equalizer: Shown/Hidden`, `Library: Shown/Hidden`, `Stop with fadeout`, `Stop after current: On/Off`, `Repeat: On/Off`, `Shuffle: On/Off`, `Manual playlist advance: On/Off`, `10 songs back`, `10 songs forward`, `Back 5 seconds`, `Fwd 5 seconds`, `Start of list`, `End of list`, `Jump to time`, `Jump to file`, `Play URL...`, `Bookmarks...`, `Preferences...`, `File info`, `Add to list`, `Export list...`, `Import list...`, `About Nostalgia`, and `Close`, with each label reflecting the current
state. `Autoscroll song name: Off` stops a too-long title's automatic scrolling — the roller coasts to a stop at the offset it had, the hand drag still scrolls the title by holding the left button on it, and turning the row back on resumes the scroll from the stopped offset — while its LCD tick duties (the mixer-level readout flashes and the fade-out countdown) keep running. Choosing a row applies that one toggle and closes the menu; `Playlist window: Shown/Hidden` opens or closes the separate playlist editor window exactly like the `PL` button and Alt+E; `Stop with fadeout` fades out and stops exactly like Shift+V while a preview plays and stops like V while paused or stopped; `10 songs back` and `10 songs forward` jump ten songs back or forward exactly like keypad 1 and 3 (doing nothing beyond closing the menu with no song list showing); `Back 5 seconds` and `Fwd 5 seconds` seek five seconds back or forward exactly like the Left and Right arrows (scheduling no work, exactly like the arrows); `Start of list` and `End of list` jump to the first or last song of the list exactly like Ctrl+Z and Ctrl+B (only closing the menu with no song list showing); `Jump to time` and `Jump to file` open the Ctrl+J and J panels (doing nothing beyond closing
the menu while that panel is unavailable); `Play URL...` opens the Play URL panel (it needs nothing from the library, so it is always available); `Bookmarks...` opens the Bookmarks panel; `Preferences...` opens the Preferences panel; `File info` opens the Alt+3 File info panel for the showing song list's selected row when one
is picked and for the current track otherwise (doing nothing beyond closing the menu when there
is neither a song row selected nor a current track); `Add to list` opens the `ADD TO LIST` panel
carrying the current track rather than the browse selection, closing the menu and opening nothing
when no track is current, the current track is a stream URL, or no saved list exists;
`Export list...` opens the `EXPORT LIST` panel over the showing song list — the `Songs`, All Songs,
and Recently Played lists only, doing nothing beyond closing the menu on any other view or while
that list is empty, loading, or failed — which writes the list's song ids to a text file you name.
The file is plain UTF-8 text holding the ids in showing order, one per line with a trailing newline
and nothing else — no extension is enforced and no name line is written — and a reader of that
shape trims every line and skips blank lines and lines starting with `#`, so comments can travel
with the file. The typed path is written as given: a relative path resolves against the process's
current directory, and an existing file is overwritten. An empty or whitespace-only path keeps the
panel open with a `Type a path` note and writes nothing, while a path that cannot be written keeps
the panel open with an `Export failed` note and logs the error on stderr; a keystroke in the box
clears the note, and `Close`, a click on the backdrop, or Escape closes the panel without
writing. The remote `--export-list <path>` command performs the same file work without opening a
panel — the same bytes for the same list, a relative path resolving against the player's current
directory, and an existing file overwritten — and a view whose showing list is not exportable
prints one line on the player's stderr naming the showing list as not exportable while the client
still exits 0, writing nothing and changing no state.
`Import list...` opens the `IMPORT LIST` panel over any view — it reads no showing list —
which reads a text file of song ids and stores them as a saved list named after the file's stem:
importing over an existing list's name (ignoring case) replaces that list's ids in place, keeping
its stored name and position, and otherwise appends a new list at the end; the Playlists view shows
the result at once, and the settings file persists it like every saved list. The reader takes
exactly the file shape the writer above produces: every line is trimmed, blank lines and lines
starting with `#` are skipped, and every other line is one song id, read in file order. Import is
local-only: it issues no Apple Music request and leaves any remote copy of the list alone. Every
refusal keeps the panel open and saves nothing — an empty or whitespace-only path with a
`Type a path` note, an unreadable file with an `Import failed` note (the error is logged on
stderr), a file whose lines hold no song ids with `The file holds no song ids`, an id that is
padded with whitespace, contains `,`, or contains a control character with `One of the song ids is
not plain text`, and a stem the settings line cannot carry — for example one with a colon — with
the same note the Save list panel gives it. A keystroke in the box clears the note, and `Close`, a
click on the backdrop, or Escape closes the panel without importing. The remote
`--import-list <path>` command performs the same file work without opening a panel — the same
stored list for the same file, on every browse level, since import has no gate — and every
refusal prints exactly one line on the player's stderr and stores nothing while the client still
exits 0: an unreadable file, a file holding no song ids, an id the settings line cannot carry,
and a stem the settings line cannot carry. `About Nostalgia` opens the
About panel, and `Close`, a click on the backdrop, or Escape closes the menu. Opening it while the
window is rolled up restores the window first, and the menu is not saved. Alt+O also closes it
and works while the search box has focus, without changing the query. Opening highlights the
first row; Up and Down move the highlight, stopping at either end, and Enter invokes the
highlighted row even if the covered search box has focus, without submitting a search. Mouse
clicks keep the same behavior. On the unshaded player, a right-click opens the menu only while no other transient panel is open; behind one it does nothing and leaves that panel up. A
plain or Shift-held Escape press closes whichever transient panel is open, like its `Close`
button or the backdrop — the Sort panel included, which closes without reordering anything; with
no panel open Escape keeps its existing behavior. The window's shade
button, a double-click on the bar, or a double-click on the rolled-up strip rolls the window
up to the base skin's single 14px shade bar — the title bar's own chrome with the compact transport
on it, like the reference windowshade capture: the `M` menu button, Previous, Play, Pause, Stop,
Next, the same elapsed-over-total time readout, a seek slider over the preview's own length, a
volume slider, and the shade, minimize, and close buttons — where Play starts or resumes and Pause
pauses or resumes a paused preview, and back, by the shade button, a double-click on the bar's blank
chrome, or `Ctrl+W` again.
Pressing the bar's blank chrome moves the window, like the title bar does unshaded. Its `–` and `✕` buttons minimize and close. The window title (the name the desktop
environment shows for the app) names the current track as
`<number>Artist - Title - nostalgia` (omitting the number or artist when empty), ending in ` [Paused]` while paused and ` [Stopped]`
while stopped, like Winamp's taskbar title. It keeps the interrupted track's name across Stop, names
a played stream by its URL alone with the same suffixes (the `url:` prefix is an internal marker),
and reads just `nostalgia` when nothing is current or the current id is an unknown id that is not a
stream URL.
With the window focused, the classic Winamp keys drive playback: Z and B step back and forward
(a Z press restarts the loaded preview from its start once it has played at least three seconds),
Shift+Z and Shift+B step to the first song of the previous or next contiguous artist-and-album
run in the showing list (Nostalgia's own bindings extending Z and B: the album step ignores
Shuffle, wraps at the list's ends only under Repeat, and does nothing when the list, the current
track, or that direction has no album, while plain Z and B still step one track),
X plays, C pauses (or resumes while paused), V stops, Shift+V fades the playing song out over the saved fade length (two seconds by default) and then stops (the volume setting is left unchanged; while paused or stopped it acts as Stop; a Shift-held click on the Stop button, in the transport row, the shade strip, or the library footer, and the options menu's `Stop with fadeout` row do the same, while a plain click stops at once), Ctrl+V arms (or disarms) Stop after current — the playing song then
plays to its natural end and playback stops instead of advancing, once, shown only by the
options-menu row (`Stop after current: On/Off`), R toggles Repeat and S toggles Shuffle, A (or Ctrl+A) toggles
always-on-top for the main window, the playlist editor, and the visualization window, and T (or
Ctrl+T) switches the LCD time readout between elapsed and remaining time (the same actions as the on-screen A
controls and a readout click), E shows or hides the equalizer panel exactly like the `EQ` button
beside the balance slider (Alt+E opens or closes the playlist editor window exactly like the `PL`
button, and Alt+G the equalizer panel like `EQ`, as Winamp's Alt+E and Alt+G toggle its playlist editor and
equalizer), L or Shift+L shows or hides the docked library panel exactly like the OPTIONS menu's
`Library: Shown/Hidden` row, changing no playback, equalizer, browse, search, or selection state and doing
nothing while the window is shaded (this is Nostalgia's own binding, not a Winamp one; Ctrl+L
remains the Play URL panel), and the up/down arrows nudge the volume while the left/right arrows
seek five seconds back or forward. Ctrl+Up and Ctrl+Down step the browse selection bar one row up or down
over the showing list, Winamp's playlist editor's selection keys, scrolling the list only as far as needed
to keep the newly selected row in view; like the Alt+Up/Alt+Down row moves the step is a no-op with no
selection, at the first or last row, or on a loading or failed list, and it reorders nothing, so reopening
or backing out of the list still shows its library order. Shift+F10 opens the browse row context menu
for the selected row, closing any other transient panel first, restoring a shaded window before the
menu draws, and doing nothing when the showing list has no selected row. With NumLock on, keypad 4, 5, and 6 play the previous,
current, and next song, 7 and 9 seek five seconds back or forward, and 8 and 2 nudge the volume,
and 1 and 3 jump ten songs back or forward through the same list, stopping at its ends, like Winamp.
The top-row digits above the letters seek through the loaded preview: `1` through `9` jump to
10% through 90% of its length and `0` jumps to its end, doing nothing while no length is known
or while a transport transition is still reaching the backend, while keypad digits keep their
transport bindings.
Ctrl+Z plays the first song of the list Z and B step through
and Ctrl+B plays its last song. A Ctrl-held click on the Previous or Next button, in the
transport row, the shade strip, or the library footer, does the same, while a plain click steps one
song. Ctrl+W rolls the window up into shade mode and back, like the title
bar's shade button. Ctrl+P opens and closes the Preferences panel exactly like the OPTIONS
menu's `Preferences...` row, restoring a shaded window first. Ctrl+L opens and closes the Play
URL panel exactly like the OPTIONS menu's `Play URL...` row, restoring a shaded window first.
Ctrl+S opens and closes the Save list naming panel exactly like the browse row's `Save list`
button, restoring a shaded window first. Ctrl+D opens and closes the Bookmarks panel exactly like
the OPTIONS menu's `Bookmarks...` row, restoring a shaded window first; it is the configurable
`bookmarks` action, Nostalgia's own binding (Winamp has none), and Ctrl+B stays Last Track. While
the BOOKMARKS panel is open, Up and Down move its row highlight, Enter plays the highlighted URL,
and Delete removes the highlighted bookmark, each exactly like the row buttons' clicks.
Ctrl+Shift+E opens and closes the separate visualization window exactly like the OPTIONS menu's
`Visualization window: Shown/Hidden` row. Delete removes the selected song row from the showing songs list, like
Winamp's playlist editor's Remove selected: a no-op with no selection or on any list the shared
songs buffer does not show, and it rides the same plain-key gate Backspace does: chords keep
their window-manager meaning, so even Shift does not reach it. On a saved list's songs it also
shortens that saved list, exactly as the browse Delete paragraph above describes.
Ctrl+Shift+Delete clears the showing song list (one-shot, like Sort, a saved list's songs
included — their saved ids stay untouched; a no-op when the list is
empty, loading, or failed, or on any list the shared songs buffer does not show, and it does
nothing on the other views). Backspace steps the browse list back one level exactly like the
`Back` button, and does nothing at the Artists list; Home snaps the browse list to its first row
and End to its last, like `Top`, and Page Up and Page Down scroll it one page at a time in the
matching direction; while the `Search library` box is focused it keeps Backspace,
Delete, Home, and End for editing its query instead of navigating or removing a row. Ctrl+F moves keyboard focus to the
`Search library` box from any normal-mode browse level without searching or changing the current
view, list, selection, or typed query, and the box then takes typed keys as usual; in window-shade
mode there is no search box, so Ctrl+F does nothing. F5 refetches the library and returns to the
Artists list, exactly like the `Reload` button. While the window is focused, the system media
keys Play/Pause, Play, Pause, Stop, Next track, and Previous track drive the transport: Play,
Pause, Stop, Next track, and Previous track match the on-screen controls, while Play/Pause
toggles a loaded preview, from stopped starts the showing song list's selected or first row when
nothing is current, starts a relaunched session's restored last-played track when nothing is
loaded and the service remembers no URL, and otherwise stops a track with none. Previous — the button, the Z key, and the system Previous track key — restarts the
loaded preview from its start once it has played at least three seconds, and steps back before
that; with Shuffle on, Next picks a song not yet played this round (every song plays once before
any repeats) and such an earlier Previous retraces the
tracks actually played before the current one instead of stepping one row backward in the list.
While a song list is showing, Next, Previous (including a shuffled retrace), the preview-end
advance, Ctrl+Z/Ctrl+B edge jumps, and keypad 1/3 ten-song jumps scroll that list only as far as
needed to keep the landed row in view, like Winamp's playlist editor. The
volume slider and the up/down arrows set the audio backend's playback
level, and rolling the mouse wheel over the player panels nudges
the volume by one slider step in the roll's vertical direction, except that a roll over the drawn
seek slider, in the Now Playing bar or the shade strip, seeks five seconds forward or back instead;
a roll over the balance slider moves the balance by one step, and a roll over the equalizer's
preamp or a band moves that gain by one step; over the browse list the wheel keeps scrolling the
list instead. The balance slider sets its stereo
balance; a drag moving back toward the middle snaps to exact center within 10% of it. Shift+Left
and Shift+Right nudge the balance one slider step left or right, showing the same `Balance:`
readout as a wheel roll over the slider. While a volume
or balance slider is dragged, the LCD shows its level (`Volume: 72%`,
`Balance: 31% Left`) in place of the title until release; an equalizer band or preamp drag does
the same (`EQ: 60HZ +3 DB`, `Preamp: -12 DB`), and dragging the seek slider shows the target
(`Seek to: 01:23/03:30 (39%)`) the same way. An up/down-arrow, keypad 8/2, or wheel volume nudge
shows the same `Volume: N%` readout for about a second, like Winamp. A wheel roll over the balance
slider, the preamp, or a band shows that slider's readout the same way. The equalizer panel's on/off button,
sliders, and presets change the playing preview's curve live. The `AUTO` button loads a preset
automatically when a song is selected: while its button is sunken (on), a song whose trimmed primary
genre matches a preset name case-insensitively (say `rock` or `Rock`) applies that preset's whole
curve and names it in the preset field, while a blank or unmatched genre leaves the current curve
alone; while off, `AUTO` never changes the curve. Clicking `+12 DB`, `0 DB`, or
`-12 DB` sets all ten bands to that gain and leaves the preamp alone; the volume and balance are
remembered for the next track. Pressing the field — or Alt+P — opens the preset rows as a centered
modal menu listing `Save preset…` first, then the built-ins, then the saved customs, with the
highlight starting on the applied preset's row or on `Save preset…` when the curve reads `Custom`;
Up and Down move the highlight, clamping at the first and last row, and Enter activates the
highlighted row exactly as clicking it does. The menu closes on activation, on a backdrop press,
on Escape, and on opening any other panel, and every other key keeps its normal binding while it
is open. The preset menu's top row, `Save preset…`, opens a naming panel:
type a name and press Enter (or the panel's `Save` button) to save the equalizer's applied curve
— its stored preamp and band gains — under that name, and the panel's backdrop, `Close` button,
Escape, or opening any other panel closes it. An empty name keeps the panel open with an inline
`Type a name` note, a name already used by a built-in (any case) shows an inline `Already a
preset` note and saves nothing, a name containing `:` shows `Use it without a colon` (the
settings line's separator is the colon), a name carrying a line break (a multi-line paste
can put one in the box) shows `Use one line`, a name carrying any other control character
shows `Use plain text`, and a trimmed name longer than 4096 bytes shows `Use a shorter name`;
typing clears the note. Saving over an existing custom's
name (any case) keeps one row and replaces only its curve, keeping the name as first saved.
While a saved custom is the curve the preset field last applied, the preset menu also offers
`Rename preset…` directly after `Save preset…`: choosing it opens `RENAME PRESET` over the
equalizer with that preset's stored name in the box, selected so typing replaces it, and only
`Save` and `Close` buttons. Enter or `Save` renames the saved preset in place, keeping its stored
position, preamp, and band gains, so applying it afterwards yields the same curve; the menu row
shows the new name and, for the applied preset, the playing curve and the `Custom` label stay
put, `eq_preset=` is untouched, and the new name survives relaunches. Renaming refuses the same
bad names as saving — blank, a colon, a control character, a name over 4096 bytes — plus a
built-in's name and a name another
saved custom already uses (`A preset has that name`), keeping the panel open. The row is absent
when no saved custom is applied, and applying a built-in or deleting the applied custom removes
it. While a saved custom is applied, the preset menu also offers `Delete preset…` directly after
`Rename preset…`: choosing it opens `DELETE PRESET` with that preset's stored name already in
the box, selected, so one press of `Delete` (or Enter) removes the saved custom exactly as the
Save panel's `Delete` button or `nostalgia --delete-preset` does. Only that saved row
disappears: the applied curve and the `Custom` label stay, no other saved custom, `eq_preset=`,
AUTO, or playback changes, and the shortened list survives relaunches. `Close`, the backdrop,
Escape, or opening another panel cancels with nothing removed and leaves the plain `SAVE
PRESET` panel with an empty box next time. The delete row follows the same rule as the rename
row: it is absent while a built-in or hand-tuned curve is applied. The
panel's button row reads `Save`, `Delete`, `Close`: the box's Enter keeps submitting `Save`, and
deleting is the button only — typing a saved custom's name (any case) and pressing `Delete`
removes that custom and its menu row, keeping every other saved custom in stored order, and
the shortened list survives relaunches. A name no saved custom carries shows an inline `No such
preset` note and removes nothing (with the panel staying open, like every other refused name);
deleting the applied custom's name changes nothing about the playing curve or the `Custom`
label — it touches only the saved list, and AUTO, `eq_preset=`, and the live sliders are
untouched. The same by-name removal is available from the command line with `nostalgia
--delete-preset <name>` (see the command line section below): it trims the name, matches a saved
custom ignoring case, removes it in stored order, and never opens or touches this panel. A name
no saved custom carries is refused on the client before the socket is resolved — the usage error
names the nearest saved name when one is a near miss — so a mistyped name cannot ride the wire to
a silent no-op. The
same in-place rename is available from the command line with `nostalgia --rename-preset <name>`:
it renames the applied saved custom exactly as this panel's `Save` does, keeping its stored
position, preamp, and band gains and following the applied name, without opening or touching the
panel. With no applied custom, a stale applied name, a built-in's name, a name another saved
custom already uses, or a colon-bearing name it changes nothing and exits 0. The save
route is also remote: `nostalgia --save-preset-as <name>` stores the live curve under the name
exactly as this panel's `Save` does after its box is filled — replacing a matching custom in
place or appending a new one — without opening or touching the panel and without applying or
changing the live curve. A built-in or colon-bearing name changes nothing and exits 0.
The preset menu then offers the saved curves after the built-ins; choosing one applies its whole curve
(and the closed field reads `Custom` while it is applied, exactly as a hand-tuned curve does),
and the saved list survives relaunches in the settings file; an applied custom relaunches with
the label `Custom` and its curve restored, since the saved `eq_preset=` name keeps naming only
built-ins. Setting
`APPLE_MUSIC_DEVELOPER_TOKEN` at launch starts a browser-based MusicKit sign-in: browse and search
queries then read your Apple Music library through the REST API, and fall back to the built-in
sample library when it is unset. The settings file also saves the last successful sign-in's token
in a `music_kit_user_token=` line, and a later launch that has a saved token plus the environment
variable reuses that sign-in — no browser, no sign-in page, and the first library fetch is already
the signed-in one. A malformed saved token is ignored exactly like the unset case: the sign-in page
opens again, and the saved line is left alone until a fresh browser sign-in overwrites it or the
Preferences panel's `Sign out` row clears it. (A blank line is no saved token, so it takes the
unset path too.) When the saved token's shape is the thing at fault the launch says so on stdout —
`Apple Music could not reuse the saved sign-in: the user token must be a three-segment base64url
JWT, but ...; the sign-in page will open again` — so a relaunch that suddenly shows the sign-in
page again names the `music_kit_user_token=` line instead of looking like a first run (a token
Apple Music merely rejects is well-formed, so that case still prints no line). A
stale-but-well-formed one (Apple Music has stopped answering it) seeds a session instead, so its
queries are not answered by the sample library —
they reach Apple Music and fail with a browse-panel failure report naming the rejected sign-in
("Apple Music rejected the signed-in request — use the Sign in again button to re-authenticate")
together with a `Sign in again` button drawn under that report on every browse level (when the
offline cache holds rows for that level they are served with the cached-library note, and the
report and button stay above them, so the recovery is never hidden). Pressing
it re-runs the browser sign-in flow with the same developer token on a background thread; a
success stores the fresh session and refetches the failed list (the artists list and any flat
list showing); a child level such as an artist's albums or an album's songs, or an active search,
returns to Artists instead, so the previous account's rows are neither shown nor pressable and
reopening the level fetches it against the fresh session. The remembered name of the current
track is dropped too and resolved again against the fresh session, so the Now Playing bar and
window title do not keep showing the previous account's track when the new one does not hold it.
A stale token therefore no longer means
quitting and relaunching, and a failure leaves the report and the button in place to try again. A throttled
query (Apple Music answering HTTP 429 after too
many requests from your token — its report names the wait, `Apple Music is rate-limiting these
requests — wait a bit, then retry (the Retry button, or reopen the list)`, and
echoes `Retry-After` when the reply carries one) stays signed in and only needs the failed
fetch retried once the wait is over: the Artists view and the eight flat root lists offer
Retry in place, while an album's or song list's failure recovers by pressing Back and
reopening it. A user who wants a fresh flow
anyway presses the Preferences panel's `Sign out` row — the only control that clears the saved
line, on the next settings save; the panel's `Sign in again` row that then appears reopens the
browser flow with the same developer token — or, without the row, deletes the
`music_kit_user_token=` line
(with the variable still set) and relaunches. The
token is stored unencrypted in the settings file like the rest of its content
(the settings file is published readable only by its owner — a new file as
`0600` on Unix, an older file keeping its owner bits with every group and world
bit dropped — so the token is not exposed to other accounts on the machine, and
the settings directory the player creates for it is made owner-only at creation
too) —
delete the line to
force the browser flow — and the developer token itself is never saved: it keeps coming from the
environment, so a saved-token relaunch with the variable unset skips sign-in as today. A browse
level whose fetch fails while an earlier fetch of the same level succeeded (this run or a previous
one) shows that level's last fetched rows instead of only the failure report, with the
rows' footer naming them stale — `cached library — not refreshed` appended after the usual count —
so a dead network or expired token still shows the library's shape without it passing for live
rows. The cache is the file `browse-cache.json` beside the settings file (moving the settings file
with `NOSTALGIA_SETTINGS_PATH` moves the cache with it; with no settings path resolved nothing is
cached), rewritten after every successful fetch of each level and served only when it holds rows
for that level: a missing, empty, or corrupt cache, a cache file or link another account owns
(its rows could be that account's), and a level never fetched successfully all leave the plain
failure report, and the next successful fetch of a level replaces its cached
rows. Starting a browser sign-in — from the panel (`Sign in` / `Sign in again`) or at launch when
`APPLE_MUSIC_DEVELOPER_TOKEN` is set and no usable saved token exists — empties the cache first
(it writes an empty `browse-cache.json`, so another running player cannot republish the rows it
still holds in memory), since the flow can end in a different Apple Music account and its rows
must not be served to the account signing in; the saved-token reseed at launch keeps the cache, which belongs to the
account the token was saved for. If the launch cannot clear the cache, it skips that browser
sign-in and says so rather than pairing the previous account's rows with a new session. Signing out —
through the Preferences panel's `Sign out` row or the remote `--sign-out` command —
empties the cache too, so a signed-out fetch that fails reports the missing sign-in instead of
serving the account that just signed out. The remote `--clear-cache` command empties it on
demand too, without signing out: a user who wants the stale rows gone — after fixing the
network, or when `cached library — not refreshed` rows are in the way — drops the cache while
keeping the session, and the rows on screen stay until the next fetch replaces them. The same command also removes the cover-art cache file `artwork-cache.bin` and empties the in-memory cover cache (see the File info panel's cover description), so the one command clears every persistent cache the player keeps, while sign-out keeps its current browse-rows-only behavior. Playback plays the selected song's Apple Music preview through
`rodio` when the library supplies one, and updates the UI state either way. Stop silences the
preview through the audio backend. Pause pauses a playing preview and resumes a paused one; a pause
with no loaded preview stops the transport instead, since there is nothing to pause. Play resumes a
paused preview, restarts a stopped one from the
beginning, and restarts a playing one from its start; a replay from stopped keeps the playlist
number of the row that last played the track. With nothing current, no loaded or remembered
preview, and a song list showing, Play starts that list's selected row — or its first row when
nothing is selected — exactly as pressing the row does; the non-song views start no row even when
an earlier list's rows are still buffered, and an empty, loading, or failed song list starts
nothing. When a loaded preview reaches its end while playing, the player steps forward through the
showing list: to the next song, to the first song with Repeat on at the end, or, with Shuffle on, to
a shuffled song when another exists. Shuffle plays each song of the showing list once before any
repeats, like Winamp. With Repeat off on the last song it stops instead and keeps
that song queued for Play; with Shuffle on and Repeat off it likewise stops once every song of the
round has played, and Repeat on, Next, or Play after that stop starts a new round. A preview that
cannot play — its download fails or a preloaded advance cannot open the output device — counts as
ended for that advance, so with the normal advance rules the player steps past it (or stops there
when Manual playlist advance is on) instead of showing it as playing forever; after five such
failures in a row the next one holds on that song until Stop or a later preview loads. A URL
played through the `Play URL...` panel is not a row in that list, so its own natural end stops
instead, leaving the URL named for Play like any other stopped track. With Manual playlist advance
on (the
options menu's `Manual playlist advance: On/Off` row, persisted in the settings file like Repeat and
Shuffle), a song that plays to its end stops instead of advancing, whatever Repeat or Shuffle say;
Repeat, Next, Previous, Ctrl+Z/Ctrl+B, and the jump rows still move you, and turning it off restores
the normal end-of-song advance. The volume, balance, Repeat, Shuffle, and Manual playlist advance flags, the equalizer's on/off
state, AUTO choice, curve, and preset, the equalizer's saved custom preset curves, the song lists saved through the browse
`Save list` button (`user_playlist=<name>:<id>,<id>,…` lines, one per list), the songs you played
while signed out (`recently_played=<id>,<id>,…` one line, ids newest first), the stream bookmarks
saved from the Play URL panel or a remote `--bookmark` (`bookmark=<url>` lines, oldest first), the elapsed/remaining readout choice, the visualizer's
spectrum/scope/hidden mode, the autoscroll song-name choice, the equalizer and library panels' shown/hidden choices, the always-on-top
choice, the window-shade mode, the window's last screen position, the last-played track, the saved
MusicKit sign-in token, the last successful Play URL (`last_play_url=<url>`), the track-name format, the fade-out length (`fade_out_secs=<seconds>`),
the chosen output device (`audio_device=<name>`, written only once you pick a named device),
the per-song notes the File info panel's `Edit note`
box saves (`note-<song-id>=<one line>` rows, one per noted song), and the library's top-level browse list (Artists, All
Songs, All Albums, Recently Added, Recently Played, Playlists, Genres, Years, or Composers; a list opened from one of them
saves that one) are saved to `$XDG_CONFIG_HOME/nostalgia/settings.ini` (or
`$HOME/.config/nostalgia/settings.ini`) and restored at the next launch; `NOSTALGIA_SETTINGS_PATH`
overrides the path. The track-name format is the file's `title_format=` line, edited by the
Preferences panel's `Title format:` box or by hand: the tokens `%a` artist, `%t` title, `%n`
playlist-number prefix, `%l` formatted length, `%b` album, `%y` release year, `%g` genre,
`%c` composer, `%d` disc number, `%r` rating (`Explicit` or `Clean`), and `%%` a literal percent
name the current track in both the window title and the LCD's
`Now Playing:` line (with a format set, the line carries the whole naming), an unknown token and a
trailing lone `%` render verbatim instead of failing, and no line keeps the built-in naming the
player has always shown (`<number><artist> - <title>`, with the number only when the track came
from a list row and the artist only when the track has one). The skin pack is the file's
`skin=<path>` line (also edited through the Preferences panel's `Skin file:` box): a readable
`.wsz` pack recolors the chrome at launch, and the base skin is used when the path cannot be
read. The classic keyboard table is editable
through `key-<action>=<keysym>` lines in the same file, or through the Preferences panel's key
row, which writes the same lines:
the action names follow the classic keys — `next`, `previous`, `next-album`, `previous-album`, `play`, `pause`, `stop`, `fade-out`,
`repeat`, `shuffle`, `always-on-top`, `time-display`, `equalizer-panel`, `library-panel`, `preferences`, `jump-file`,
`play-url`, `save-list`, `bookmarks`,
`visualization-window`,
`open-selected`, `open-browse-context`, `back`, `remove-selected`, `scroll-top`, `scroll-bottom`, `scroll-page-down`,
`scroll-page-up`, `reload-library`, `volume-up`, `volume-down`, `balance-left`, `balance-right`, `seek-backward`, `seek-forward`,
`search`, `first-track`, `last-track`, `reverse-browse`, `randomize-browse`, `window-shade`,
`jump-time`, `stop-after-current`, `remove-all`, `move-browse-selection-up`,
`move-browse-selection-down`, `about`, `move-row-up`, `move-row-down`, `move-row-to-top`, and
`move-row-to-bottom` — and a keysym is one character that is neither whitespace nor a control
character, or a named key (`enter`, `backspace`,
`delete`, `home`, `end`, `pageup`, `pagedown`, `up` (`arrowup`), `down` (`arrowdown`),
`left` (`arrowleft`), `right` (`arrowright`), `f1`–`f12`)
optionally prefixed by `ctrl+`, `shift+`, `alt+`, and `logo+` (for example `key-next=j`,
`key-volume-up=ctrl+shift+k`). `control+` may spell `ctrl+` and `cmd+` may spell `logo+`, in any
order, and each modifier may appear at most once; a repeated modifier is malformed. A character
keysym is folded to ASCII lowercase, so `J` and `j` are the
same chord. A moved action stops answering its old key, an empty value unbinds
it (`key-next=`), and an unknown action, malformed keysym, or keysym another override already
claims is skipped like every other malformed line, with its stderr line naming which rule it
broke (and, for an already-claimed keysym, the action that holds it), leaving that action with
the binding it already had — its classic one unless an earlier line moved it.
Bindings matched by physical key position (Alt+E, Alt+G, Alt+O, Alt+P, Alt+3, Ctrl+Shift+1), the
keypad digits, and the system media keys stay fixed, as do the menus' own Up/Down/Enter keys while
the OPTIONS menu, the Sort panel, or the BROWSE context menu is open, the ADD TO LIST panel's own
Up/Down keys while it is open, the BOOKMARKS panel's own Up/Down/Enter/Delete keys while it
is open, and the equalizer preset menu's own Up/Down/Enter keys while it is open. The saved song lists survive relaunches too: the Playlists view lists them
again after the library's playlists, and opening one shows the saved order (ids the library no
longer answers are dropped); the whole list resolves within the same 30 seconds a browse fetch is
given, and a list still unresolved when that bound expires shows the songs panel's failure report
naming the list instead of loading forever; a `user_playlist=` line without a `:`, with a blank name, or with an
empty id list is skipped like every other malformed line, and the other lines still load. A saved list whose
signed-in save created an Apple Music playlist also carries a
`user_playlist_remote=<name>:<playlist-id>` line, written only after that create succeeded, moved
when the list is renamed and dropped when it is deleted; a re-save replaces the id with the
replacement playlist it created, and the settings file keeps no line for the removed copy. A line
with no `:`, a blank name or id,
or a name no saved list carries is skipped like every other malformed line. The signed-out Recently Played list is restored
at the next launch too, instead of starting over from the sample stand-in: the saved ids are
re-resolved at launch and the list reopens with those songs, ids the library no longer answers
being dropped like a saved list's stale ids; with a saved sign-in session the view keeps fetching
the service's own Recently Played list, and nothing is restored (a sign-in that races the
restore's answer drops the restored rows the same way). The signed-out list records only plays
made while no account is signed in: a play under a session stays in Apple Music's own Recently
Played list, so signing out never reveals the previous account's listening history. A blank or all-empty `recently_played=`
value leaves the saved list alone and prints nothing (an all-empty value is a valid empty list,
not a defect), and the other lines still load. The stream
bookmarks saved from the Play URL panel or a remote `--bookmark` survive relaunches too: each is one `bookmark=<url>` row,
kept in saved order (oldest first), and a blank row is skipped like every other malformed line;
a repeated URL stays as written, because the panel refuses a duplicate and only a hand-edited
file can carry one. The last-played track is restored at the next launch stopped: the Now Playing bar shows it, names it by title and artist once the launch can find the song — immediately from the built-in sample library when the saved id is a sample-library id, and after signing in from your Apple Music library otherwise — while the saved id text shows until then (a restored `url:` stream is never a library song, so the bar and the window title keep naming it by its URL — the title ending in ` [Stopped]` — until a new play replaces it), Play — the transport button, the X key, or the media play/pause key — starts it again from where that song last played: the file also saves the current track's position as a `resume-<song-id>=<seconds>` line, rewritten each second while the song plays (no line while it is under its first second), and a play of that song seeks the fresh preview there once; if the backend refuses that seek, the preview still plays from the beginning and one stderr line names the track, the saved position, and the cause. A song that plays to its natural end drops the line, so its next play starts from the beginning. A malformed seconds value is skipped like every other malformed line. The per-song notes survive relaunches too: each note the File info panel saved comes back as the file's `note-<song-id>=<one line>` row, restored into the next launch's state so the same track's panel shows it again; a row with an empty note or an id-less key is skipped like every other malformed line, and a later row for the same id wins, so a hand-appended correction stands. The window reopens at its saved position, clamped inside the monitor the window opens on: a point saved for a monitor that is no longer there — or for a monitor smaller than the player — reopens on screen at the nearest edge instead of hiding the window, and a point carried over from another monitor is re-anchored to the monitor the window opens on. The separate playlist editor window remembers its own open state, position, size, and rolled-up state the same way, with its own `playlist_window_visible=`, `playlist_window_position=`, `playlist_window_size=`, and `playlist_window_shaded=` lines, so a relaunch reopens it when it was open, rolled up when it was left that way, and at a resized window's saved size clamped on screen (at least 550×320), and leaves the main window's position untouched. The separate visualization window's
open state, position, and size are saved too, with their own `visualization_window_visible=`,
`visualization_window_position=`, and `visualization_window_size=` lines: it reopens at the next
launch when it was open at the last save and stays closed when it was closed, at its saved spot
clamped on screen and its saved windowed size (never below 240×135), and only its own open,
close, move, or resize changes those saved values, not the main window's or the playlist window's. Wayland reports no window moves, so no window position is saved or restored there. A relative `XDG_CONFIG_HOME` is ignored (the XDG spec requires an absolute one), so the `$HOME/.config` location is used instead (or persistence is disabled when `$HOME` is unset). When none of `NOSTALGIA_SETTINGS_PATH`, `XDG_CONFIG_HOME` and `HOME` gives a usable path, nothing is saved for that run and one line on stderr says so and names those three variables. A missing entry falls back to its default, and a malformed entry is skipped, leaving the setting
with its default or the value an earlier line set for it (a `NaN` number counts
as malformed; a byte that is not UTF-8 spoils only its own line, and a leading UTF-8 BOM is
ignored); each line it cannot use — a non-blank line without `=`, an unknown key, or a value
its field cannot take — also prints one line on stderr naming the line number, what was
wrong, and the offending key or value, capped at
the first 20 with one further line summing the rest (blank lines and an all-empty
`recently_played=` value stay silent), so a hand-edited or damaged file says what was ignored
instead of silently resetting settings. A settings file that exists but cannot be read falls back
to defaults with one line
on stderr naming the file; the player then refuses to save for the rest of that run, printing a
line that names the file each time, so the unread values are not overwritten with defaults. A path
that is not a regular file (a FIFO or device, say) and a file larger than 1 MiB are treated as
unreadable the same way, so a stray FIFO or device is not read; on Unix the open is nonblocking so
a FIFO cannot wait for a writer. A larger file stops at the cap plus one detection byte instead of
being loaded whole. A load that has not finished after ten seconds — a filesystem call on a
wedged mount that never returns — is abandoned and treated as unreadable the same way, so the
window still opens on defaults and the file is left for a later launch. Repair or remove that
file and restart to save settings again. A settings
file in a directory writable by group or other accounts, or one — a symlink or regular file —
owned by an account other than the one running the player, is not read at all — its values could
be another account's — so the launch uses defaults, prints one line naming the reason, and
refuses to save until that directory is owner-only, any file or link another account owns is
removed, and the player restarted. A bare `NOSTALGIA_SETTINGS_PATH` such as
`settings.ini` is checked against the directory the player was started in the same way, so a
working directory other accounts can write is refused too. A save whose
snapshot would encode to more than that cap is refused too, printing one line naming the file, the
size the settings reached, and the 1 MiB limit, and leaving the previous file in place, so a large
note, title format, or saved list is not persisted rather than written as a file the next launch
would treat as unreadable; shorten it and the next save goes through. Each save
replaces the file atomically; a symlinked settings file in a private directory stays a link, with the write going to
the file it points at, which is republished owner-only (any group or world access cleared).
A save whose existing settings directory is writable by group or other accounts is refused,
printing one line naming the directory, the reason, and the `chmod 700` recovery, because
another account with those rights could plant a `settings.ini` symlink and redirect the
token there; make that directory owner-only and restart to save settings again. A
settings-file symlink owned by an account other than the one running the player is refused
the same way, with a line naming the link and the remove-and-restart recovery, so a link
planted before the directory was tightened cannot redirect a later save.
A save that cannot create its settings directory
or replace the file prints one line naming the path, the error, what is lost (settings return to
their defaults at the next launch, or the changes since the last saved file are), and how to
recover: make that path writable, or point `NOSTALGIA_SETTINGS_PATH` at a writable file path. The always-on-top choice
(the LCD strip's `A` or the `A` key) applies to the main window, the playlist editor, and the
visualization window and is remembered for the next launch: a saved-on launch pins the main window
once boot resolves its id and pins the playlist editor and visualization windows as their opens
confirm, and a playlist editor or visualization window opened later is pinned as it opens. The shade mode (the title bar's shade
button, a double-click on the bar or the rolled-up strip, or Ctrl+W) is remembered too: a
saved-shaded launch opens rolled up and the same controls unroll it to the size the window opened
at. The library reopens on its saved top-level list, and a list showing when sign-in completes is
refetched from the signed-in library; a showing child level or search is returned to Artists
instead, because its rows came from the account that was replaced. `nostalgia --version` (or `-V`) prints the version, `nostalgia --help` (or `-h`) prints the
flags and environment variables, `nostalgia --settings-path` prints the resolved settings
file location — or the disabled-persistence report's line when none resolves — and
`nostalgia --print-eq-presets` prints every equalizer preset name the player would accept,
the built-ins in their list order and then the saved customs in stored order, one per line,
and `nostalgia --print-views` prints every word `--view` accepts — the eight root list
names, one per line in their list order — `nostalgia --print-sort-fields` prints the words
`--sort`/`--sort-desc` accept, one per line in the order the sort commands list them, and
`nostalgia --print-visualizers` prints the three mode words `--visualizer` accepts —
`spectrum`, `scope`, `off` — one per line, each exiting without opening the window; any other argument
prints an error and exits with status 2, and a mistyped long flag, or a `--view`,
`--sort`/`--sort-desc`, or `--visualizer` value, within two character edits of an accepted one
also names the accepted word it probably meant; a `--set-output-device` name that no enumerated
output device carries exactly is refused before the socket is resolved with a two-line error
naming the typed name — and the nearest device name when one is a near miss — exiting with status
2.

`nostalgia --print-lists` prints every saved playlist's name — one per line on stdout, in stored
order — and exits with status 0 without opening the window, signing in, or contacting a running
player. It reads the resolved settings file directly, so when no path resolves or the settings
hold no saved lists it prints nothing; a malformed or unreadable settings file still prints the
loader's own stderr report it prints at launch, and the command still exits with status 0.

`nostalgia --print-bookmarks` prints every saved stream bookmark URL — one per line on stdout, in
saved order, oldest first, including URLs never played — and exits with status 0 without opening
the window, signing in, or contacting a running player. It reads the resolved settings file
directly, so when no path resolves or no bookmarks are saved it prints nothing; a malformed or
unreadable settings file still prints the loader's own stderr report it prints at launch, and the
command still exits with status 0.

`nostalgia --print-recently-played` prints every saved Recently Played song id — one per line on
stdout, in stored order (newest first, the order the signed-out Recently Played view shows) — and
exits with status 0 without opening the window, signing in, or contacting a running player. It
reads the resolved settings file directly, so when no path resolves, the file carries no
`recently_played=` line, or the line is empty or holds all-empty tokens the flag prints nothing; a
malformed or unreadable settings file still prints the loader's own stderr report it prints at
launch, and the command still exits with status 0. This is distinct from the `recently-played`
word `--view` accepts and that `--print-views` prints — a vocabulary word for a browse view, not
this saved list. The loader keeps the surviving ids verbatim — capped at the newest 512 — so a
hand-edited control character in a saved id is printed debug-escaped rather than raw.

`nostalgia --print-notes` prints every saved per-song note — one line on stdout as
`<song-id>: <note>`, in song-id order (the loaded map's order) — and exits with status 0 without
opening the window, signing in, or contacting a running player. It reads the resolved settings
file directly, so when no path resolves or no notes are saved it prints nothing; a malformed or
unreadable settings file still prints the loader's own stderr report it prints at launch, and the
command still exits with status 0.

`nostalgia --print-list-remotes` prints every saved list's Apple Music remote playlist id — the
`user_playlist_remote=<name>:<id>` lines a signed-in save created — one line on stdout as
`<name>: <id>`, in name order (the loaded map's order) — and exits with status 0 without opening
the window, signing in, or contacting a running player. It reads the resolved settings file
directly, so when no path resolves or no saved list carries a remote it prints nothing; it is
distinct from `--print-lists`, which prints the saved list names, and from the signed-in save
flow that creates the remotes — the flag only reads what the file stores. The loader refuses a
blank, colon-less, or control-character-bearing name or id and skips a remote line whose name
names no saved list, each with the loader's own stderr report, so a printed line holds only
usable ids; a malformed or unreadable settings file still prints that report, and the command
still exits with status 0.

`nostalgia --print-resume-positions` prints every saved resume position — the `resume-<song-id>=
<seconds>` lines playback writes — one line on stdout as `<song-id>: <seconds>`, in song-id order
(the loaded map's order), the seconds the stored whole number — and exits with status 0 without
opening the window, signing in, or contacting a running player. It reads the resolved settings
file directly, so when no path resolves or no position is saved it prints nothing; a malformed
seconds value prints no line and the loader's own report stands, and a malformed or unreadable
settings file still prints that report while the command still exits with status 0. The loader
keeps the song id verbatim, so a hand-edited control character in a saved id is printed
debug-escaped rather than raw.

`nostalgia --print-keys` prints every saved keyboard override — one line on stdout as
`<action> <keysym>`, or `<action> unbound` for an override saved with an empty value — in
action-name order, the keysym in the canonical form the settings file stores (modifiers as
`ctrl+`, `shift+`, `alt+`, `logo+`, then the lowercase key), and exits with status 0 without
opening the window, signing in, or contacting a running player. The default bindings are never
listed. It reads the resolved settings file directly, so when no path resolves or no overrides
are saved it prints nothing; a malformed or unreadable settings file still prints the loader's
own stderr report it prints at launch, and the command still exits with status 0.

`nostalgia --print-actions` prints every action name `--set-key` accepts — the keymap's
configurable action table, one name per line in table order — and exits with status 0 without
reading anything: the vocabulary is a compile-time constant, so the flag reads no settings
file, opens no window, signs in nowhere, contacts no socket, and writes nothing. Saved
overrides stay `--print-keys`'s output and the default bindings stay in this reference, so
the two flags stay orthogonal.

`nostalgia --print-title-format` prints the saved track-name format — the same string the
Preferences title-format box shows and `--set-title-format` stores — on one line on stdout, and
`nostalgia --print-skin` prints the saved `.wsz` skin pack path — the path `--set-skin` stores —
the same way; each exits with status 0 without opening the window, signing in, or contacting a
running player. Each reads the resolved settings file directly, so when no path resolves, the
file carries no `title_format=`/`skin=` line, or the value is empty the flag prints nothing; a
malformed or unreadable settings file still prints the loader's own stderr report it prints at
launch, and the command still exits with status 0. The loader refuses a control-character
`title_format=` line at load, and keeps a `skin=` line's text verbatim, so a hand-edited control
character in a saved skin path is printed debug-escaped rather than raw.

`nostalgia --print-current-track` prints the saved last-played track id — the `current_track=` line
every save writes and the next launch resumes from — on one line on stdout, and exits with status 0
without opening the window, signing in, or contacting a running player. It reads the resolved
settings file directly, so when no path resolves, the file carries no `current_track=` line, or the
value is empty the flag prints nothing; a malformed or unreadable settings file still prints the
loader's own stderr report it prints at launch, and the command still exits with status 0. This is
distinct from `--now-playing`, which needs a running player and answers from its state. The loader
keeps a `current_track=` line's text verbatim, so a hand-edited control character in a saved id is
printed debug-escaped rather than raw.

`nostalgia --print-last-play-url` prints the saved last-played stream URL — the `last_play_url=`
line a successful `--play-url <url>` play records — on one line on stdout, and exits with status 0
without opening the window, signing in, or contacting a running player. It reads the resolved
settings file directly, so when no path resolves, the file carries no `last_play_url=` line, or the
value is empty the flag prints nothing; a malformed or unreadable settings file still prints the
loader's own stderr report it prints at launch, and the command still exits with status 0. This is
distinct from `--play-url <url>`, which plays a URL and records it, and from `--now-playing`, which
needs a running player and answers from its state. The loader keeps a `last_play_url=` line's text
verbatim, so a hand-edited control character in a saved URL is printed debug-escaped rather than raw.

`nostalgia --print-eq` prints the saved equalizer state — exactly fourteen lines on stdout, in
this order: `eq on` or `eq off`, `auto on` or `auto off`, `preset <name>` or `preset none`,
`preamp <g> dB`, then the ten `band <n> <g> dB` lines — and exits with status 0 without opening
the window, signing in, or contacting a running player. The bands are numbered 1–10, matching
`--eq-band <1-10>` and the GUI, so band *n* shows the settings file's `eq_band_{n-1}` gain; each
gain uses the number format the settings file stores, so the printed values round-trip with the
file text. `preset none` when no built-in preset name is saved — a saved custom curve's gains
still show on the bands. When no settings file resolves, or the eq keys are missing or malformed,
the command prints the default state the next launch resumes with: `eq off`, `auto off`,
`preset none`, `preamp 0 dB`, and every band `0 dB`.

`nostalgia --print-list <name>` prints one saved list's song ids — one per line on stdout, in
stored order — and exits with status 0 without opening the window, signing in, or contacting a
running player. The name matches a saved list ignoring ASCII case, first match wins, the rule the
player's own saved-list lookup applies. The settings file is the only authority on list names for
a local diagnostic, so a name no saved list carries refuses with the shared two-line error —
`nostalgia: --print-list takes a saved list name, not "<name>"`, naming the nearest saved list
when one is within two character edits — and exits with status 2 with nothing on stdout; with no
settings file at all the same refusal prints with no suggestion, since no name can be confirmed.
A missing, whitespace-only, or control-character-bearing name is the shared free-text argument
error, and a second argument is an extra-argument error, each exiting with status 2.

`nostalgia --print-preset <name>` prints one saved custom preset's persisted curve — `preset <name>`
in the stored spelling — the name prints debug-escaped rather than raw, since the loader's gate
rejects only control characters and a hand-edited file can save a name carrying a Unicode format
character — `preamp <g> dB`, then the ten `band <n> <g> dB` lines numbered 1–10, every
gain in the number format the settings file stores, so the printed values round-trip with the file
text — and exits with status 0 without opening the window, signing in, or contacting a running
player. The name matches a saved custom ignoring ASCII case, first match wins, the rule the
`--delete-preset` guard applies, and the settings file is the only authority on saved custom names,
a name no saved custom carries refuses with the shared two-line error —
`nostalgia: --print-preset takes a saved preset name, not "<name>"`, naming the nearest saved
custom when one is within two character edits — and exits with status 2 with nothing on stdout;
with no settings file at all the same refusal prints with no suggestion, since no name can be
confirmed. A missing, whitespace-only, or control-character-bearing name is the shared free-text
argument error, and a second argument is an extra-argument error, each exiting with status 2.

`nostalgia --print-devices` prints the host's output device names — one per line on stdout, in
the host's enumeration order — the same names `--set-output-device` matches against and the
Preferences `Output device:` row lists — and exits with status 0 without opening the window,
signing in, or contacting a running player. It reads nothing from the settings file: it runs the
same bounded host enumeration the audio worker runs for the Preferences device row, so a host
that reports no devices prints nothing and a second argument is an extra-argument error exiting
with status 2. An enumeration that fails — a platform error, a missed bound, the stalled-helper
cap, a refused helper — reports the enumeration's error on stderr and exits with status 1 with
nothing on stdout.

`nostalgia --print-fade-out` prints the saved fade-out length — the whole number of seconds the
Shift+V fade-out takes, the same value the Preferences fade-out box shows and `--fade-out` stores,
one line on stdout — and exits with status 0 without opening the window, signing in, contacting a
running player, or writing the settings file. It reads the resolved settings file directly through
the same read-only load `--print-lists` uses, so when no path resolves, the file carries no
`fade_out_secs=` line, or the line is unusable — a whole number outside 1–10 or not a number — it
prints the default the next launch resumes with, `2`; a malformed line carries only the loader's
own stderr report. A second argument is an extra-argument error exiting with status 2.

`nostalgia --print-output-device` prints the saved output device name — the device
`--set-output-device` picked and the Preferences `Output device:` row lists — one line on stdout —
and exits with status 0 without opening the window, signing in, contacting a running player, or
writing the settings file. It reads the resolved settings file directly through the same read-only
load `--print-lists` uses, so when no path resolves or the file carries no `audio_device=` line, or
an empty one, it prints nothing; a saved name carrying a control character — reachable only by
hand-editing the file, since the loader keeps the line's text verbatim — prints debug-escaped, the
escape the `--print-lists` and `--print-devices` renderers apply. A second argument is an
extra-argument error exiting with status 2.

`nostalgia --print-volume` prints the saved volume — the 0–100 level `--volume` sets, one line on
stdout — and exits with status 0 without opening the window, signing in, contacting a running
player, or writing the settings file. It reads the resolved settings file directly through the same
read-only load `--print-lists` uses and prints the level in the same 0–100 vocabulary the
`--volume` setter accepts, so the level `--volume 73` stored prints back as `73`. When a file
loads the flag always prints a number: the file's `volume=` line holds the fraction, and a missing
or unusable line — a non-number or `NaN` — falls back to the default half volume, printing `50`,
the level the next launch restores, with only the loader's own stderr report for the malformed
line. With no settings file at all it prints nothing, the family's empty case. A hand-edited
out-of-range line prints the level the player would actually hold at restore, since the renderer
clamps through the same `clamp_volume` the state setter applies. A second argument is an
extra-argument error exiting with status 2.

`nostalgia --print-balance` prints the saved stereo balance — the 0–100 level `--balance` sets,
`50` at center, one line on stdout — and exits with status 0 without opening the window, signing
in, contacting a running player, or writing the settings file. It reads the resolved settings file
directly through the same read-only load `--print-lists` uses and prints the level in the same
0–100 vocabulary the `--balance` setter accepts, so a level set by `--balance <n>` prints back as
`n`. When a file loads the flag always prints a number: a missing or unusable `balance=` line
falls back to the default centered balance, printing `50`. With no settings file at all it prints
nothing, the family's empty case; a hand-edited out-of-range line clamps inside the vocabulary the
same way the volume flag does. A second argument is an extra-argument error exiting with status 2.

`nostalgia --print-repeat` prints the saved repeat toggle — the state the `--repeat` setter flips
and the transport's Repeat button shows — as `repeat on` or `repeat off` on one line on stdout —
and exits with status 0 without opening the window, signing in, contacting a running player, or
writing the settings file. It reads the resolved settings file directly through the same read-only
load `--print-lists` uses, so when no path resolves, the file carries no `repeat=` line, or the
line is unusable — not a Rust boolean — it prints `off`, the default the next launch resumes
with, with only the loader's own stderr report for the malformed line. A second argument is an
extra-argument error exiting with status 2.

`nostalgia --print-signed-in` prints whether a MusicKit sign-in is saved — `signed in` or
`not signed in` on one line on stdout — and exits with status 0 without opening the window,
signing in, contacting a running player, or writing the settings file. It reads the resolved
settings file directly through the same read-only load `--print-lists` uses, and the saved
token is seen only as a presence check: the only two outputs are those fixed lines, and the
token itself is never printed, in whole or in part. When no path resolves, the file carries no
`music_kit_user_token=` line, or the line's value is empty, it prints `not signed in`, the
default the next launch resumes with. A second argument is an extra-argument error exiting
with status 2.

`nostalgia --print-shuffle` prints the saved shuffle toggle — the state the `--shuffle` setter
flips and the transport's Shuffle button shows — as `shuffle on` or `shuffle off` on one line on
stdout — and exits with status 0 without opening the window, signing in, contacting a running
player, or writing the settings file. It reads the resolved settings file directly through the
same read-only load `--print-lists` uses, so when no path resolves or the file carries no
`shuffle=` line, or an unusable one, it prints `off`, the default the next launch resumes with.
A second argument is an extra-argument error exiting with status 2.

`nostalgia --print-always-on-top` prints the saved always-on-top toggle — the state the
`--always-on-top` setter flips — as `always on top on` or `always on top off` on one line on
stdout — and exits with status 0 without opening the window, signing in, contacting a running
player, or writing the settings file. It reads the resolved settings file directly through the
same read-only load `--print-lists` uses, so when no path resolves, the file carries no
`always_on_top=` line, or an unusable one — not a Rust boolean — it prints `always on top off`,
the default the next launch resumes with, with only the loader's own stderr report for the
malformed line. A second argument is an extra-argument error exiting with status 2.

`nostalgia --print-manual-advance` prints the saved Manual playlist advance flag — the state the
OPTIONS menu's `Manual playlist advance: On/Off` row and `--manual-advance` toggle — as
`manual advance on` or `manual advance off` on one line, and exits with status 0 without opening
the window, signing in, contacting a running player, or writing the settings file. It reads the
resolved settings file directly through the same read-only load `--print-lists` uses. The file
stores the flag as `manual_advance=true` or `manual_advance=false`; the flag prints the `on`/`off`
words, the same vocabulary `--print-eq` uses. When no path resolves, the file carries no
`manual_advance=` line, or the line is unusable — anything but `true` or `false` — it prints
`manual advance off`, the default the next launch restores, with only the loader's own stderr
report for the malformed line; unlike the volume and balance flags, which print nothing with no
settings file, this flag always prints a state — the `--print-eq` shape — because the flag is a
boolean the boot restore always applies. A second argument is an extra-argument error exiting with
status 2.

`nostalgia --print-visualization-window` prints the saved visualization-window open flag — the state the
`--visualization-window` wire command flips — as `visualization window on` or `visualization window off` on one line, and
exits with status 0 without opening the window, signing in, contacting a running player, or writing the settings file. It
reads the resolved settings file directly through the same read-only load `--print-lists` uses. The file stores the flag
as `visualization_window_visible=true` or `visualization_window_visible=false`; the flag prints the `on`/`off` words, the
same vocabulary `--print-eq` uses. When no path resolves, the file carries no `visualization_window_visible=` line, or the
line is unusable — anything but `true` or `false` — it prints `visualization window off`, the default the next launch
resumes with, with only the loader's own stderr report for the malformed line; unlike the volume and balance flags, which
print nothing with no settings file, this flag always prints a state — the `--print-eq` shape — because the player's boot
restore reopens the visualization window from the saved flag. A second argument is an extra-argument error exiting with
status 2.

`nostalgia --print-autoscroll` prints the saved autoscroll choice — whether the Now Playing title
autoscrolls — as `autoscroll on` or `autoscroll off`, one line on stdout — and exits with status 0
without opening the window, signing in, contacting a running player, or writing the settings file.
It reads the resolved settings file directly through the same read-only load `--print-lists` uses.
The flag defaults to on, so when no path resolves, the file carries no `autoscroll=` line, or the
line is unusable, it prints `autoscroll on` — the default the next launch resumes with — with only
the loader's own stderr report for a malformed line. A second argument is an extra-argument error
exiting with status 2.

`nostalgia --print-time-display` prints the saved time-display mode — the state the `--time-display`
wire command toggles, that the OPTIONS menu's `Time: Remaining/Elapsed` row shows, and that the
Now Playing readout follows — as `time display remaining` or `time display elapsed` on one line, and
exits with status 0 without opening the window, signing in, contacting a running player, or writing
the settings file. It reads the resolved settings file directly through the same read-only load
`--print-lists` uses. The file stores the mode as `time_display=remaining` or
`time_display=elapsed`; the flag prints the file's own words, so a saved mode prints back with the
same word the file carries. When no path resolves, the file carries no `time_display=` line, or the
line is unusable — anything but `remaining` or `elapsed` — it prints `time display elapsed`, the
default the next launch resumes with, with only the loader's own stderr report for the malformed
line; unlike the volume and balance flags, which print nothing with no settings file, this flag
always prints a state — the `--print-eq` shape — because the mode is a boolean the boot restore
always applies. A second argument is an extra-argument error exiting with status 2.

`nostalgia --print-shade` prints the saved window-shade flag — the state the `--shade`/`--unshade`
remote commands toggle and the main window's roll-up shows — as `shade on` or `shade off` on one
line on stdout, and exits with status 0 without opening the window, signing in, contacting a
running player, or writing the settings file. It reads the resolved settings file directly through
the same read-only load `--print-lists` uses. The file stores the flag as `shade=true` or
`shade=false`; the flag prints the `on`/`off` words, the same vocabulary `--print-eq` uses. When
no path resolves, the file carries no `shade=` line, or the line is unusable — anything but `true`
or `false` — it prints `shade off`, the default the next launch restores, with only the loader's
own stderr report for the malformed line; like the manual-advance flag, it always prints a state —
the `--print-eq` shape — because the flag is a boolean the boot restore always applies. A second
argument is an extra-argument error exiting with status 2.

`nostalgia --print-playlist-window` prints the saved playlist editor window open state — the state
the `--playlist-window` wire command toggles — as `playlist window on` or `playlist window off` on
one line, and exits with status 0 without opening the window, signing in, contacting a running
player, or writing the settings file. It reads the resolved settings file directly through the
same read-only load `--print-lists` uses. The file stores the flag as
`playlist_window_visible=true` or `playlist_window_visible=false`; the flag prints the `on`/`off`
words, the same vocabulary `--print-eq` uses. When no path resolves, the file carries no
`playlist_window_visible=` line, or the line is unusable — anything but `true` or `false` — it
prints `playlist window off`, the default the next launch restores, with only the loader's own
stderr report for the malformed line; unlike the volume and balance flags, which print nothing
with no settings file, this flag always prints a state — the `--print-eq` shape — because the
flag is a boolean the boot restore always applies. A second argument is an extra-argument error
exiting with status 2.

`nostalgia --print-playlist-window-shade` prints the saved playlist-window shade flag — the state
the `--playlist-window-shade`/`--playlist-window-unshade` remote commands toggle and the playlist
editor window's roll-up shows — as `playlist window shade on` or `playlist window shade off` on one
line on stdout, and exits with status 0 without opening the window, signing in, contacting a
running player, or writing the settings file. It reads the resolved settings file directly through
the same read-only load `--print-lists` uses. The file stores the flag as
`playlist_window_shaded=true` or `playlist_window_shaded=false`; the flag prints the `on`/`off`
words, the same vocabulary `--print-eq` uses. When no path resolves, the file carries no
`playlist_window_shaded=` line, or the line is unusable — anything but `true` or `false` — it
prints `playlist window shade off`, the default the next launch restores, with only the loader's
own stderr report for the malformed line; like the manual-advance and shade flags, it always
prints a state — the `--print-eq` shape — because the flag is a boolean the boot restore always
applies. A second argument is an extra-argument error exiting with status 2.

`nostalgia --print-window-position` prints the saved main-window position — the `x,y` pair the
player records when the window moves and the next launch reopens the window at — on one line on
stdout, in the spelling the settings file's `window_position=` line carries, and exits with status
0 without opening the window, signing in, contacting a running player, or writing the settings
file. It reads the resolved settings file directly through the same read-only load `--print-lists`
uses. The loader assigns the pair only when both halves parse as finite numbers — negative
coordinates are valid, a monitor left of or above the primary has them — so when no path resolves,
the file carries no `window_position=` line, or the line is unusable, the flag prints nothing,
the empty case `--print-title-format` uses rather than a refusal; a malformed line still prints
the loader's own stderr report it prints at launch, and the command still exits with status 0. A
second argument is an extra-argument error exiting with status 2.

`nostalgia --print-playlist-window-position` prints the saved playlist-window position — the
`x,y` pair the playlist editor window records when it moves and the next launch's
`restore_playlist_window` reopens it at — on one line on stdout, in the spelling the settings
file's `playlist_window_position=` line carries, and exits with status 0 without opening the
window, signing in, contacting a running player, or writing the settings file. It reads the
resolved settings file directly through the same read-only load `--print-lists` uses, and the
same loader rules apply: the pair is assigned only when both halves parse as finite numbers, so
when no path resolves, the file carries no `playlist_window_position=` line, or the line is
unusable, the flag prints nothing; a malformed line still prints the loader's own stderr report,
and the command still exits with status 0. A second argument is an extra-argument error exiting
with status 2.

`nostalgia --print-playlist-window-size` prints the saved playlist-window size — the `width,height`
pair the playlist editor window resumes at — on one line on stdout, and exits with status 0 without
opening the window, signing in, contacting a running player, or writing the settings file. It reads
the resolved settings file directly through the same read-only load `--print-lists` uses. The file
stores the pair as `playlist_window_size=900,500`; the flag prints the pair back in the same
vocabulary. When no path resolves, the file carries no `playlist_window_size=` line, or the line is
unusable — a half that is zero, negative, non-finite, or larger than a window system can open — it
prints nothing, the family's empty case rather than a refusal, with only the loader's own stderr
report for the malformed line and the field left unset. A second argument is an extra-argument
error exiting with status 2.

`nostalgia --print-visualization-window-size` prints the saved visualization-window size — the
`width,height` pair the visualization window resumes at — on one line on stdout, and exits with
status 0 without opening the window, signing in, contacting a running player, or writing the
settings file. It reads the resolved settings file directly through the same read-only load
`--print-lists` uses. The file stores the pair as `visualization_window_size=640,480`; the flag
prints the pair back in the same vocabulary. When no path resolves, the file carries no
`visualization_window_size=` line, or the line is unusable — a half that is zero, negative,
non-finite, or larger than a window system can open — it prints nothing, the family's empty case
rather than a refusal, with only the loader's own stderr report for the malformed line and the
field left unset. A second argument is an extra-argument error exiting with status 2.

`nostalgia --print-visualization-window-position` prints the saved
visualization-window position — the `visualization_window_position=` pair the
boot's launch restore hands the visualization window — as `x,y` on one line on
stdout, and exits with status 0 without opening the window, signing in,
contacting a running player, or writing the settings file. It reads the
resolved settings file directly, so when no path resolves, the file carries no
`visualization_window_position=` line, or the line is malformed — anything but
a finite `x,y` pair — the flag prints nothing; a malformed or unreadable
settings file still prints the loader's own stderr report it prints at launch,
and the command still exits with status 0. The printed pair uses the number
format the settings file stores, so it round-trips with the file text. A
second argument is an extra-argument error exiting with status 2.

`nostalgia --print-eq-panel` prints the saved equalizer-panel visibility — the state the `EQ` button
beside the balance slider, the `E` and Alt+G keys, and the `--equalizer` wire command toggle — as
`eq panel on` or `eq panel off` on one line, and exits with status 0 without opening the window,
signing in, contacting a running player, or writing the settings file. It reads the resolved
settings file directly through the same read-only load `--print-lists` uses. The file stores the
flag as `eq_panel_visible=true` or `eq_panel_visible=false`; the flag prints the `on`/`off` words,
the same vocabulary `--print-eq` uses. The field defaults to true, so when no path resolves, the
file carries no `eq_panel_visible=` line, or the line is unusable — anything but `true` or
`false` — it prints `eq panel on`, the default the next launch resumes with, with only the
loader's own stderr report for the malformed line. A second argument is an extra-argument error
exiting with status 2.

`nostalgia --print-library-panel` prints the saved library-panel visibility — the state the OPTIONS
menu's `Library: Shown/Hidden` row, the `L` and Shift+L keys, and the `--library` wire command
toggle — as `library panel on` or `library panel off` on one line, and exits with status 0 without
opening the window, signing in, contacting a running player, or writing the settings file. It
reads the resolved settings file directly through the same read-only load `--print-lists` uses.
The file stores the flag as `library_panel_visible=true` or `library_panel_visible=false`; the
flag prints the `on`/`off` words, the same vocabulary `--print-eq` uses. The field defaults to
true, so when no path resolves, the file carries no `library_panel_visible=` line, or the line is
unusable — anything but `true` or `false` — it prints `library panel on`, the default the next
launch resumes with, with only the loader's own stderr report for the malformed line. A second
argument is an extra-argument error exiting with status 2.

`nostalgia --print-visualizer-mode` prints the saved visualizer mode — the state the `--visualizer`
wire command sets and the LCD visualizer row draws — as `visualizer <word>` on one line, and
exits with status 0 without opening the window, signing in, contacting a running player, or
writing the settings file. It reads the resolved settings file directly through the same
read-only load `--print-lists` uses. The file stores the mode as `visualizer_mode=spectrum`,
`visualizer_mode=scope`, or `visualizer_mode=off`; the flag prints the file's own word under the
`visualizer` subject, so a saved mode prints back with the same word the file carries and the
mode word is always the line's last word — unlike `--print-visualizers`, which reads no file and
prints the three words `--visualizer` accepts. The legacy `visualizer_visible=true`/`false` line
maps to `spectrum`/`off` at load, so the flag reports what the file actually holds after the
mapping. When no path resolves, the file carries no `visualizer_mode=` line, or the line is
unusable — anything but `spectrum`, `scope`, or `off` — it prints `visualizer spectrum`, the
default the next launch resumes with, with only the loader's own stderr report for the malformed
line; unlike the volume and balance flags, which print nothing with no settings file, this flag
always prints a state — the `--print-eq` shape — because the mode is a value the boot restore
always applies. A second argument is an extra-argument error exiting with status 2.

`nostalgia --print-library-view` prints the saved library view — the top-level browse list the
library reopens on at the next launch, Artists itself plus the lists the Artists view links to — as
`library view <word>` on one line, and exits with status 0 without opening the window, signing in,
contacting a running player, or writing the settings file. It reads the resolved settings file
directly through the same read-only load `--print-lists` uses. The file stores the view as its own
word — `library_view=artists`, `all_songs`, `all_albums`, `recently_added`, `recently_played`,
`playlists`, `genres`, `years`, or `composers` — and the flag prints the file's own word, so a
saved view prints back with the word the file carries; it prints which view the file holds, not
the vocabulary `--print-views` prints. The field defaults to `artists`, so when no path resolves,
the file carries no `library_view=` line, or the line is unusable — anything but one of those
words — it prints `library view artists`, the default the next launch resumes with, with only the
loader's own stderr report for the malformed line. A second argument is an extra-argument error
exiting with status 2.

## Remote control

A running player listens on a local socket at `$XDG_RUNTIME_DIR/nostalgia.sock`; when that
variable is unset or relative, the socket sits beside the settings file instead, and when neither
resolves remote control is off for that run (one stderr line says so). Remote control also stays
off when the socket's directory is writable by group or other accounts, since another account
could replace the socket; it also stays off when that directory is searchable by group or other
accounts, because `bind` creates the socket with the umask's mode before it is made owner-only, so
another account could connect during that window and keep the connection. One stderr line names
the condition. Only your user can connect
to it. A second invocation applies the same directory rule before it connects and refuses a socket
path whose directory is another account's or writable or searchable by group or other accounts, or
whose socket file is a symlink or another account's, with one line naming the path and the
condition; that keeps a client started with a different `XDG_RUNTIME_DIR` from handing its command
to, and believing a reply from, a socket another account bound at the same path. A second
invocation that cannot resolve a socket path at all reports that no player is
reachable and names the variables to set instead of claiming no player is running — the player may
be running with an environment this shell does not share — and exits with status 1.

A second invocation drives the running player: `nostalgia --play`, `--pause`, `--stop`,
`--fade-stop`, `--next`, `--prev`, `--next-album`, `--prev-album`, `--first-track`,
`--last-track`, `--back-10`, `--forward-10`, `--back`, `--reload-library`, `--clear-cache`, `--now-playing`,
`--shade`, `--unshade`,
`--playlist-window`, `--playlist-window-shade`, `--playlist-window-unshade`,
`--visualization-window`, `--visualization-fullscreen`, `--visualization-windowed`, `--equalizer`, `--library`, `--eq-processing`,
`--eq-auto`, `--eq-bands <db>`, `--eq-preset <name>`, `--rename-preset <name>`, `--delete-preset <name>`,
`--eq-preamp <-12..12>`, `--eq-band <1-10> <db>`, `--options`, `--sort-menu`, `--sort <field>`, `--sort-desc <field>`, `--save-list`, `--save-list-as <name>`, `--save-preset`, `--save-preset-as <name>`, `--file-info`, `--set-note <text>`, `--clear-note`, `--set-title-format <format>`, `--clear-title-format`, `--set-output-device <name>`, `--clear-output-device`, `--set-skin <path>`, `--clear-skin`,
`--remove-selected`, `--play-album`, `--play-artist`, `--play-group`, `--play-next`, `--remove-all`, `--remove-duplicates`, `--crop`, `--reverse-browse`, `--randomize-browse`, `--move-row-up`,
`--move-row-down`, `--move-row-to-top`, `--move-row-to-bottom`, `--move-list-up`,
`--move-list-down`, `--move-list-to-top`, `--move-list-to-bottom`, `--delete-list`,
`--move-selection-up`,
`--move-selection-down`, `--select-row <row>`, `--open-selected`,
`--open-browse-context`, `--dismiss`, `--scroll-top`, `--scroll-bottom`, `--scroll-page-up`,
`--scroll-page-down`, `--view <name>`, `--preferences`, `--sign-out`,
`--jump-time`, `--jump-file`, `--about`, `--bookmarks`, `--clear-bookmarks`, `--reset-keys`, `--set-key <action>=<keysym>`, `--delete-bookmark <url>`, `--repeat`,
`--shuffle`, `--always-on-top`, `--time-display`, `--autoscroll`, `--stop-after-current`,
`--manual-advance`, `--volume <0-100>`, `--volume-up`, `--volume-down`,
`--balance <0-100>`, `--balance-left`, `--balance-right`,
`--seek <seconds>`, `--seek-back`, `--seek-forward`, `--fade-out <seconds>`,
`--visualizer <spectrum|scope|off>`, `--play-url <url>`, `--bookmark <url>`, `--open-list <name>`,
`--play-list <name>`, `--export-list <path>`, `--import-list <path>`,
`--add-to-list <name>`, `--add-current-to-list <name>`, `--add-all-to-list <name>`, `--add-album-to-list <name>`,
`--add-artist-to-list <name>`, `--add-list-to-list <name>`, `--add-group-to-list <name>`, `--rename-list <name>`, `--search <query>`,
`--catalog-search <query>`, and `--clear-search` each
send one command and exit with status 0. `--quit` also takes no argument: it exits the
running player through the title bar's `✕` close path, after the player's `ok quit` reply
is written, so a script that started a player can stop it without a PID. `--now-playing` is the
one read-only query: it prints the current track and transport state as one line on stdout and
exits 0 — `playing`, `paused`, or `stopped`, then the Now Playing bar's label for the track (the
row number and a saved `title_format` included) and the bar's elapsed-over-total time readout
under its existing `--:--` rule, or `nostalgia: nothing playing` when no track is current. A
title's control characters and Unicode format characters print debug-escaped, so a crafted track
cannot drive the terminal, while ordinary printable text prints as-is. Two runtime-only armed
states settings does not persist append suffixes to the track line in a fixed order: ` | stop
after current` while the one-shot Stop-after-current arm is set — the flag the OPTIONS menu's
`Stop after current: On/Off` row toggles — and ` | next: <artist - title>` while a Play-next row
is queued and still live, the queued row's artist-and-title rendering debug-escaped like the
label. A queue the showing song list no longer answers — a view, list revision, or row change —
appends nothing, exactly like the row's `Next` marker, and the `nostalgia: nothing playing` line
never carries a suffix. The query changes nothing:
playback, selection, panels, and settings stay identical, and a query that arrives while the UI
is not accepting commands reports the same refusal line an action command does, never an
absent-player line. When no
player answers, the
command's one error line names the socket and the connection failure and exits with status 1.
When a player answers but refuses the command (or closes without a reply), the line names the
refusal instead. When the command is written but its reply cannot be read whole — a reply
deadline, a read failure, or a reply that is not UTF-8 — the line says the command was not
acknowledged and may still have been applied instead of reporting no player, because a player
that took the connection is running. A command whose wire line would exceed the remote-control
4096-byte cap is refused before it is sent, with a line naming the line's size and the cap. Every
failure exits with status 1. The commands behave
exactly like their local controls: `play` and `pause` are the transport's explicit Play and
Pause, so `play` starts the showing song list's selected or first row when nothing is current,
`prev` follows the Previous button's three-second restart rule, `next-album`/`prev-album`
step to the first song of the next/previous album in the showing list, `first-track`/`last-track`
play the first/last song of the showing list exactly like Ctrl+Z/Ctrl+B and the OPTIONS
`Start of list`/`End of list` rows, changing nothing when no song list is showing,
`back-10`/`forward-10` jump ten songs back or forward in the showing list exactly like keypad 1
and 3 and the OPTIONS `10 songs back` and `10 songs forward` rows, clamping at the list ends and
doing nothing when no song list is showing, `remove-selected`/`remove-all`/`remove-duplicates`/`crop`
remove the selected row, clear the showing shared `Songs` list, drop every later copy of a
repeated song keeping the first, or keep only the selected row at the top and selected, exactly
like Delete, Ctrl+Shift+Delete, the row context menu's `Remove duplicates`, and the row context
menu's `Crop`: one-shot and local, with no persisted setting of its own, and a no-op
with no selection, no duplicate or second row, an empty, loading, or failed list, or any other view,
`remove-selected`, `remove-duplicates`, and `crop` on a saved list's songs also shorten that list's
stored ids like the menu row (Clear leaves every saved list's ids intact), `play-album` plays the selected
row on `Albums`, `All Albums`, or `Recently Added` exactly like the context row's `Play album`,
loading that album's songs into the Songs view and starting its first one, and does nothing on every
other level, with no selected row, or on a loading or failed list, `play-artist` plays the selected
row on `Artists` exactly like the context row's `Play artist`, loading every song of that artist's
albums in album order and starting the first one, and does nothing on every other level, with no
selected row, or on a loading or failed list, `play-group` plays the selected row on `Genres`,
`Years`, or `Composers` exactly like the context row's `Play genre`, `Play year`, or `Play composer`,
loading that group's already-loaded songs into the Songs view and starting the first one, and does
nothing on every other level, with no selected row, or on a loading or failed list, `play-next` queues the selected row on `Songs`,
`All Songs`, or `Recently Played` exactly like the context menu's `Play next`, and running it again
while that row is queued clears the queue: one-shot and local, changing no selection, view, or
setting, never persisted, and a no-op with no selection, off those views, or on a loading or failed
list, `reverse-browse`/`randomize-browse` reverse or shuffle
the showing list's loaded rows exactly like Ctrl+R and Ctrl+Shift+R: one-shot and local, bumping
only that list's epoch and clearing its selection, keeping the current view, the search state, the
other lists, playback, and settings unchanged, and a no-op on a loading, failed, empty, or
single-row list (returning to a parent or reopening the list restores library order, like the
keys), `move-row-up`/`move-row-down`/`move-row-to-top`/`move-row-to-bottom` move the showing
list's selected row one place or to the first or last row exactly like Alt+Up, Alt+Down,
Alt+Shift+Up, and Alt+Shift+Down: keeping the moved row selected and revealed, reordering only
that list's loaded rows, and leaving the current view, the search state, the other lists, and
playback unchanged; a move in a saved list's songs shown in stored order also rewrites that
list's stored order and, when mirrored, replaces its Apple Music copy, exactly as the row-move
rules above describe, and a no-op without a selection, at the edge the
move would pass, or on a loading or failed list, `move-list-up`/`move-list-down` swap the selected
saved list with its stored neighbour exactly like the Playlists context menu's `Move list up` and
`Move list down` rows, and `move-list-to-top`/`move-list-to-bottom` move it to the first or last
stored position, shift the lists they pass, and keep it selected like the menu's matching rows:
one-shot and local, keeping the moved list selected at its new row and persisting the new
`user_playlist=` order, and a no-op off the Playlists view, on a library playlist row, already at
the requested edge, with a lone saved list, or when the Playlists rows are not in stored order
(though a to-top move from index 1 and a to-bottom move from the next-to-last position still
change the order, because only a one-place move already reaches those edges), `delete-list` removes the selected saved list and its Playlists
row exactly like the context menu's `Delete list`: one-shot and local, persisting the shortened
`user_playlist=` lines and dropping the deleted list's recorded remote id, touching no Apple
Music playlist, and a no-op off the Playlists view, on a library playlist row, with no
selection, and on a stale sentinel whose saved list is gone, `rename-list` renames the selected saved
list directly to its trimmed argument exactly like the context menu's `Rename list` row, but without
opening or prefilling the naming panel: the list keeps its song ids and stored position, its
Playlists row and recorded remote id take the new name, a casing-only rename is accepted, and a
name another saved list carries, a colon-bearing or blank name, another view, no selection, a
library playlist row, and a stale sentinel all change nothing without drawing a note. Signed in
with a mirrored list it also renames the Apple Music copy through the same `rename_remote` path
the panel uses; signed out or unmirrored it renames only locally. It opens no panel and schedules
no fetch, `move-selection-up`/`move-selection-down` step the
showing list's selection bar one row up or down exactly like Ctrl+Up and Ctrl+Down: one-shot and
local, keeping the rows and epoch as they were, revealing the landed row only as far as needed,
and leaving the current view, the search state, the other lists, playback, and settings unchanged,
and a no-op without a selection, at the edge the step would pass, or on a loading or failed list,
`select-row <row>` selects the showing list's `<row>`th row, counting from 1 like the row numbers
the lists draw, without opening it: the blue selection bar lands on that row, revealed only as far
as needed when it is off screen, and the current view, the rows and their order, the search state,
the other lists, playback, and settings stay as they were; selecting the already-selected row
leaves it selected and opens nothing, unlike a second press, and a row number past the list, an
empty list, or a loading or failed list changes nothing, `open-selected` opens the showing list's selected
row exactly like the `Open` button, Enter, and the `open-selected` action — drilling into an
artist, album, playlist, genre, year, or composer, or playing a song — and does nothing with no
selected row, `open-browse-context` opens the context menu for that row exactly like Shift+F10 and
the `open-browse-context` action, without playing, fetching, or changing the view: it closes any
other transient panel first, restores a shaded window before the menu draws, and opens nothing
without a selected row, `scroll-top`/`scroll-bottom`/`scroll-page-up`/`scroll-page-down` scroll
the showing browse list exactly like Home, End, the `Top` button, and Page Up/Page Down: `scroll-top`
snaps to the first row, `scroll-bottom` to the last, and the page commands scroll one page in the
matching direction, changing no rows or their order, no selection, no view, no search state, no
other list, no playback, and no saved setting, and moving nothing while the window is shaded or
the library section is hidden, `view <name>` opens one of the Artists view's eight root lists
exactly like that list's button: `all-songs`, `all-albums`, `recently-added`, `recently-played`,
`playlists`, `genres`, `years`, or `composers` switches to that view, leaves an active search,
closes Jump to File, fetches the list at its top, and leaves the other lists, the browsed songs,
the current track, playback, and saved settings alone, `back` steps up one browse level exactly like the
`Back` button and Backspace — a search's results return to Artists and clear the active search,
and Artists is a no-op — and `reload-library` refetches the artists list and returns to Artists
exactly like the `Reload` button and F5, clearing the active search but keeping the typed query
and leaving the other lists and playback untouched, `clear-cache` empties the offline browse
cache beside the settings file and removes the cover-art cache file `artwork-cache.bin` with the
in-memory cover cache — the browse side the same queued clear a browser sign-in or the Preferences
`Sign out` row runs — without signing out, so a failed fetch reports the failure instead of
serving stale rows, the rows on screen stay until the next fetch replaces them, and the next File
info open fetches the cover again, `fade-stop` runs the
player's graceful stop — while a preview plays it fades the volume down over the saved fade-out
length and then stops, exactly like Shift+V, a Shift-held Stop click, and the OPTIONS
`Stop with fadeout` row, and while paused or stopped it acts as a plain Stop. It takes no value,
never changes the saved volume, and is not saved as a setting. `fade-out <seconds>` takes one
whole number from 1 to 10, saves it as the same fade-out length the Preferences `Fade out
(seconds):` box writes, and then runs the same fade: while a preview plays it steps the volume
down over that many seconds and stops, and while paused or stopped it acts as a plain Stop at
once; the saved volume, balance, and current track are left alone. `shade`/`unshade` do
nothing when the window is already in that mode, `playlist-window` and `visualization-window`
toggle their window exactly like the `PL` button and `Playlist window` row and the
`Visualization window` row — opening at the remembered position or closing the open window —
`playlist-window-shade` and `playlist-window-unshade` roll the playlist editor window up or
restore it and do nothing when it is already in that mode, like the local title bar's `□`, and
save `playlist_window_shaded` like that control; they neither open nor close the window, and with
no playlist window open they only set the remembered shade state the next `playlist-window` opens
with.
`equalizer` and `library` toggle the same docked main-window sections as the OPTIONS rows: the
equalizer section like the `EQ` button, the `E` key, and Alt+G, and the library section like its
OPTIONS row. Their visibility is saved like the local toggles, both do nothing while the window is
rolled up, and `equalizer` is the panel's shown/hidden state only: it never changes the
equalizer's on/off state, curve, or preset, nor the LCD's drawing. `eq-processing` flips the
equalizer panel's ON button state — turning the filters on or off — and saves the new value as
`eq_enabled=`; it forwards the resulting curve to the audio backend like the button does and
leaves the equalizer section's shown/hidden state and the AUTO flag, curve, and preset alone.
`eq-auto` flips the panel's AUTO button state, arming or disarming the genre-matched-preset flag,
and saves it as `eq_auto=`; it schedules no backend work and changes no gain, curve, preset, or
panel visibility. `eq-preset` applies the built-in curve or saved custom curve whose name matches
its argument after trimming, ignoring ASCII case: a built-in such as `Full Bass & Treble` or
`rock` becomes the preset field's selection and persists like a menu pick — the curve and its
name are saved, so a relaunch restores both — while a saved custom such as `My Studio` applies
that custom's preamp and bands, leaves the closed field reading `Custom`, and is
remembered only through the saved preamp and band values (the rename row still opens for it); a
name matching neither changes no curve, preset, saved preset, or setting. A client sending
`--eq-preset` refuses, before contacting the player, a name matching neither the built-in table
nor a saved custom — read from the settings file — printing `--eq-preset takes a built-in or
saved preset name, not "…"`, naming the nearest accepted name when one is a near miss, and
exiting with status 2; when no settings file is readable the name is sent as before and the
player's silent no-op stands for it. `eq-bands <db>` sets all
ten bands to that whole number of decibels from -12 through 12, exactly as a press on the
panel's `+12 DB`, `0 DB`, or `-12 DB` scale label does: the preset field reads `Custom` and a preset
selection clears, the preamp, the ON and AUTO flags, the panel's shown/hidden state, playback,
and every list stay as they are, and the curve is forwarded to the audio backend. `eq-bands 0`
flattens the bands without selecting the Flat preset or touching the preamp. `eq-preamp` sets the preamp
to one whole number of decibels from -12 to 12, and `eq-band` sets one band: its band number is
one-based, left to right, so `1` is the `60HZ` slider and `10` the `16KHZ` slider, and its gain is
also a whole number from -12 to 12. Both set exactly that gain through the same clamped setter and
backend forward the local slider uses and clear the preset field's selected preset like a hand-moved
slider; they leave the other gains, the applied custom preset, the ON/AUTO flags, the panel's
shown/hidden state, and the saved presets alone, and unlike a drag they set no drag state or LCD
readout. Unlike `eq-preset` they never change a preset name or a saved custom. `options` and `sort-menu` open the
transient OPTIONS menu and Sort panel exactly like the LCD strip's `O`, the transport row's `≡`
button, and a right-press on the player chrome for the former, and the browse button row's `Sort`
button for the latter. Both open with every other transient panel closed, restore a shaded window
first, take no value, and close on a second command; neither reorders a list or changes a saved
setting. `sort <field>` and `sort-desc <field>` reorder the showing browse list exactly as the
Sort panel's ascending or descending row for that field does — one-shot, that list's epoch
bumped, its selection cleared, and its cached titles and labels reordered with the rows — but
without opening, closing, or otherwise touching the panel, so a closed panel stays closed and an
open one stays open. `<field>` is one of `name`, `artist`, `album`, `track`, `length`, or `year`;
`name` is the panel's `Title` row on song and album lists and its `Name` row on the artist,
playlist, genre, year, and composer lists, while `artist` and `album` are song- and album-list
fields and `year` is an album-list field. A field the showing level does not offer (such as
`year` on Artists) is a no-op that exits 0. A missing or unknown field is refused before the
socket is resolved with status 2 and a message naming the six words; a near miss of one of them
also names the word it probably meant. A second value after the
field is reported as an unexpected argument after the flag; the wire lines `sort <field>` and
`sort-desc <field>` refuse a missing or unknown field in the same one-line style and change
nothing. `file-info` and `preferences`
toggle the File info and Preferences panels exactly like Alt+3, the LCD strip's `I`, and the
browse context menu's `File info` row, and Ctrl+P and the OPTIONS `Preferences...` row: `file-info`
opens for the showing song list's selected row or, without one, the current track, and does nothing
when neither resolves, while `preferences` seeds its boxes from the saved fade length, title
format, and skin path and lists the output devices. Both close any other transient panel, restore
a shaded window first, take no value, and are not saved as settings. `set-note` stores its
trimmed argument as the note of the song `file-info` would name — the showing song list's selected
row, otherwise the current track — exactly as the File info panel's `Edit note` save does: an
existing note is replaced, and no target changes nothing while still exiting 0. `clear-note`
removes that same target's note, and is a no-op with no target or no saved note; both open, close,
and edit neither note panel and leave the selection, view, playback, and every other note
untouched. `set-note` keeps a note's internal spaces and punctuation, so a note with spaces must
be one quoted argument. `set-title-format` stores its trimmed argument as the track-name format —
the same setting the Preferences `Title format:` box saves — so its internal spaces and tokens
survive, the next window title, Now Playing bar, and marquee render through it, and the settings
file's next write carries the `title_format=` line; a format carrying a control character changes
nothing, like the box's refusal. It opens no panel and leaves an open
Preferences panel's flag, box, and note alone. `clear-title-format` removes the saved format and
restores the built-in `<number><artist> - <title>` naming, again without touching the panel.
`set-output-device` stores its trimmed argument as the saved output device — the same setting
the Preferences device row saves — and asks the audio backend to switch to it, so a name with
internal spaces must be one quoted argument and the surrounding whitespace is trimmed; it works
with the Preferences panel closed, never opens or edits the panel or its device row and note,
and a name already selected changes nothing. A name no enumerated output device carries exactly —
matched case-sensitively, the player's own device-open rule, over the same bounded enumeration
the Preferences device row uses — is refused client-side before the socket is resolved: a
two-line error names the typed name and the nearest device name when one is a near miss, and the
client exits with status 2; when the host's enumeration fails or returns no names the command is
sent as before. `clear-output-device` removes the saved device and
selects the host default, again without touching the panel.
`set-skin` reads and decodes the `.wsz` pack named by its trimmed argument before it contacts the
player, so a missing, unreadable, or malformed pack is refused with status 2 instead of being
saved and failing at the next launch. An accepted set stores the pack's canonical absolute path —
a relative path typed from another directory still names the same file at launch — and the next
launch installs its palette; the running window keeps the palette it already has. It never opens
or edits the Preferences panel or its skin row and note. `clear-skin` drops the saved pack and
returns to the base palette at the next launch, again without touching the panel.
`sign-out` performs the Preferences panel's `Sign out` row's effect without the panel: it clears
the stored session and the saved `music_kit_user_token=` line (even one this launch reused),
forgets which Apple Music playlist each saved list mirrored, empties the offline browse cache,
latches the sign-out so the save path writes no token, and switches the browse to the sample
library's artists — leaving playback, volume, the equalizer, the current preview, and any open
Preferences panel untouched. With no stored session — never signed in, or already signed out —
or with a sign-in flow pending, it changes nothing and still exits 0.
`jump-time`, `jump-file`,
`about`, and `bookmarks` open and close the same transient panels as Ctrl+J, J, the title bar's
`M` button, and the OPTIONS `Bookmarks...` row: Jump to time only while a preview with a known
length is loaded, Jump to File only while a song list is showing, and About and Bookmarks always.
Opening one closes any other transient panel and restores a shaded window first, and none of the
four changes a setting or is saved. `dismiss` closes whichever transient panel is showing —
including the browse context menu — exactly like a plain or Shift-held Escape press, and does
nothing when none is open; it never opens a panel, exits the player, or touches playback, browse
state, a saved setting, the docked equalizer and library sections, or the separate playlist and
visualization windows. `save-list` toggles the
Save list naming panel exactly like the browse row's `Save list` button, Ctrl+S, and the row
context menu — opening only while the shared `Songs`, flat `All Songs`, or flat `Recently Played`
view shows a loaded, failed-free, non-empty list and doing nothing otherwise — while `save-preset`
toggles the preset naming panel exactly
like the preset menu's `Save preset…` row and always opens. Both start with an empty name box, close
any other transient panel, restore a shaded window first, take no value, and change no setting;
neither saves anything by itself, because a name still has to be typed and submitted in the panel.
`save-preset-as <name>` saves the equalizer's live preamp and band gains under the trimmed name
exactly as the Save preset panel's `Save` does after its name box is filled, but without opening
or changing that panel: an existing saved custom matching ignoring ASCII case has only its curve
replaced in place, keeping its stored name and position, otherwise a saved custom is appended,
and the changed `eq_custom_preset=` list persists. It never applies the saved curve and changes
no live curve, ON/AUTO, applied custom, `eq_preset=`, preset-field label, playback, or other saved
preset; a built-in or colon-bearing name is a silent no-op that exits 0.
`save-list-as <name>` saves the showing song list's ids under the trimmed name exactly as the
panel's `Save` does, but without opening or changing the panel: an existing saved list whose name
matches ignoring ASCII case is replaced in place (keeping its stored name, position, and recorded
Apple Music id), otherwise the list is appended, and a signed-in player offers it to Apple Music
through the same create path while a signed-out one saves locally and sends nothing. It is a
silent no-op that exits 0 off the shared `Songs`, flat `All Songs`, or flat `Recently Played`
view, on an empty, loading, or failed list, or with a name containing `:`.
`export-list <path>` writes the showing song list's ids to the file at the trimmed path exactly as
the `Export list...` panel's `Save` does — byte for byte — but without opening or changing the
panel: a relative path resolves against the player's current directory and an existing file is
overwritten. A view whose showing list is not exportable — any other view, or an empty, loading,
or failed one — writes nothing, changes no state, and prints one line on the player's stderr
naming the showing list as not exportable, while the client still exits 0; a write failure prints
the player's existing export-failure line the same way.
`import-list <path>` reads the list file at the trimmed path and stores its ids as a saved list
named after the file's stem exactly as the `Import list...` panel's `Save` does, but without
opening or changing the panel: an existing list whose name matches ignoring ASCII case is replaced
in place keeping its stored name and position, otherwise the list pushes onto the end, and the
settings file persists the result. Import has no gate — every browse level imports — and every
refusal prints exactly one line on the player's stderr and stores nothing: an unreadable file, a
file holding no song ids, an id the settings line cannot carry, and a stem the settings line
cannot carry. Import is local-only: it issues no Apple Music request and touches no Save list
panel state, even signed in, leaving any existing remote copy alone. Both commands open no panel,
and selection, view, and playback are unchanged.
`repeat`, `shuffle`, and
`always-on-top` toggle the same flags as the `R`/`S`/`A` keys and the
`Repeat: On/Off`, `Shuffle: On/Off`, and `Always on Top: On/Off` OPTIONS rows, and the setting is
saved like the local toggles, `time-display` switches the LCD time readout between elapsed and
remaining time exactly like clicking it or pressing Ctrl+T — the compact readouts in the library
footer and shade strip follow it — and is saved as `time_display=`, `autoscroll` toggles the same
song-name scrolling flag as the OPTIONS row, stopping or resuming the marquee at the offset where
it stopped and leaving a hand drag untouched, and is saved as `autoscroll=`, and both work while
the window is rolled up, `stop-after-current` arms or disarms the one-shot Stop after current
flag exactly like Ctrl+V and its OPTIONS row (the one-shot is not saved), `manual-advance` toggles
the OPTIONS row's Manual playlist advance flag and is saved like Repeat and Shuffle, `volume` sets
the same 0–100 level the
slider shows, `balance` sets the same balance the slider shows with 0 hard
left, 50 center, and 100 hard right, `volume-up`/`volume-down` nudge the volume one slider step up
or down and `balance-left`/`balance-right` nudge the balance one slider step left or right through
the same clamped setter and backend forward as the arrow keys and Shift+Left/Right and the
rebindable `volume-up`/`volume-down`/`balance-left`/`balance-right` actions, flashing the same
`Volume: N%` or `Balance: N% Left|Right` readout for the same four marquee ticks and clamping at
the ends, `seek` moves the loaded preview to that many whole seconds from its start
exactly as releasing the seek bar does, `seek-back` and `seek-forward` step the playing preview five
seconds back or forward exactly like the Left and Right arrows, keypad 7 and 9, and the OPTIONS
`Back 5 seconds` and `Fwd 5 seconds` rows — changing nothing when no preview is loaded — and
`visualizer` selects the LCD's drawing exactly like clicking
the visualizer row through its modes: `spectrum` for the analyzer bars, `scope` for the oscilloscope,
and `off` for a hidden row that keeps the stored spectrum and its poll running. The choice is saved as
the same `visualizer_mode=` value the row's click writes, so the next launch reopens on it. `play-url` behaves
like typing the URL into the Play URL panel: the panel opens seeded with the URL — restoring a shaded window and
closing any other transient panel first — and the URL plays through the panel's own route, so a successful play
closes the panel with an empty box while a refusal (a non-`https` URL, an internal host, or a backend failure)
leaves it open with the same inline report a typed URL gets; the command still exits 0 because the player
accepted it before the play resolved. `bookmark` appends its trimmed URL to the saved stream bookmarks through
the Play URL panel's own save core: it opens no panel, plays nothing, and changes no remembered URL, while a
blank URL, a URL the play validation refuses, or one already saved changes nothing; the command exits 0 because
the player accepted the line even when it changes no bookmark. `open-list` opens the saved song list whose stored name matches its
argument ignoring ASCII case, exactly as choosing that list's row in the Playlists view does: the player
switches to the Songs view and resolves the list's ids in saved order under the saved list's stored name,
so Back returns to Playlists; a name no saved list carries changes nothing and schedules no work. It keeps
a name's internal spaces and punctuation, so a name with spaces must be one quoted argument. The CLI
refuses, before the socket resolves, a name the settings file proves unknown — its two-line message
naming the nearest saved list when one is near — because the player would silently touch no view for
it; a name the settings cannot confirm, when no settings file is readable, is sent to the player as
before. `play-list` does
what that list's `Play list` row does: it resolves the named saved list exactly like `open-list`, then starts
its first song, so a running player can be pointed at a saved list without first stopping it; `open-list`
still starts nothing. An empty list shows an empty Songs view and
starts nothing, and `play-list` never edits a saved list, opens a panel, or contacts Apple Music. A
mistyped name is refused on the client before the socket path resolves: against a readable settings
file, a name no saved list carries — matched ignoring ASCII case, the player's own rule — prints
`--play-list takes a saved list name, not <the typed name>`, adding `; did you mean <the nearest
saved list name>?` when one is a near miss, and exits with status 2, failing the same way with no
player running. When no settings file loads, the command is sent as it always was, and a name the
player's saved lists do not carry is then the silent no-op it always was. `add-to-list`
appends the showing song view's selected row to the saved list whose stored name matches its argument ignoring
ASCII case, exactly as the `ADD TO LIST` panel's `Save` does, without opening that panel: the selected song's id
becomes the list's last id, and when signed in with a recorded Apple Music id for the list the same song is
added to the remote playlist too. It is a no-op with an unknown name, no selected row, or a showing view other
than Songs, All Songs, or Recently Played, and it changes no panel, view, selection, or setting. `add-current-to-list`
appends the current track — whatever is playing, paused, or restored stopped — to the saved list whose stored
name matches its argument ignoring ASCII case, exactly as the OPTIONS menu's `Add to list` row would after the
`ADD TO LIST` panel's `Save` finds that list, without opening the panel: the current track's id becomes the
list's last id, and when signed in with a recorded Apple Music id for the list the same song is added to the
remote playlist too. It is a no-op with no current track, a stream-URL current track, or an unknown name, it
works whatever view is showing, and it changes no panel, view, selection, showing rows, playback, or setting.
`add-all-to-list`
appends every song id the showing view draws, in showing order, to the saved list whose stored name matches its
argument ignoring ASCII case, through the same append core as the `ADD TO LIST` panel's bulk `Save`, without
opening that panel: a duplicate id adds another copy, the Playlists row count follows, and when signed in with a
recorded Apple Music id for the list all appended ids ride one remote playlist append. It is a no-op with an
unknown name, a showing view other than Songs, All Songs, or Recently Played, or a loading, failed, or empty list,
and it changes no panel, view, selection, playback, or setting. `add-album-to-list` appends every song of the
selected album row on Albums, All Albums, or Recently Added, in the album's fetched order, to the saved list
whose stored name matches its argument ignoring ASCII case, through the same bulk append core as the `ADD TO
LIST` panel's bulk `Save`, without opening that panel or switching view: a duplicate id adds another copy, the
Playlists row count follows, and when signed in with a recorded Apple Music id for the list all appended ids
ride one remote playlist append. It is a no-op with an unknown name, no selected album row, a showing view
other than those three, or an album fetch that fails, times out, or returns no songs (a failed or timed-out
fetch is also reported on stderr), and it changes no panel, view, selection, playback, or setting. A
rename or delete of the list, or a sign-in or sign-out, while the
album fetch is in flight appends nothing. `add-artist-to-list` appends every song of the selected artist row on
Artists, in the artist fetch's album order, to the saved list whose stored name matches its argument ignoring
ASCII case, through the same bulk append core as the `ADD TO LIST` panel's bulk `Save`, without opening that
panel or switching view: a duplicate id adds another copy, the Playlists row count follows, and when signed in
with a recorded Apple Music id for the list all appended ids ride one remote playlist append. It is a no-op
with an unknown name, no selected artist row, a showing view other than Artists, or an artist fetch that
fails, times out, or returns no songs (a failed or timed-out fetch is also reported on stderr), and it
changes no panel, view, selection, playback, or setting. A rename or delete of the list, or a sign-in or
sign-out, while the artist fetch is in flight appends nothing. `add-list-to-list` appends every stored song
id of the selected saved list on Playlists, in stored order, to the saved list whose stored name matches its
argument ignoring ASCII case, through the same bulk append core as the `ADD TO LIST` panel's bulk `Save`,
without opening that panel or switching view: a duplicate id adds another copy, the source and every other
saved list are unchanged, the target's Playlists row count follows, and when signed in with a recorded
Apple Music id for the target list all appended ids ride one remote playlist append. It is a no-op with an
unknown name, no selected saved-list row, a selected library playlist row, a showing view other than
Playlists, or a source list storing no ids, schedules no fetch, and it changes no panel, view, selection,
showing rows, playback, or setting. `add-group-to-list` appends every song of the
selected genre, year, or composer row on Genres, Years, or Composers, in the group's stored order, to the
saved list whose stored name matches its argument ignoring ASCII case, through the same bulk append core as
the `ADD TO LIST` panel's bulk `Save`, without opening that panel or switching view: a duplicate id adds
another copy, the Playlists row count follows, and when signed in with a recorded Apple Music id for the
list all appended ids ride one remote playlist append. It is a no-op with an unknown name, no selected group
row, a showing view other than those three, or a selected group with no songs, schedules no fetch, and it
changes no panel, view, selection, playback, or setting.
`delete-preset`
removes the saved custom equalizer preset whose stored name matches its argument ignoring ASCII
case, exactly as the Save preset panel's `Delete` button does, without opening or touching that
panel: the matching custom leaves the saved list in stored order and the shortened
`eq_custom_preset=` list persists, while the playing curve, the `Custom` label, AUTO, `eq_preset=`,
and the live sliders are untouched. Deleting the applied custom clears the preset menu's
`Rename preset…` row; a built-in, unknown, colon-bearing, or otherwise unstoreable name changes
nothing and exits 0. `save-preset-as` saves the equalizer's live preamp and band gains under its argument exactly as
the Save preset panel's `Save` does after its name box is filled, without opening or editing that
panel: matching ignoring ASCII case replaces the existing custom's curve in place, keeping its
stored name and position, otherwise a custom is appended, and the changed `eq_custom_preset=`
list persists. It never applies the saved curve and leaves the live curve, ON/AUTO, the applied
custom, `eq_preset=`, the preset-field label, playback, and every other saved preset untouched; a
built-in or colon-bearing name changes nothing and exits 0. `rename-preset`
renames the saved custom the preset field last applied to the
whole trimmed argument as its new name, exactly as the `RENAME PRESET` panel's `Save` does,
without opening or touching that panel: the target keeps its stored position, preamp, and band
gains, the applied name follows the rename, and the renamed `eq_custom_preset=` list persists,
while the playing curve, the `Custom` label, AUTO, `eq_preset=`, the live sliders, and every panel
field stay untouched. A colon-bearing name, a built-in's name, a name another saved custom already
uses, no applied custom, and a stale applied name all change nothing and exit 0. `search` submits a query exactly like typing it into the
`Search library` box and pressing Enter: the player switches to the Songs view, replaces the
showing list with the library matches, leaves the trimmed query in the box, and marks the results
as a search, so Back returns to Artists. `catalog-search` does the same through the `Search
catalog` button, including a signed-out catalog search's sign-in report. Neither command opens a
panel, restores a shaded window, changes playback, nor is saved. Both keep a query's internal
spaces and punctuation, so a query with spaces must be one quoted argument.
`playlist-window`, `playlist-window-shade`, `playlist-window-unshade`, `visualization-window`,
`visualization-fullscreen`, `visualization-windowed`,
`equalizer`, `library`, `options`, `sort-menu`, `save-list`, `save-preset`, `file-info`, `clear-note`, `clear-title-format`, `clear-output-device`, `clear-skin`, `preferences`, `sign-out`,
`jump-time`, `jump-file`, `about`, `bookmarks`, `clear-bookmarks`, `reset-keys`, `clear-search`, `repeat`, `shuffle`, `always-on-top`, `time-display`,
`autoscroll`, `eq-processing`, `eq-auto`,
`stop-after-current`, `manual-advance`, `fade-stop`, `seek-back`, `seek-forward`, `first-track`,
`last-track`, `back-10`, `forward-10`, `remove-selected`, `play-album`, `play-artist`, `play-group`, `play-next`, `remove-all`, `remove-duplicates`, `crop`, `reverse-browse`,
`randomize-browse`, `move-row-up`, `move-row-down`, `move-row-to-top`, `move-row-to-bottom`,
`move-list-up`, `move-list-down`, `move-list-to-top`, `move-list-to-bottom`, `delete-list`,
`move-selection-up`, `move-selection-down`, `volume-up`, `volume-down`, `balance-left`,
`balance-right`, `open-selected`, `open-browse-context`, `dismiss`, `scroll-top`, `scroll-bottom`,
`scroll-page-up`, `scroll-page-down`, `back`, `reload-library`, and
`clear-cache` take no argument and refuse one in the same usage-error style as a
malformed `volume` level. `--view` needs exactly one of `all-songs`, `all-albums`,
`recently-added`, `recently-played`, `playlists`, `genres`, `years`, or `composers`: a missing or
unknown name, a wrongly-cased one, or a name followed by an extra argument prints the same usage
error and exits with status 2 without contacting the player; a near miss of an accepted name also
names the name it probably meant. `--fade-out` needs one whole number of seconds from 1 to 10: a missing
value, zero, a value above 10, a fractional or non-numeric value, or a value followed by an extra
argument prints a usage error and exits with status 2 without contacting the player. A seek past
the preview's length clamps to its end,
a seek with no preview loaded does nothing, and a seek issued while any transport transition (a
Play, Pause, Stop, track selection, or URL play) is still reaching the backend is ignored so it
cannot revive a readout the Stop just cleared. `--seek` needs one non-negative whole number of
seconds no greater than 18446744073709551615: a missing value, a clock-style `1:35`, a negative
number, a non-numeric value, a value above that maximum, or a value followed by an extra argument
prints a usage error and exits with status 2 without contacting the player.
`--select-row` needs one whole number from 1 up: a missing value, zero, a negative or fractional
value, a non-numeric value, or a value followed by an extra argument prints a usage error and
exits with status 2 without contacting the player.
`--visualizer` needs exactly one of `spectrum`, `scope`, or `off`: a missing or unknown word, or a
word followed by an extra argument, prints the same usage error and exits with status 2 without
contacting the player; a near miss of an accepted word also names the word it probably meant. `--play-url` needs one non-blank URL with no control characters: a missing
or whitespace-only value, a value with an embedded control character such as a newline (the socket
carries one command per line), or a value followed by an extra argument, prints the same usage
error and exits with status 2 without contacting the player; surrounding whitespace is trimmed, so
a quoted URL with padding reaches the player as the URL itself. `--bookmark` needs one non-blank URL
with no control characters, like `--play-url`: a missing
or whitespace-only value, a value with an embedded control character such as a newline (the socket
carries one command per line), or a value followed by an extra argument, prints the same usage
error and exits with status 2 without contacting the player; surrounding whitespace is trimmed. `--delete-bookmark` needs one
non-blank URL with no control characters: a missing or whitespace-only value, a value with an
embedded control character such as a newline (the socket carries one command per line), or a value
followed by an extra argument prints the same usage error and exits with status 2 without
contacting the player; surrounding whitespace is trimmed, so a quoted URL with padding matches a
saved URL as itself. The `delete-bookmark` command removes only a saved URL equal to the trimmed
argument and keeps the other saved URLs in order; it opens no panel and changes no playback or
setting, so it works whether or not the BOOKMARKS panel is open, an unknown URL is a silent no-op
that exits 0, and the shortened list persists as `bookmark=` rows at the next settings write.
The `clear-bookmarks` command takes no value, empties the whole saved stream list through the
same clear step as the BOOKMARKS panel's `Clear all` without reading or changing the panel flag,
so it works whether or not the panel is open and leaves an open panel open on `No bookmarks`;
the Play URL panel and its box, the last-played URL, playback, and every other setting stay
untouched, an already-empty list is a no-op that exits 0, the next settings write carries no
`bookmark=` rows, and a cleared URL can be saved again. `--clear-bookmarks` takes no value; a
value after it exits with status 2 before the socket is resolved.
The `reset-keys` command takes no value, drops every saved keymap override through the same
step as the Preferences key row's `Reset all` without opening, reading, or changing the panel
flag or its boxes and notes, so it works whether or not the panel is open and leaves an open
panel open with its key row untouched; playback, the saved lists, notes, bookmarks, and every
other setting stay untouched, a map with no overrides is a no-op that exits 0, and the emptied
map's `key-<action>=` rows drop at the next settings write. `--reset-keys` takes no value; a
value after it exits with status 2 before the socket is resolved.
The `set-key` command takes one `action=keysym` value — the settings file's `key-<action>=` row
shape — and binds the action through the same step as the Preferences key row's `Set` without
opening, reading, or changing the panel flag or its boxes and notes, so it works whether or not
the panel is open and leaves an open panel open with its key row untouched; the binding applies
to the running window at once, and the map's `key-<action>=` rows reach the settings snapshot at
the next write. A value the keymap refuses — an unknown action, a malformed keysym, a chord
another saved override already claims, or a value with no `=` at all — leaves the map untouched
and prints one stderr line naming the problem.
`--search` and
`--catalog-search` each need one non-blank query with no control characters: a missing or
whitespace-only value, a value with an embedded control character such as a newline (the socket
carries one command per line), or a value followed by an extra argument prints the same usage
error and exits with status 2 without contacting the player. Surrounding whitespace is trimmed, so
a quoted query with padding reaches the player as the query itself. `--open-list`, `--play-list`,
`--rename-list`, and `--save-list-as` each need one non-blank saved list name with no control
characters: a missing or whitespace-only value, a value with an embedded control character such as
a newline (the socket carries one command per line), or a value followed by an extra argument
prints the same usage error and exits with status 2 without contacting the player; surrounding
whitespace is trimmed, so a quoted name with padding reaches the player as the name itself. `--open-list`
additionally refuses a name the settings file proves unknown, before the socket resolves, with its
two-line message naming the nearest saved list when one is near, and exits with status 2; when no
settings file is readable the name is sent to the player as today.
Against a readable settings file, `--play-list` goes further: a name its saved lists do not carry —
matched ignoring ASCII case — is refused with the same two-line status-2 shape, naming the nearest
saved list name when one is a near miss, and never reaches the socket; when no settings file loads,
the command is sent as today. `--eq-preset` needs one non-blank preset name with no control
characters: a missing or whitespace-only value, a value with an embedded control character such as
a newline (the socket carries one command per line), or a value followed by an extra argument
prints the same usage error and exits with status 2 without contacting the player; surrounding
whitespace is trimmed, so a quoted name with padding reaches the player as the name itself. A
name matching neither a built-in preset nor a saved custom — checked against the settings file
before the player is contacted — is refused with `--eq-preset takes a built-in or saved preset
name, not "…"`, naming the nearest accepted name when one is a near miss, and exits with status
2; when no settings file is readable the name is sent as is.
`--eq-bands` needs one whole number of decibels from -12 to 12: a missing value, a fractional or
non-numeric value, a value outside the range, or a value followed by an extra argument prints the
same usage error and exits with status 2 without contacting the player.
`--eq-preamp` needs one whole number of decibels from -12 to 12: a missing or unusable value, or a
value followed by an extra argument, prints the same usage error and exits with status 2 without
contacting the player. `--eq-band` needs a one-based band number from 1 to 10 followed by one whole
number of decibels from -12 to 12: a missing band or gain, a band outside 1 to 10, a gain outside
-12 to 12, a non-whole value, or an argument after the gain prints a usage error naming the band
or the gain it could not use and exits with status 2 without contacting the player.
`--delete-preset` needs one non-blank preset name with no control characters: a missing or
whitespace-only value, a value with an embedded control character such as a newline (the socket
carries one command per line), or a value followed by an extra argument prints the same usage
error and exits with status 2 without contacting the player; surrounding whitespace is trimmed,
so a quoted name with padding reaches the player as the name itself. When a settings file is
readable, a name no saved custom carries — including a built-in's name — is refused client-side
before the socket is resolved, with a usage error that also names the nearest saved name when one
is a near miss, and exits with status 2; with no settings file readable the command is sent as-is,
where a built-in, unknown, or colon-bearing name is accepted and changes nothing.
`--rename-preset` needs one non-blank preset name with no control characters: a missing or
whitespace-only value, a value with an embedded control character such as a newline (the socket
carries one command per line), or a value followed by an extra argument prints the same usage
error and exits with status 2 without contacting the player; surrounding whitespace is trimmed,
so a quoted name with padding reaches the player as the name itself. A built-in, taken, stale, or
colon-bearing name is accepted and changes nothing.
`--save-preset-as` needs one non-blank preset name with no control characters: a missing or
whitespace-only value, a value with an embedded control character such as a newline (the socket
carries one command per line), or a value followed by an extra argument prints the same usage
error and exits with status 2 without contacting the player; surrounding whitespace is trimmed,
so a quoted name with padding reaches the player as the name itself. A built-in or colon-bearing
name is accepted and changes nothing.
`--set-note` needs one non-blank note with no control characters: a missing or whitespace-only
value, a value with an embedded control character such as a newline (the socket carries one
command per line), or a value followed by an extra argument prints the same usage error and exits
with status 2 without contacting the player; surrounding whitespace is trimmed, so a quoted note
with padding reaches the player as the note itself. A note with spaces must be one quoted
argument. `--clear-note` takes no value; a value after it exits with status 2 before the socket
is resolved.
`--set-key` needs one `action=keysym` value — the settings file's `key-<action>=` row shape:
a missing, whitespace-only, or control-character-bearing value, or a value followed by an extra
argument prints the same usage error and exits with status 2 without contacting the player;
surrounding whitespace is trimmed, so a quoted pair with padding reaches the player as the pair
itself. The pair must carry a non-blank action and keysym side around its first `=`, the action
must be one of the keymap's configurable action names — `nostalgia --print-actions` prints
every one — and the keysym must be one the chord
parser accepts — each of those is refused with the same two-line status-2 shape before the
socket is resolved, and an action near miss also names the action it probably meant. A chord
another saved override already claims is refused the same way only when the settings file loads
and proves the claim, naming the claiming action; with no readable settings file the command
rides the wire unchanged, and the running instance's handler answers a refused value with its
own one-line stderr report.
`--set-title-format` needs one non-blank format with no control characters: a missing or
whitespace-only value, a value with an embedded control character such as a newline (the socket
carries one command per line), or a value followed by an extra argument prints the same usage
error and exits with status 2 without contacting the player; surrounding whitespace is trimmed, so
a quoted format with padding reaches the player as the format itself, while internal spaces are
kept. `--clear-title-format` takes no value; a value after it exits with status 2 before the
socket is resolved.
`--set-output-device` needs one non-blank device name with no control characters: a missing or
whitespace-only value, a value with an embedded control character such as a newline (the socket
carries one command per line), or a value followed by an extra argument prints the same usage
error and exits with status 2 without contacting the player; surrounding whitespace is trimmed,
so a quoted name with padding reaches the player as the name itself, while internal spaces are
kept. A name no enumerated output device carries exactly is then refused client-side with a
two-line error naming the typed name and the nearest device name when one is a near miss, and
exits with status 2 before the socket is resolved; when the host's enumeration fails or returns
no names, the name is sent as before. `--clear-output-device` takes no value; a value after it exits with status 2 before the
socket is resolved.
`--set-skin` needs one non-blank pack path with no control characters: a missing or whitespace-only
value, a value with an embedded control character such as a newline (the socket carries one command
per line), or a value followed by an extra argument prints the same usage error and exits with
status 2 without contacting the player; surrounding whitespace is trimmed. The pack must then be
readable and decodable: a path that is missing, not a regular file, not a readable `.wsz`, or not
a pack the player can load prints a second two-line error naming `--set-skin`, the typed path, and
the load reason, and exits with status 2 before the socket is resolved, leaving the saved path
unchanged. A pack whose canonicalize-and-load does not finish within 30 seconds is refused the
same way, so a wedged filesystem cannot hold the command open indefinitely. A pack whose canonical path is not valid UTF-8 is refused the same way, because the
saved `skin=` line is text and a lossy path could never be reopened; a canonical path carrying a
control character is refused too, since the socket carries one command per line and the settings
file one `skin=` row. An accepted set is sent as
its canonical absolute path and applies at the next launch.
`--clear-skin` takes no value; a value after it exits with status 2 before the socket is resolved,
and the saved pack returns to the base palette at the next launch.
`--export-list` and `--import-list` each need one non-blank list file path with no control
characters: a missing or whitespace-only value, a value with an embedded control character such as
a newline (the socket carries one command per line), or a value followed by an extra argument
prints the same usage error and exits with status 2 without contacting the player; surrounding
whitespace is trimmed, so a quoted path with padding reaches the player as the path itself.
`--add-to-list` needs one non-blank saved list name with no control characters: a
missing or whitespace-only value, a value with an embedded control character such as a newline (the socket
carries one command per line), or a value followed by an extra argument prints the same usage error and exits
with status 2 without contacting the player; surrounding whitespace is trimmed, so a quoted name with padding
reaches the player as the name itself.
When the settings file is readable, a name no saved list carries is refused client-side before
the socket is resolved with `--add-to-list takes a saved list name, not <name>` — naming the
nearest saved list with `; did you mean …?` when one is within two edits — and exits with status
2; the candidate set is the saved lists in stored order, and the same rule applies to every one
of the seven append flags: `--add-to-list` and its six siblings. When no settings file is
readable the command is sent exactly as before, and each handler's no-op for an unknown name is
unchanged.
`--add-current-to-list` needs one non-blank saved list name with no control characters, with the same
missing, whitespace-only, control-character, and extra-argument rules as `--add-to-list`: each prints the
same usage error and exits with status 2 without contacting the player.
`--add-all-to-list` needs one non-blank saved list name with no control characters, with the same
missing, whitespace-only, control-character, and extra-argument rules as `--add-to-list`: each prints the
same usage error and exits with status 2 without contacting the player. `--add-album-to-list` needs one
non-blank saved list name with no control characters, with the same missing, whitespace-only,
control-character, and extra-argument rules as `--add-all-to-list`: each prints the same usage error and
exits with status 2 without contacting the player. `--add-artist-to-list` needs one non-blank saved list
name with no control characters, with the same missing, whitespace-only, control-character, and
extra-argument rules as `--add-album-to-list`: each prints the same usage error and exits with status 2
without contacting the player. `--add-group-to-list` needs one non-blank saved list name with no control
characters, with the same missing, whitespace-only, control-character, and extra-argument rules as
`--add-artist-to-list`: each prints the same usage error and exits with status 2 without contacting the
player. `--add-list-to-list` needs one non-blank saved list name with no control characters, with the same
missing, whitespace-only, control-character, and extra-argument rules as `--add-artist-to-list`: each prints
the same usage error and exits with status 2 without contacting the player. `--seek-back`, `--seek-forward`, and
`--quit` need no value and follow
the same no-argument rule as the toggle flags: a value after one prints the same usage error and
exits with status 2 without contacting the player.

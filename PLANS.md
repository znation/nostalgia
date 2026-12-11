# Plans

## Planned

_None yet._

### Skins: paint the playlist well with the pack's `NormalBG` (planned 2026-12-11 by the plan role)

**Why:** A `.wsz` pack's `pledit.txt` carries `NormalBG`, the playlist editor's list background, and
`PlaylistColors::normal_bg` already parses it, but no view reads it: a pack recolors the row text
(`Normal`), the selection bar (`SelectedBG`), and the playing row (`Current`) while the browse /
playlist well stays pure black. Map `NormalBG` to the playlist well so a pack completes its own
palette, while the base skin and a pack without that key keep today's pure black.

**Approach:**

- `src/ui/theme.rs`: add `playlist_background: Color` to `Colors` beside `lcd_inset_black`, set
  `Colors::base().playlist_background` to pure black (`Color::from_rgb8(0, 0, 0)`), and add a
  `pub fn playlist_background()` accessor. `lcd_inset_black` stays the LCD recesses' pure black.
- `src/ui/theme/skin.rs`: in `Colors::from_skin`, set
  `playlist_background: skin.playlist.normal_bg.map(color).unwrap_or(base.playlist_background)`,
  and extend the doc comment: `NormalBG` becomes the playlist well; an absent key keeps the base
  black (the absent `MbFG`/`MbBG` rows stay unmapped because no view draws a minibrowser).
- `src/ui/style.rs`: `playlist_scrollable_style`'s `container.background` and
  `auto_scroll.background` read `theme::playlist_background()` instead of
  `theme::lcd_inset_black()`; the well's border and shadow and the scrollbar rails stay unchanged.
  Update the style's doc comment, which currently promises a pure-black well.
- Tests: in `src/ui/theme/tests.rs`, add `normal_bg` to the `from_skin_maps_the_pack_colors_and_derives_the_chrome`
  fixture and assert the mapped `playlist_background` while `lcd_inset_black` stays black; assert
  `Colors::base().playlist_background` is black in
  `panel_recess_and_row_highlight_keep_their_base_skin_colors`; assert a pack with no `NormalBG`
  keeps black in `from_skin_with_only_main_bmp_keeps_the_base_fallbacks`. In
  `src/ui/style/tests.rs`, update `playlist_scrollable_style_sinks_the_well_and_raises_the_scroller`
  to expect `theme::playlist_background()` for the container and the overlay.
- Docs: `docs/usage.md`'s Preferences `Skin file:` paragraph names `NormalBG` among the
  `pledit.txt` colors a pack supplies, saying it paints the list well. `docs/invariants.md`
  `## Skin packs` adds `NormalBG` to its mapped-key list and `## Display well` states that the
  browse / playlist well paints the installed `theme::playlist_background()` (base-skin black, a
  pack's `NormalBG`), each with the new or updated tests in its `Pinned by.` list.

**Files touched:** `src/ui/theme.rs`, `src/ui/theme/skin.rs`, `src/ui/style.rs`,
`src/ui/theme/tests.rs`, `src/ui/style/tests.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- A launch with a pack whose `pledit.txt` holds `NormalBG=#102030` paints the browse list / playlist
  editor well, and the Jump to File match list that shares the style, `#102030`; its `Normal`,
  `Current`, and `SelectedBG` row colors, the scrollbar rails, and the LCD's black inset blocks are
  unchanged.
- With no pack installed, or a pack whose `pledit.txt` has no `NormalBG`, the well is exactly
  today's pure black and every other base-skin color is unchanged.
- `docs/usage.md` names `NormalBG`; `docs/invariants.md` records the playlist-well guarantee with
  the new tests in `Pinned by.`; `make check` passes.

## Done

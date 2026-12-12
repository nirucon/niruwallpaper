# Changelog

## 0.6.0 (2026-12-12)

Nirufont is the default font; needs NIRUKIT 0.11.0.

- The window draws in Nirufont Mono (NIRUKIT's suite font) when it is
  installed. The earlier fonts remain the fallback, in the same order as
  before (JetBrains Mono, its Nerd Font, DejaVu Sans Mono), and NIRUWM's
  `font_path` still wins when it is set.
- The remembered `fc-match` answer is asked for again after fontconfig's
  caches change, so Nirufont installed after the first start is used.
- The staging line reads "Stage NAME: this replaces the theme wallpaper"
  (no long dash).

## 0.5.0 (2026-12-07)

The suite's key standard and look from NIRUKIT 0.6.0 (`nirukit::keys`,
`nirukit::look`); needs NIRUKIT 0.6.0.

- `?` and `F1` open the suite's help overlay over the window, drawn from
  the same key table the window dispatches from (`src/keymap.rs`), so the
  help and the keys cannot drift apart. It replaces the full-window help
  page. `Esc`, `?`, `F1`, `q` or a click outside closes it (any key used
  to); `Ctrl+D` still discards the staged change over it. It also opens over
  the "Add pictures" list.
- `Ctrl+Q` and `Ctrl+W` close the window, also from the "Add pictures"
  list. Keypad `Enter` applies like `Enter`.
- All earlier keys keep working: `Esc`, `q`, `Tab`, `Shift+Tab`, the
  arrows and `h` `j` `k` `l`, PgUp/PgDn, Home/End, `Space`, `Enter`,
  `Ctrl+D`, `d`, `a`, `s`, in either case. A key with modifiers the table
  does not list does what it did in 0.4.0 (for example `Ctrl+S`, `Alt+Q`,
  `Shift+Left`, `Ctrl+Shift+Tab`); only Super combinations no longer reach
  NIRU Wallpaper, since the window manager owns Super.
- HiDPI: the window lays out in logical pixels and draws them, the
  pictures included, at the suite's scale (`NIRU_UI_SCALE`, `ui_scale` in
  `~/.config/niruwm/appearance.toml`, else `Xft.dpi`), and opens at its size
  times that scale. At scale 1 nothing changes: the golden images other
  than help match 0.4.0.
- Errors read "Could not apply the wallpaper: REASON" (reading the
  settings, switching the theme picture and opening the folder likewise).

## 0.4.0

Built on [NIRUKIT](https://github.com/nirucon/nirukit), the shared X11
toolkit of the NIRUX GUI apps. The keys, the layout, the screens, Apply and
everything `niructl` does are unchanged.

- The window, the event loop, text and drawing come from NIRUKIT: its own
  theme file scanner, font loader, backing pixmap and `poll` loop are gone.
  The window is drawn tile by tile into shared memory (MIT-SHM) instead of
  one checked X request per rectangle and label, and a picture is scaled
  only for the tiles it shows in. Hovering still wakes nothing.
- The window follows a built-in theme (Niru Nord, Niru Carl Larsson and the
  others). Earlier releases found only user theme files and drew their own
  window in Noir for every built-in theme.
- Same look: 30 golden images (10 views in three themes, from a stand-in
  for `niructl` with fixed test pictures and screens) match 0.3.1 within
  anti-aliasing (no pixel differs by more than 24 levels), once the themes
  are the same.
- First frame 39.4 ms to 28.8 ms (median of 10 starts each under Xvfb, with
  the report read). Memory after the first frame 5.6 to 7.4 MB: the 1 MiB
  shared-memory tile counts in the window's memory now, where the backing
  pixmap lived in the X server before. Binary 2,217,120 to 2,293,752 bytes
  (+3.5 %).
- The font `fc-match` finds is cached in `~/.cache/niruwallpaper`, so later
  starts skip it.

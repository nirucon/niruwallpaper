# Changelog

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

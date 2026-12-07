//! NIRU Wallpaper's keys: one table for what a key does and for the help
//! overlay (`?`, `F1`), so the two cannot drift apart. The suite's standard
//! keys come first; the keys the window had before keep working (`q`
//! closes, `h` `j` `k` `l` move like the arrows, Caps Lock does not change
//! a letter key). The window has no search, so `/` and `Ctrl+F` are free.
use nirukit::keys::{Keymap, Standard};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum K {
    Help,
    /// Esc: close the "Add pictures" list, else the window.
    Close,
    Quit,
    NextFocus,
    PrevFocus,
    /// An arrow (or h j k l): the picture beside, above or below.
    Move,
    /// PgUp, PgDn, Home, End.
    Page,
    Choose,
    Enter,
    Discard,
    /// `d`: the focus back; with nothing focused, discard.
    Back,
    Grid,
    Style,
}

pub fn table() -> Keymap<K> {
    Keymap::new()
        .standard(Standard {
            help: K::Help,
            close: K::Close,
            quit: Some(K::Quit),
            close_window: None,
            find: None,
        })
        .bind("q, ~Q", K::Quit, "Close the window")
        .section("Pictures")
        .bind(
            "Tab",
            K::NextFocus,
            "Move between every control; the focus ring shows where you are",
        )
        .bind("Shift+Tab", K::PrevFocus, "Move back")
        .bind(
            "Left, Right, Up, Down, ~h, ~j, ~k, ~l, ~H, ~J, ~K, ~L",
            K::Move,
            "Choose a picture in the grid",
        )
        .bind(
            "PgUp, PgDn, Home, End",
            K::Page,
            "A page, or the first or last picture",
        )
        .bind(
            "Space",
            K::Choose,
            "Choose the picture, or press the focused control",
        )
        .bind(
            "Enter, ~KP_Enter",
            K::Enter,
            "Apply, or press the focused control",
        )
        .bind("Ctrl+D", K::Discard, "Discard the staged change")
        .bind(
            "d, ~D",
            K::Back,
            "Move the focus back (with nothing focused: discard)",
        )
        .bind("a, ~A", K::Grid, "Back to the picture grid")
        .bind(
            "s, ~S",
            K::Style,
            "Theme picture: switch Art and Signature (at once)",
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use nirukit::shell::KeyEv;

    #[test]
    fn the_key_table_is_sound() {
        let t = table();
        assert!(t.problems().is_empty(), "{:?}", t.problems());
        assert_eq!(t.keys_for(K::Help), "?, F1");
        assert_eq!(t.keys_for(K::Quit), "Ctrl+Q, Ctrl+W, q");
    }

    #[test]
    fn vim_keys_and_capitals_still_work() {
        let t = table();
        let ch = |c: char, shift: bool| KeyEv {
            sym: c as u32,
            ctrl: false,
            shift,
            alt: false,
            logo: false,
            base: c.to_ascii_lowercase() as u32,
            ch: Some(c),
        };
        assert_eq!(t.lookup(&ch('j', false)), Some(K::Move));
        assert_eq!(t.lookup(&ch('L', true)), Some(K::Move));
        assert_eq!(t.lookup(&ch('S', true)), Some(K::Style));
        assert_eq!(t.lookup(&ch('?', true)), Some(K::Help));
        let mut ctrl_d = ch('d', false);
        ctrl_d.ctrl = true;
        assert_eq!(t.lookup(&ctrl_d), Some(K::Discard));
    }
}

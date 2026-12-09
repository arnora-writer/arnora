//! Arnora Writer: show the fork's name where Kindling's native strings say
//! "kindling" (menu labels such as "Quit kindling" and "About kindling…").
//!
//! Mirrors `brand()` in `src/lib/arnora/brand.ts`, so Kindling's string
//! tables stay untouched and upstream merges stay clean. File names and ids
//! such as `kindling.db`, `.kindling-review` or `kindling:sync` are left alone.

/// Display name of this fork.
pub const APP_NAME: &str = "Arnora Writer";

fn joins(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '.' | ':' | '/' | '-')
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Replace "kindling" or "Kindling" as a word with [`APP_NAME`].
pub fn brand(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut rest = text;
    let mut previous: Option<char> = None;
    while let Some(at) = rest.find(['k', 'K']) {
        let (before, from) = rest.split_at(at);
        out.push_str(before);
        let prev = before.chars().next_back().or(previous);
        let matched = from.starts_with("kindling") || from.starts_with("Kindling");
        if matched {
            let after = &from["kindling".len()..];
            let tail_has_word = after.chars().take_while(|c| joins(*c)).any(is_word);
            if !prev.is_some_and(joins) && !tail_has_word {
                out.push_str(APP_NAME);
                previous = Some('g');
                rest = after;
                continue;
            }
        }
        let first = from.chars().next().expect("found a k");
        out.push(first);
        previous = Some(first);
        rest = &from[first.len_utf8()..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_labels_show_the_fork_name() {
        assert_eq!(brand("Quit kindling"), "Quit Arnora Writer");
        assert_eq!(brand("About kindling…"), "About Arnora Writer…");
        assert_eq!(brand("Sair do kindling"), "Sair do Arnora Writer");
        assert_eq!(brand("kindling beenden"), "Arnora Writer beenden");
        assert_eq!(brand("退出 kindling"), "退出 Arnora Writer");
        assert_eq!(
            brand("Kindling, then kindling."),
            "Arnora Writer, then Arnora Writer."
        );
    }

    #[test]
    fn file_names_and_ids_are_left_alone() {
        for kept in [
            "kindling.db",
            ".kindling-review",
            "kindling-editorial",
            "kindling:sync",
            "/Users/me/kindling/notes",
            "Kindlings",
            "rekindling",
            "Plottr (.pltr)",
            "Bake",
        ] {
            assert_eq!(brand(kept), kept);
        }
    }
}

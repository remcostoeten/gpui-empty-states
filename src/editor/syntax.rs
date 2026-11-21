use std::ops::Range;

use gpui::{HighlightStyle, Rgba, rgb};

const KEYWORDS: [&str; 8] = ["use", "fn", "let", "pub", "mod", "impl", "struct", "enum"];
const CONSTANTS: [&str; 2] = ["true", "false"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Rust,
    Shell,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Keyword,
    Namespace,
    Kind,
    Function,
    Literal,
    Number,
    Mark,
    Comment,
}

impl Tone {
    fn color(self, dark: bool) -> Rgba {
        let (night, day) = match self {
            Self::Keyword => (0xff678d, 0xd32a61),
            Self::Namespace => (0xffab16, 0xd5901c),
            Self::Kind => (0xd568ea, 0xa631be),
            Self::Function => (0x9d6afb, 0x693acf),
            Self::Literal => (0x5ecc71, 0x199f43),
            Self::Number => (0x68cdf2, 0x1ca1c7),
            Self::Mark => (0x8a8a8a, 0x6b6b6b),
            Self::Comment => (0x737373, 0x8a8a8a),
        };
        rgb(if dark { night } else { day })
    }
}

fn word(text: &str, rest: &str) -> Option<Tone> {
    if KEYWORDS.contains(&text) {
        Some(Tone::Keyword)
    } else if CONSTANTS.contains(&text) {
        Some(Tone::Number)
    } else if text.starts_with(char::is_uppercase) {
        Some(Tone::Kind)
    } else if rest.starts_with('(') {
        Some(Tone::Function)
    } else if rest.starts_with("::") {
        Some(Tone::Namespace)
    } else {
        None
    }
}

pub fn tokens(line: &str) -> Vec<(Range<usize>, Tone)> {
    let chars = line.char_indices().collect::<Vec<_>>();
    let byte = |index: usize| chars.get(index).map_or(line.len(), |&(at, _)| at);
    let mut found = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        let ch = chars[at].1;
        let mut next = at + 1;
        if ch == '"' {
            while next < chars.len() && chars[next].1 != '"' {
                next += if chars[next].1 == '\\' { 2 } else { 1 };
            }
            next = (next + 1).min(chars.len());
            found.push((byte(at)..byte(next), Tone::Literal));
        } else if ch.is_ascii_digit() {
            while next < chars.len() && (chars[next].1.is_ascii_digit() || chars[next].1 == '.') {
                next += 1;
            }
            found.push((byte(at)..byte(next), Tone::Number));
        } else if ch.is_alphabetic() || ch == '_' {
            while next < chars.len() && (chars[next].1.is_alphanumeric() || chars[next].1 == '_') {
                next += 1;
            }
            let (start, end) = (byte(at), byte(next));
            if let Some(tone) = word(&line[start..end], &line[end..]) {
                found.push((start..end, tone));
            }
        } else if !ch.is_whitespace() {
            found.push((byte(at)..byte(next), Tone::Mark));
        }
        at = next;
    }
    found
}

pub fn shell(line: &str) -> Vec<(Range<usize>, Tone)> {
    let start = line.len() - line.trim_start().len();
    if line[start..].starts_with('#') {
        return vec![(start..line.len(), Tone::Comment)];
    }
    let command = !line[start..].starts_with('-');
    let mut found = Vec::new();
    let mut at = start;
    for (index, word) in line[start..].split_whitespace().enumerate() {
        let from = at + line[at..].find(word).unwrap_or(0);
        at = from + word.len();
        if word.starts_with('-') {
            found.push((from..at, Tone::Number));
        } else if command && index == 0 {
            found.push((from..at, Tone::Function));
        } else if command && index == 1 {
            found.push((from..at, Tone::Kind));
        }
    }
    found
}

pub fn highlights(
    line: &str,
    language: Language,
    dark: bool,
) -> Vec<(Range<usize>, HighlightStyle)> {
    let found = match language {
        Language::Rust => tokens(line),
        Language::Shell => shell(line),
    };
    found
        .into_iter()
        .map(|(range, tone)| {
            let style = HighlightStyle {
                color: Some(tone.color(dark).into()),
                ..Default::default()
            };
            (range, style)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tones(line: &str) -> Vec<(&str, Tone)> {
        tokens(line)
            .into_iter()
            .map(|(range, tone)| (&line[range], tone))
            .collect()
    }

    #[test]
    fn an_import_has_a_keyword_a_namespace_and_types() {
        assert_eq!(
            tones("use gpui_empty_states::{EmptyState};"),
            vec![
                ("use", Tone::Keyword),
                ("gpui_empty_states", Tone::Namespace),
                (":", Tone::Mark),
                (":", Tone::Mark),
                ("{", Tone::Mark),
                ("EmptyState", Tone::Kind),
                ("}", Tone::Mark),
                (";", Tone::Mark),
            ]
        );
    }

    #[test]
    fn a_call_has_a_function_and_a_number() {
        assert_eq!(
            tones("    .loop_speed(0.5)"),
            vec![
                (".", Tone::Mark),
                ("loop_speed", Tone::Function),
                ("(", Tone::Mark),
                ("0.5", Tone::Number),
                (")", Tone::Mark),
            ]
        );
        assert_eq!(tones(".animated(true)")[3], ("true", Tone::Number));
    }

    #[test]
    fn a_string_keeps_escaped_quotes_and_wide_characters() {
        assert_eq!(
            tones(r#"new("a \"b\" é", "c")"#),
            vec![
                ("new", Tone::Function),
                ("(", Tone::Mark),
                (r#""a \"b\" é""#, Tone::Literal),
                (",", Tone::Mark),
                (r#""c""#, Tone::Literal),
                (")", Tone::Mark),
            ]
        );
    }

    #[test]
    fn a_shell_line_has_a_command_a_subcommand_and_flags() {
        let line = "cargo add gpui-pre@=0.3.10 --rename gpui";
        let found = shell(line)
            .into_iter()
            .map(|(range, tone)| (&line[range], tone))
            .collect::<Vec<_>>();
        assert_eq!(
            found,
            vec![
                ("cargo", Tone::Function),
                ("add", Tone::Kind),
                ("--rename", Tone::Number),
            ]
        );
        assert_eq!(shell("# then")[0], (0..6, Tone::Comment));
        assert_eq!(shell("    --features x11"), vec![(4..14, Tone::Number)]);
        assert!(shell("").is_empty());
    }

    #[test]
    fn indentation_made_of_no_break_spaces_is_skipped() {
        let line = "\u{a0}\u{a0}.size(EmptyStateSize::Lg)";
        assert_eq!(tones(line)[0], (".", Tone::Mark));
        assert_eq!(tones(line)[1], ("size", Tone::Function));
    }
}

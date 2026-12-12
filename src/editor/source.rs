use std::sync::OnceLock;

pub const FOLDER: &str = "src/empty_states";
pub const MODULE: &str = "crate::empty_states";
const TESTS: &str = "\n#[cfg(test)]\nmod tests {";
const SVGS: [(&str, &str); 41] = [
    ("records", include_str!("../illustrations/records.svg")),
    ("projects", include_str!("../illustrations/projects.svg")),
    ("search", include_str!("../illustrations/search.svg")),
    ("chart", include_str!("../illustrations/chart.svg")),
    ("upload", include_str!("../illustrations/upload.svg")),
    ("activity", include_str!("../illustrations/activity.svg")),
    ("inbox", include_str!("../illustrations/inbox.svg")),
    ("comments", include_str!("../illustrations/comments.svg")),
    ("offline", include_str!("../illustrations/offline.svg")),
    ("trash", include_str!("../illustrations/trash.svg")),
    ("calendar", include_str!("../illustrations/calendar.svg")),
    ("keyhole", include_str!("../illustrations/keyhole.svg")),
    ("key-ring", include_str!("../illustrations/key-ring.svg")),
    (
        "key-matrix",
        include_str!("../illustrations/key-matrix.svg"),
    ),
    (
        "organizations",
        include_str!("../illustrations/organizations.svg"),
    ),
    (
        "file-sources",
        include_str!("../illustrations/file-sources.svg"),
    ),
    ("candles", include_str!("../illustrations/candles.svg")),
    ("coins", include_str!("../illustrations/coins.svg")),
    (
        "order-book",
        include_str!("../illustrations/order-book.svg"),
    ),
    ("tray", include_str!("../illustrations/tray.svg")),
    ("tiles", include_str!("../illustrations/tiles.svg")),
    ("key-card", include_str!("../illustrations/key-card.svg")),
    ("terminal", include_str!("../illustrations/terminal.svg")),
    ("envelope", include_str!("../illustrations/envelope.svg")),
    ("query", include_str!("../illustrations/query.svg")),
    ("token", include_str!("../illustrations/token.svg")),
    ("pipeline", include_str!("../illustrations/pipeline.svg")),
    ("lens", include_str!("../illustrations/lens.svg")),
    ("chimes", include_str!("../illustrations/chimes.svg")),
    ("lock", include_str!("../illustrations/lock.svg")),
    (
        "flip-board",
        include_str!("../illustrations/flip-board.svg"),
    ),
    ("members", include_str!("../illustrations/members.svg")),
    ("invoices", include_str!("../illustrations/invoices.svg")),
    (
        "integrations",
        include_str!("../illustrations/integrations.svg"),
    ),
    ("photos", include_str!("../illustrations/photos.svg")),
    ("bookmarks", include_str!("../illustrations/bookmarks.svg")),
    ("backups", include_str!("../illustrations/backups.svg")),
    ("places", include_str!("../illustrations/places.svg")),
    ("cart", include_str!("../illustrations/cart.svg")),
    ("domains", include_str!("../illustrations/domains.svg")),
    (
        "recordings",
        include_str!("../illustrations/recordings.svg"),
    ),
];
const EDITOR: &str = "#[cfg(feature = \"editor\")]\npub mod editor;\n";

const CUT: usize = 110;

pub struct File {
    pub name: &'static str,
    pub text: String,
    pub lines: usize,
    pub widest: usize,
}

impl File {
    fn new(name: &'static str, text: String) -> Self {
        let lines = text.lines().count();
        let mut widest = (0, 0);
        for (at, line) in text.lines().enumerate() {
            let width = line.chars().count().min(CUT);
            if width > widest.1 {
                widest = (at, width);
            }
        }
        Self {
            name,
            text,
            lines,
            widest: widest.0,
        }
    }
}

pub fn shown(line: &str) -> String {
    if line.chars().count() <= CUT {
        return line.to_string();
    }
    let head = line.chars().take(CUT).collect::<String>();
    format!(
        "{head}\u{2026} ({} more characters)",
        line.chars().count() - CUT
    )
}

pub fn files() -> &'static [File] {
    static FILES: OnceLock<Vec<File>> = OnceLock::new();
    FILES.get_or_init(|| {
        vec![
            File::new("mod.rs", module(include_str!("../lib.rs"))),
            File::new("colors.rs", member(include_str!("../colors.rs"))),
            File::new(
                "illustrations.rs",
                inline(member(include_str!("../illustrations.rs"))),
            ),
            File::new("image.rs", member(include_str!("../image.rs"))),
            File::new("motion.rs", member(include_str!("../motion.rs"))),
            File::new("motions.rs", member(include_str!("../motions.rs"))),
        ]
    })
}

pub fn everything() -> String {
    files()
        .iter()
        .map(|file| format!("// {FOLDER}/{}\n{}", file.name, file.text))
        .collect::<Vec<_>>()
        .join("\n")
}

fn without_tests(source: &str) -> String {
    let end = source.find(TESTS).unwrap_or(source.len());
    format!("{}\n", source[..end].trim_end())
}

fn module(source: &str) -> String {
    without_tests(source)
        .replace(EDITOR, "")
        .replace("gpui_empty_states::", &format!("{MODULE}::"))
        .replace("\nmod colors;", "\n#![allow(dead_code)]\n\nmod colors;")
}

fn member(source: &str) -> String {
    without_tests(source).replace("crate::", "super::")
}

fn inline(source: String) -> String {
    let mut source = source;
    for (name, template) in SVGS {
        let include = format!("include_str!(\"illustrations/{name}.svg\")");
        source = source.replace(&include, &format!("r####\"{template}\"####"));
    }
    source
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copy_is_cut_loose_from_the_crate() {
        for file in files() {
            let text = file.text.replace(MODULE, "");
            assert!(!text.contains("crate::"), "{}", file.name);
            assert!(!file.text.contains("cfg(test)"), "{}", file.name);
            assert!(!file.text.contains("include_str!"), "{}", file.name);
            assert!(!file.text.contains("feature = \"editor\""), "{}", file.name);
            assert!(!file.text.contains("gpui_empty_states"), "{}", file.name);
        }
    }

    #[test]
    fn every_illustration_travels_with_the_copy() {
        let illustrations = files().iter().find(|file| file.name == "illustrations.rs");
        let text = &illustrations.expect("illustrations.rs is copied").text;
        for (name, template) in SVGS {
            assert!(text.contains(template.trim()), "{name}");
        }
    }

    #[test]
    fn the_module_declares_every_member() {
        let module = &files()[0].text;
        for file in &files()[1..] {
            let name = file.name.trim_end_matches(".rs");
            assert!(module.contains(&format!("mod {name};")), "{name}");
        }
    }
}

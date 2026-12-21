//! Textbooks: a book rebuilt from its source (usually a PDF), page by page.
//!
//! A textbook keeps the source's own content and order. Every page of the
//! source is a page here, with the same number, so a reader can always find
//! the place in the printed book. Nothing in the original content is
//! summarised, reworded or guessed.
//!
//! What Yaroo adds (links to learning units) lives apart, in `additions`, and
//! is always shown as an addition, never mixed into the original.
//!
//! A machine draft stays a draft until a person has checked every page
//! (`checked: true`) and set the status to `reviewed`.
//!
//! The format is described in `docs/TEXTBOOK_FORMAT.md`.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::unit::Library;

/// The file name of a textbook inside its folder.
pub const FILE: &str = "book.json";

/// A textbook rebuilt from its source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Textbook {
    /// Stable id: lowercase letters, digits and `-`, starting with a letter.
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    /// Subject, as in units: `math`, `physics`, …
    pub subject: String,
    /// Language tag of the content, for example `sv`.
    pub language: String,
    /// Grade span, for example `4-6`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    pub status: Status,
    pub rights: Rights,
    pub source: Source,
    /// The book's own table of contents, if it has one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outline: Vec<Entry>,
    /// Every page of the source, in order.
    pub pages: Vec<Page>,
    /// What Yaroo adds to the book. Never part of the original content.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub additions: Vec<Addition>,
}

/// How far the rebuilt text can be trusted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Made by a machine or not yet checked page by page.
    Draft,
    /// Every page was checked against the source by a person.
    Reviewed,
}

/// Who may see the content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rights {
    /// Protected content: for the people allowed to use it, never published.
    Private,
    /// Content that may be shared, for example under an open licence.
    Open,
}

/// What the source is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    /// A PDF file: page numbers are the PDF's pages.
    #[default]
    Pdf,
    /// Photos of the printed book: page numbers are the photos, in book order.
    Photos,
}

/// Where the book comes from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Source {
    #[serde(default, skip_serializing_if = "is_pdf")]
    pub kind: SourceKind,
    /// The source's file or folder name, without the folders above it.
    pub file: String,
    /// The number of pages in the source.
    pub pages: u32,
    /// SHA-256 of the source file, to know it is the same one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// Author, publisher, edition and year, as printed in the source.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub credit: Vec<String>,
}

/// One line of the table of contents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub title: String,
    /// The source page it points to.
    pub page: u32,
    /// 1 for a chapter, 2 for a section, 3 below that.
    #[serde(default = "one")]
    pub level: u8,
}

fn one() -> u8 {
    1
}

fn yes() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}

fn is_one(value: &u8) -> bool {
    *value == 1
}

fn is_pdf(kind: &SourceKind) -> bool {
    *kind == SourceKind::Pdf
}

/// One page of the source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Page {
    /// The page's place in the source file, from 1.
    pub number: u32,
    /// The number printed on the page, if it differs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub printed: Option<String>,
    /// True once a person has compared this page with the source.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub checked: bool,
    /// A picture of the original page (a file in the book's folder), shown
    /// next to the rebuilt page so anyone can compare them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Places the reviewer must still compare with the original. Not part of
    /// the book: shown apart, and removed once settled.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub to_check: Vec<String>,
    /// How many columns the page is printed in: 1 (the default) to 3.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub columns: u8,
    pub blocks: Vec<Block>,
}

/// A picture from the book: always described in words, and optionally
/// shown as a file in the book's folder. `image` is what readers see: the
/// picture cut out of the original page, or a redrawing (an `.svg` file)
/// when it can be drawn again exactly. A redrawn picture keeps the cut-out
/// as `original`, which only the review reader shows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Picture {
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original: Option<String>,
}

/// One part of an exercise: "a) 15,3 + 4,25".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Part {
    pub label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub figure: Option<Picture>,
}

/// A piece of a page's content.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Block {
    Heading {
        /// 1 for a chapter title, 2 for a section, 3 below that.
        level: u8,
        text: String,
    },
    Paragraph {
        text: String,
    },
    List {
        items: Vec<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        ordered: bool,
    },
    /// A task from the book, with its own number ("3"): its text, a picture,
    /// a framed box of numbers or answers to use, and its parts a), b), ….
    Exercise {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        label: Option<String>,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        figure: Option<Picture>,
        #[serde(rename = "box", default, skip_serializing_if = "Vec::is_empty")]
        choices: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        parts: Vec<Part>,
    },
    /// A picture in the book.
    Figure(Picture),
    /// A table. The first row is a header row, unless `header` is false
    /// (as in a table of contents, which has none).
    Table {
        rows: Vec<Vec<String>>,
        #[serde(default = "yes", skip_serializing_if = "is_true")]
        header: bool,
    },
    /// A box, fact or tip printed in the book.
    Note {
        text: String,
    },
    Footnote {
        text: String,
    },
    /// A page that is empty in the source.
    Blank,
}

/// A learning unit placed next to a page. Shown as an addition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Addition {
    pub page: u32,
    pub unit: String,
}

/// A problem found by [`Textbook::check`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub error: bool,
    pub message: String,
}

impl Textbook {
    /// Reads a textbook file.
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
        serde_json::from_str(&text).with_context(|| format!("{} is not a textbook", path.display()))
    }

    /// Writes the textbook as readable JSON.
    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)
                .with_context(|| format!("cannot create {}", folder.display()))?;
        }
        let mut json = serde_json::to_string_pretty(self)?;
        json.push('\n');
        fs::write(path, json).with_context(|| format!("cannot write {}", path.display()))
    }

    /// The page with this source number.
    pub fn page(&self, number: u32) -> Option<&Page> {
        self.pages.iter().find(|p| p.number == number)
    }

    /// Pages a person has checked, and all pages.
    pub fn checked(&self) -> (usize, usize) {
        (
            self.pages.iter().filter(|p| p.checked).count(),
            self.pages.len(),
        )
    }

    /// The units added next to one page.
    pub fn additions_at(&self, page: u32) -> impl Iterator<Item = &Addition> {
        self.additions.iter().filter(move |a| a.page == page)
    }

    /// The picture files a page uses: its own photo and its figures.
    pub fn images_of<'a>(&'a self, page: &'a Page) -> Vec<&'a str> {
        let mut out: Vec<&str> = page.image.iter().map(String::as_str).collect();
        for block in &page.blocks {
            out.extend(
                block_pictures(block)
                    .iter()
                    .flat_map(|p| p.image.iter().chain(&p.original))
                    .map(String::as_str),
            );
        }
        out
    }

    /// Picture files that are missing from the book's folder.
    pub fn missing_images(&self, folder: &Path) -> Vec<String> {
        self.pages
            .iter()
            .flat_map(|page| self.images_of(page))
            .filter(|image| safe_path(image) && !folder.join(image).is_file())
            .map(str::to_owned)
            .collect()
    }

    pub fn is_right_to_left(&self) -> bool {
        crate::unit::is_right_to_left_language(&self.language)
    }

    /// Checks the textbook. With a library, units in `additions` must exist.
    pub fn check(&self, library: Option<&Library>) -> Vec<Problem> {
        let mut out = Vec::new();
        let mut error = |message: String| {
            out.push(Problem {
                error: true,
                message,
            })
        };
        if !valid_id(&self.id) {
            error(format!(
                "id `{}`: use lowercase letters, digits and `-`, starting with a letter",
                self.id
            ));
        }
        for (field, value) in [
            ("title", &self.title),
            ("subject", &self.subject),
            ("language", &self.language),
            ("source.file", &self.source.file),
        ] {
            if value.trim().is_empty() {
                error(format!("`{field}` is empty"));
            }
        }
        if self.source.pages == 0 {
            error("`source.pages` must be at least 1".into());
        }
        if self.pages.len() != self.source.pages as usize {
            error(format!(
                "the source has {} page(s) but the book has {}: every source page must be here",
                self.source.pages,
                self.pages.len()
            ));
        }
        for (n, page) in self.pages.iter().enumerate() {
            let expected = n as u32 + 1;
            if page.number != expected {
                error(format!(
                    "page {} is in place {expected}: pages must be numbered 1, 2, 3, … in order",
                    page.number
                ));
                break;
            }
        }
        for page in &self.pages {
            for problem in block_problems(&page.blocks) {
                error(format!("page {}: {problem}", page.number));
            }
            if !(1..=3).contains(&page.columns) {
                error(format!("page {}: columns must be 1, 2 or 3", page.number));
            }
            for block in &page.blocks {
                for text in block_texts(block) {
                    if let Some(problem) = crate::notation::problem(text) {
                        error(format!("page {}: {problem}", page.number));
                    }
                }
                for picture in block_pictures(block) {
                    if picture.description.trim().is_empty() {
                        error(format!(
                            "page {}: a picture needs a description in words",
                            page.number
                        ));
                    }
                    if picture.original.is_some() && picture.image.is_none() {
                        error(format!(
                            "page {}: a picture with an `original` needs an `image` (its redrawing)",
                            page.number
                        ));
                    }
                }
            }
            for image in self.images_of(page) {
                if !safe_path(image) {
                    error(format!(
                        "page {}: picture `{image}` must be a file inside the book's folder",
                        page.number
                    ));
                }
            }
        }
        let numbers: HashSet<u32> = self.pages.iter().map(|p| p.number).collect();
        for entry in &self.outline {
            if !numbers.contains(&entry.page) {
                error(format!(
                    "contents line `{}` points to page {}, which is not in the book",
                    entry.title, entry.page
                ));
            }
            if !(1..=3).contains(&entry.level) {
                error(format!(
                    "contents line `{}`: level must be 1, 2 or 3",
                    entry.title
                ));
            }
        }
        for addition in &self.additions {
            if !numbers.contains(&addition.page) {
                error(format!(
                    "addition `{}` is on page {}, which is not in the book",
                    addition.unit, addition.page
                ));
            }
            if let Some(library) = library {
                match library.get(&addition.unit) {
                    None => error(format!(
                        "addition on page {}: no unit `{}` in the library",
                        addition.page, addition.unit
                    )),
                    Some(unit) if !crate::unit::same_language(&unit.language, &self.language) => {
                        error(format!(
                            "addition on page {}: unit `{}` is in `{}`, the book is in `{}`",
                            addition.page, addition.unit, unit.language, self.language
                        ))
                    }
                    Some(_) => {}
                }
            }
        }
        let (checked, total) = self.checked();
        if self.status == Status::Reviewed && checked < total {
            error(format!(
                "status is `reviewed` but only {checked} of {total} page(s) are checked"
            ));
        }
        for page in &self.pages {
            if page.blocks.is_empty() {
                out.push(Problem {
                    error: false,
                    message: format!(
                        "page {} has no content: add what the source shows (text, a figure, or `blank`)",
                        page.number
                    ),
                });
            }
        }
        out
    }
}

fn block_problems(blocks: &[Block]) -> Vec<String> {
    let mut out = Vec::new();
    for block in blocks {
        match block {
            Block::Heading { level, text } => {
                if !(1..=3).contains(level) {
                    out.push(format!("heading `{text}`: level must be 1, 2 or 3"));
                }
                if text.trim().is_empty() {
                    out.push("a heading is empty".into());
                }
            }
            Block::Paragraph { text } | Block::Note { text } | Block::Footnote { text } => {
                if text.trim().is_empty() {
                    out.push("a text block is empty".into());
                }
            }
            Block::Exercise {
                label,
                text,
                figure,
                parts,
                ..
            } => {
                let name = label.as_deref().unwrap_or("without a number");
                if text.trim().is_empty() && parts.is_empty() && figure.is_none() {
                    out.push(format!("exercise {name} is empty"));
                }
                for part in parts {
                    if part.label.trim().is_empty() {
                        out.push(format!("exercise {name}: a part has no label"));
                    }
                    if part.text.trim().is_empty() && part.figure.is_none() {
                        out.push(format!(
                            "exercise {name}, part {}: needs a text or a figure",
                            part.label
                        ));
                    }
                }
            }
            Block::Figure(_) => {}
            Block::List { items, .. } => {
                if items.is_empty() || items.iter().any(|i| i.trim().is_empty()) {
                    out.push("a list is empty or has an empty item".into());
                }
            }
            Block::Table { rows, .. } => {
                if rows.is_empty() || rows.iter().any(Vec::is_empty) {
                    out.push("a table is empty or has an empty row".into());
                }
            }
            Block::Blank => {
                if blocks.len() > 1 {
                    out.push("`blank` must be the only block on its page".into());
                }
            }
        }
    }
    out
}

/// Every text of a block, for checks, search and tests.
pub fn block_texts(block: &Block) -> Vec<&str> {
    match block {
        Block::Heading { text, .. }
        | Block::Paragraph { text }
        | Block::Note { text }
        | Block::Footnote { text } => vec![text],
        Block::List { items, .. } => items.iter().map(String::as_str).collect(),
        Block::Table { rows, .. } => rows.iter().flatten().map(String::as_str).collect(),
        Block::Figure(picture) => vec![&picture.description],
        Block::Exercise {
            text,
            figure,
            choices,
            parts,
            ..
        } => {
            let mut out = vec![text.as_str()];
            out.extend(figure.iter().map(|f| f.description.as_str()));
            out.extend(choices.iter().map(String::as_str));
            for part in parts {
                out.push(&part.text);
                out.extend(part.figure.iter().map(|f| f.description.as_str()));
            }
            out
        }
        Block::Blank => vec![],
    }
}

/// Every picture of a block.
pub fn block_pictures(block: &Block) -> Vec<&Picture> {
    match block {
        Block::Figure(picture) => vec![picture],
        Block::Exercise { figure, parts, .. } => figure
            .iter()
            .chain(parts.iter().filter_map(|p| p.figure.as_ref()))
            .collect(),
        _ => vec![],
    }
}

/// True for a picture path inside the book's folder: relative, with no `..`.
fn safe_path(path: &str) -> bool {
    let p = Path::new(path);
    !path.is_empty()
        && p.is_relative()
        && p.components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
}

fn valid_id(id: &str) -> bool {
    id.starts_with(|c: char| c.is_ascii_lowercase())
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The textbooks in a folder: each in its own folder as `<id>/book.json`.
/// Folders without a book are skipped.
pub fn load_all(folder: &Path) -> Result<Vec<(PathBuf, Textbook)>> {
    let mut out = Vec::new();
    if !folder.exists() {
        return Ok(out);
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(folder)
        .with_context(|| format!("cannot read {}", folder.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.join(FILE).is_file())
        .collect();
    entries.sort();
    for dir in entries {
        let path = dir.join(FILE);
        let book = Textbook::load(&path)?;
        out.push((path, book));
    }
    Ok(out)
}

/// Finds one textbook by id in a folder.
pub fn find(folder: &Path, id: &str) -> Result<(PathBuf, Textbook)> {
    let path = folder.join(id).join(FILE);
    if !path.is_file() {
        bail!(
            "no textbook `{id}` in {} (expected {})",
            folder.display(),
            path.display()
        );
    }
    let book = Textbook::load(&path)?;
    if book.id != id {
        bail!("{} has the id `{}`, not `{id}`", path.display(), book.id);
    }
    Ok((path, book))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Textbook {
        Textbook {
            id: "math-5".into(),
            title: "Matematik 5".into(),
            subtitle: None,
            subject: "math".into(),
            language: "sv".into(),
            level: Some("4-6".into()),
            status: Status::Draft,
            rights: Rights::Private,
            source: Source {
                kind: SourceKind::Pdf,
                file: "math-5.pdf".into(),
                pages: 2,
                sha256: None,
                credit: vec![],
            },
            outline: vec![Entry {
                title: "Kapitel 1".into(),
                page: 2,
                level: 1,
            }],
            pages: vec![
                Page {
                    number: 1,
                    printed: None,
                    checked: false,
                    image: None,
                    to_check: vec![],
                    columns: 1,
                    blocks: vec![Block::Blank],
                },
                Page {
                    number: 2,
                    printed: Some("1".into()),
                    checked: false,
                    image: None,
                    to_check: vec![],
                    columns: 1,
                    blocks: vec![
                        Block::Heading {
                            level: 1,
                            text: "Kapitel 1".into(),
                        },
                        Block::Paragraph {
                            text: "Text.".into(),
                        },
                    ],
                },
            ],
            additions: vec![],
        }
    }

    #[test]
    fn a_good_book_has_no_errors() {
        let book = sample();
        assert!(
            book.check(None).iter().all(|p| !p.error),
            "{:?}",
            book.check(None)
        );
        let json = serde_json::to_string(&book).unwrap();
        assert_eq!(serde_json::from_str::<Textbook>(&json).unwrap(), book);
    }

    #[test]
    fn every_source_page_must_be_there_in_order() {
        let mut book = sample();
        book.pages.remove(0);
        let problems = book.check(None);
        assert!(
            problems
                .iter()
                .any(|p| p.message.contains("every source page"))
        );
        assert!(problems.iter().any(|p| p.message.contains("in order")));
    }

    #[test]
    fn reviewed_needs_every_page_checked() {
        let mut book = sample();
        book.status = Status::Reviewed;
        book.pages[0].checked = true;
        assert!(
            book.check(None)
                .iter()
                .any(|p| p.error && p.message.contains("1 of 2"))
        );
        book.pages[1].checked = true;
        assert!(book.check(None).iter().all(|p| !p.error));
    }

    #[test]
    fn additions_and_contents_must_point_to_real_pages() {
        let mut book = sample();
        book.outline[0].page = 9;
        book.additions.push(Addition {
            page: 7,
            unit: "math.x".into(),
        });
        let problems = book.check(None);
        assert!(problems.iter().any(|p| p.message.contains("page 9")));
        assert!(problems.iter().any(|p| p.message.contains("page 7")));
    }

    #[test]
    fn math_exercises_and_pictures_are_checked() {
        let mut book = sample();
        book.pages[1].blocks.push(Block::Exercise {
            label: Some("4".into()),
            text: "Beräkna".into(),
            figure: None,
            choices: vec![],
            parts: vec![
                Part {
                    label: "a".into(),
                    text: "$\\frac{19,2}{8$".into(),
                    figure: None,
                },
                Part {
                    label: "b".into(),
                    text: String::new(),
                    figure: Some(Picture {
                        description: "En rektangel".into(),
                        image: Some("../hemlig.jpg".into()),
                        original: None,
                    }),
                },
            ],
        });
        let problems = book.check(None);
        assert!(
            problems.iter().any(|p| p.message.contains("without its")),
            "{problems:?}"
        );
        assert!(
            problems
                .iter()
                .any(|p| p.message.contains("inside the book's folder"))
        );
        assert_eq!(
            book.missing_images(Path::new("/nowhere")),
            Vec::<String>::new(),
            "unsafe paths are never looked up"
        );
    }

    #[test]
    fn empty_pages_are_flagged_for_review() {
        let mut book = sample();
        book.pages[0].blocks.clear();
        let problems = book.check(None);
        assert!(
            problems
                .iter()
                .any(|p| !p.error && p.message.contains("no content"))
        );
    }
}

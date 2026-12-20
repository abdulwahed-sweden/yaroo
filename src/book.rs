//! Books: ordered collections of units, for example a course for one term.
//!
//! A [`Book`] is one JSON file in the `books/` folder. It lists unit ids in
//! sections; it never copies unit content. A unit can be in several books.
//!
//! ```json
//! {
//!   "id": "math.fractions",
//!   "title": "Fractions",
//!   "description": "From equal parts to comparing fractions.",
//!   "sections": [
//!     { "title": "Equal values", "units": ["math.fractions.equivalent"] },
//!     { "title": "Comparing", "units": ["math.fractions.compare"] }
//!   ]
//! }
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::unit::{Level, Library, Problem, Unit, is_valid_id};

/// An ordered collection of units.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    /// Lower-case words joined by dots, like a unit id.
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Language of titles and descriptions, for example `en` or `ar`.
    #[serde(default = "default_language")]
    pub language: String,
    pub sections: Vec<Section>,
}

fn default_language() -> String {
    "en".to_owned()
}

/// A titled part of a book with units in teaching order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub title: String,
    pub units: Vec<String>,
}

impl Book {
    /// Unit ids in teaching order.
    pub fn unit_ids(&self) -> impl Iterator<Item = &str> {
        self.sections
            .iter()
            .flat_map(|s| s.units.iter().map(String::as_str))
    }

    /// The book's units in teaching order. Ids not in the library are left out
    /// (`yaroo validate` reports them).
    pub fn units<'a>(&self, library: &'a Library) -> Vec<&'a Unit> {
        self.unit_ids().filter_map(|id| library.get(id)).collect()
    }

    /// Whether the book's titles are written right to left.
    pub fn is_right_to_left(&self) -> bool {
        let primary = self.language.split('-').next().unwrap_or_default();
        matches!(primary, "ar" | "he" | "fa" | "ur" | "ps" | "ckb" | "yi")
    }
}

/// All books in a folder (default `books/`), sorted by id.
#[derive(Debug, Clone, Default)]
pub struct Shelf {
    pub books: Vec<Book>,
    /// Where each book was read from, by book id.
    pub paths: BTreeMap<String, PathBuf>,
}

impl Shelf {
    /// Reads every `*.json` file in `dir`. A missing folder is an empty shelf:
    /// books are optional.
    pub fn load(dir: &Path) -> Result<Self> {
        let mut shelf = Self::default();
        if !dir.is_dir() {
            return Ok(shelf);
        }
        let mut files: Vec<PathBuf> = fs::read_dir(dir)
            .with_context(|| format!("cannot read {}", dir.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .collect();
        files.sort();
        for path in files {
            let text = fs::read_to_string(&path)
                .with_context(|| format!("cannot read {}", path.display()))?;
            let book: Book = serde_json::from_str(&text)
                .with_context(|| format!("{} is not a valid book", path.display()))?;
            if let Some(previous) = shelf.paths.get(&book.id) {
                bail!(
                    "book id `{}` is used by both {} and {}",
                    book.id,
                    previous.display(),
                    path.display()
                );
            }
            shelf.paths.insert(book.id.clone(), path);
            shelf.books.push(book);
        }
        shelf.books.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(shelf)
    }

    /// Finds a book by id, with a helpful error.
    pub fn find(&self, id: &str) -> Result<&Book> {
        self.books
            .iter()
            .find(|b| b.id == id)
            .with_context(|| format!("no book with id `{id}` (run `yaroo book list` to see them)"))
    }
}

/// Checks every book against the library.
pub fn validate(shelf: &Shelf, library: &Library) -> Vec<Problem> {
    let mut problems = Vec::new();
    for book in &shelf.books {
        let mut report = |level, message: String| {
            problems.push(Problem {
                level,
                unit: format!("book {}", book.id),
                message,
            });
        };
        if !is_valid_id(&book.id) {
            report(
                Level::Error,
                "id must be lower-case words separated by dots, for example `math.fractions`"
                    .to_owned(),
            );
        }
        if let Some(path) = shelf.paths.get(&book.id) {
            let expected = format!("{}.json", book.id);
            if path.file_name().and_then(|n| n.to_str()) != Some(expected.as_str()) {
                report(Level::Error, format!("file should be named `{expected}`"));
            }
        }
        if book.title.trim().is_empty() {
            report(Level::Error, "`title` must not be empty".to_owned());
        }
        if book.sections.is_empty() {
            report(Level::Error, "a book needs at least one section".to_owned());
        }
        let mut seen = BTreeSet::new();
        for (n, section) in book.sections.iter().enumerate() {
            if section.title.trim().is_empty() {
                report(Level::Error, format!("section {} has no title", n + 1));
            }
            if section.units.is_empty() {
                report(Level::Error, format!("section {} has no units", n + 1));
            }
            for id in &section.units {
                if library.get(id).is_none() {
                    report(Level::Error, format!("unit `{id}` is not in the library"));
                }
                if !seen.insert(id.as_str()) {
                    report(Level::Error, format!("unit `{id}` appears more than once"));
                }
            }
        }
        // A unit should come after the prerequisites that are in the same book.
        // First place each unit appears (a duplicate is reported above).
        let mut position: BTreeMap<&str, usize> = BTreeMap::new();
        for (i, id) in book.unit_ids().enumerate() {
            position.entry(id).or_insert(i);
        }
        for (id, &at) in &position {
            let Some(unit) = library.get(id) else {
                continue;
            };
            for prerequisite in &unit.prerequisites {
                if position.get(prerequisite.as_str()).is_some_and(|&p| p > at) {
                    report(
                        Level::Warning,
                        format!("unit `{id}` comes before its prerequisite `{prerequisite}`"),
                    );
                }
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(id: &str, prerequisites: &[&str]) -> Unit {
        let mut unit: Unit = serde_json::from_str(
            r#"{ "id": "x.y", "title": "T", "subject": "s", "objective": "O.",
                 "success_criteria": [{ "id": "c1", "statement": "S." }],
                 "stages": [{ "kind": "assessment", "items": [
                   { "kind": "question", "prompt": "?", "answer": { "kind": "number", "value": 1 } } ] }] }"#,
        )
        .unwrap();
        unit.id = id.into();
        unit.prerequisites = prerequisites.iter().map(|p| (*p).to_owned()).collect();
        unit
    }

    #[test]
    fn books_are_checked_against_the_library() {
        let library = Library {
            units: vec![unit("a.one", &[]), unit("a.two", &["a.one"])],
            paths: BTreeMap::new(),
        };
        let book = |sections: Vec<Section>| Shelf {
            books: vec![Book {
                id: "a.book".into(),
                title: "Book".into(),
                description: None,
                language: "en".into(),
                sections,
            }],
            paths: BTreeMap::new(),
        };
        let section = |units: &[&str]| Section {
            title: "S".into(),
            units: units.iter().map(|u| (*u).to_owned()).collect(),
        };

        assert_eq!(
            validate(&book(vec![section(&["a.one", "a.two"])]), &library),
            vec![]
        );
        assert_eq!(
            book(vec![section(&["a.one"]), section(&["a.two"])]).books[0]
                .units(&library)
                .len(),
            2
        );

        let messages = |shelf: Shelf| -> Vec<String> {
            validate(&shelf, &library)
                .into_iter()
                .map(|p| p.message)
                .collect()
        };
        let found = messages(book(vec![section(&["a.two", "a.one", "a.one", "a.three"])]));
        assert!(
            found
                .iter()
                .any(|m| m.contains("comes before its prerequisite"))
        );
        assert!(found.iter().any(|m| m.contains("appears more than once")));
        assert!(
            found
                .iter()
                .any(|m| m.contains("`a.three` is not in the library"))
        );
        assert!(
            messages(book(vec![]))
                .iter()
                .any(|m| m.contains("at least one section"))
        );
    }
}

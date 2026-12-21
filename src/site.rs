//! The offline library site: every unit and book as plain HTML files in one
//! folder, linked together with relative links.
//!
//! Languages are kept apart. When the library has lessons in several
//! languages, the front page only asks for the language, and each language
//! has its own library page with only its own books and lessons:
//!
//! ```text
//! site/
//!   index.html              choose a language (or, with one language, the library)
//!   library/<language>.html the books and lessons of one language
//!   books/<book id>.html    a book's sections, units in order
//!   units/<unit id>.html    the same page as `yaroo export`, with a link back
//! ```
//!
//! Every page uses the words of its own language (see [`crate::phrases`]).
//! `yaroo site --only sv` builds a site with one language only.
//!
//! Every page carries its own styles, so the folder works from a USB stick,
//! a zip file or any simple web host, without internet.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::book::{Book, Shelf};
use crate::export::{self, STYLE, attr, inline, text};
use crate::phrases::{Phrases, fill};
use crate::unit::{Library, Unit, is_right_to_left_language, same_language};

/// One file of the site: a path relative to the site folder and its content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteFile {
    pub path: String,
    pub content: String,
}

/// Builds every page of the site, with an English front page.
pub fn build(title: &str, library: &Library, shelf: &Shelf) -> Vec<SiteFile> {
    build_in("en", title, library, shelf)
}

/// Builds every page of the site. `language` is the language of the front
/// page's words when it asks for a language.
pub fn build_in(language: &str, title: &str, library: &Library, shelf: &Shelf) -> Vec<SiteFile> {
    let mut languages = library.languages();
    for book in &shelf.books {
        let primary = primary(&book.language);
        if !languages.contains(&primary) {
            languages.push(primary);
        }
    }
    languages.sort();
    let single = languages.len() <= 1;
    // From a page one folder down (books/, units/, library/) to its library.
    let home = |language: &str| {
        if single {
            "../index.html".to_owned()
        } else {
            format!("../library/{}.html", primary(language))
        }
    };

    let mut files = Vec::new();
    if single {
        let only = languages.first().map_or("en", String::as_str);
        let units: Vec<&Unit> = library.units.iter().collect();
        let books: Vec<&Book> = shelf.books.iter().collect();
        files.push(SiteFile {
            path: "index.html".to_owned(),
            content: library_page(only, title, "", None, &units, &books, library),
        });
    } else {
        files.push(SiteFile {
            path: "index.html".to_owned(),
            content: choose_page(language, title, &languages, library, shelf),
        });
        for each in &languages {
            let units = library.in_language(each);
            let books: Vec<&Book> = shelf
                .books
                .iter()
                .filter(|b| same_language(&b.language, each))
                .collect();
            files.push(SiteFile {
                path: format!("library/{each}.html"),
                content: library_page(
                    each,
                    title,
                    "../",
                    Some("../index.html"),
                    &units,
                    &books,
                    library,
                ),
            });
        }
    }
    for book in &shelf.books {
        files.push(SiteFile {
            path: format!("books/{}.html", book.id),
            content: book_page(book, library, &home(&book.language)),
        });
    }
    for unit in &library.units {
        let link = home(&unit.language);
        files.push(SiteFile {
            path: format!("units/{}.html", unit.id),
            content: export::build_with_link(
                unit,
                Some((&link, Phrases::for_language(&unit.language).back_to_library)),
            ),
        });
    }
    files
}

/// Builds a site with only the books and units in `language`.
pub fn build_only(language: &str, title: &str, library: &Library, shelf: &Shelf) -> Vec<SiteFile> {
    let library = Library {
        units: library.in_language(language).into_iter().cloned().collect(),
        paths: BTreeMap::new(),
    };
    let shelf = Shelf {
        books: shelf
            .books
            .iter()
            .filter(|b| same_language(&b.language, language))
            .cloned()
            .collect(),
        paths: BTreeMap::new(),
    };
    build_in(language, title, &library, &shelf)
}

fn primary(language: &str) -> String {
    language
        .split(['-', '_'])
        .next()
        .unwrap_or("")
        .to_lowercase()
}

/// Writes the site into `dir`. Files with the same names are replaced; other
/// files in the folder are left alone.
pub fn write(dir: &Path, files: &[SiteFile]) -> Result<PathBuf> {
    for file in files {
        let path = dir.join(&file.path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("cannot create {}", parent.display()))?;
        }
        fs::write(&path, &file.content)
            .with_context(|| format!("cannot write {}", path.display()))?;
    }
    Ok(dir.join("index.html"))
}

fn page_start(html: &mut String, title: &str, language: &str, rtl: bool) -> std::fmt::Result {
    let dir = if rtl { "rtl" } else { "ltr" };
    writeln!(html, "<!DOCTYPE html>")?;
    writeln!(html, "<html lang=\"{}\" dir=\"{dir}\">", attr(language))?;
    writeln!(html, "<head>\n<meta charset=\"utf-8\">")?;
    writeln!(
        html,
        "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">"
    )?;
    writeln!(
        html,
        "<meta name=\"generator\" content=\"Yaroo {}\">",
        env!("CARGO_PKG_VERSION")
    )?;
    writeln!(html, "<title>{}</title>", text(title))?;
    writeln!(html, "<style>{STYLE}</style>\n</head>\n<body>\n<main>")
}

fn page_end(html: &mut String, say: &Phrases) -> std::fmt::Result {
    writeln!(html, "<footer>{}</footer>", text(say.site_footer))?;
    writeln!(html, "</main>\n</body>\n</html>")
}

/// The front page of a library with several languages: one link per
/// language, each named in its own language.
fn choose_page(
    language: &str,
    title: &str,
    languages: &[String],
    library: &Library,
    shelf: &Shelf,
) -> String {
    let say = Phrases::for_language(language);
    let mut html = String::new();
    let _ = (|| -> std::fmt::Result {
        page_start(
            &mut html,
            title,
            language,
            is_right_to_left_language(language),
        )?;
        writeln!(html, "<header><h1>{}</h1>", text(title))?;
        writeln!(
            html,
            "<p class=\"summary\">{}</p></header>",
            text(say.choose_language)
        )?;
        writeln!(
            html,
            "<section class=\"stage\"><ul class=\"list languages\">"
        )?;
        for each in languages {
            let words = Phrases::for_language(each);
            let name = if Phrases::has_language(each) {
                words.language_name.to_owned()
            } else {
                each.clone()
            };
            let books = shelf
                .books
                .iter()
                .filter(|b| same_language(&b.language, each))
                .count();
            let units = library.in_language(each).len();
            let dir = if is_right_to_left_language(each) {
                "rtl"
            } else {
                "ltr"
            };
            writeln!(
                html,
                "<li lang=\"{each}\" dir=\"{dir}\"><a href=\"library/{each}.html\">{}</a><span class=\"note\">{} · {}</span></li>",
                text(&name),
                words.books_count(books),
                words.units(units)
            )?;
        }
        writeln!(html, "</ul></section>")?;
        page_end(&mut html, say)
    })();
    html
}

/// The books and units of one language. `root` leads from this page to the
/// site folder; `up` is a link back to the language choice, if any.
fn library_page(
    language: &str,
    title: &str,
    root: &str,
    up: Option<&str>,
    units: &[&Unit],
    books: &[&Book],
    library: &Library,
) -> String {
    let say = Phrases::for_language(language);
    let mut html = String::new();
    let _ = (|| -> std::fmt::Result {
        page_start(
            &mut html,
            title,
            language,
            is_right_to_left_language(language),
        )?;
        if let Some(up) = up {
            writeln!(
                html,
                "<nav><a href=\"{}\">{}</a></nav>",
                attr(up),
                text(say.all_languages)
            )?;
        }
        writeln!(html, "<header><h1>{}</h1>", text(title))?;
        writeln!(
            html,
            "<p class=\"summary\">{} · {}</p></header>",
            say.books_count(books.len()),
            say.units(units.len())
        )?;

        if !books.is_empty() {
            writeln!(
                html,
                "<section class=\"stage\"><h2>{}</h2><ul class=\"list\">",
                text(say.books)
            )?;
            for book in books {
                writeln!(
                    html,
                    "<li><a href=\"{root}books/{}.html\">{}</a><span class=\"note\">{}{}</span></li>",
                    attr(&book.id),
                    text(&book.title),
                    book.description
                        .as_deref()
                        .map(|d| format!("{} · ", inline(d)))
                        .unwrap_or_default(),
                    say.units(book.units(library).len())
                )?;
            }
            writeln!(html, "</ul></section>")?;
        }

        let mut by_subject: BTreeMap<&str, Vec<&Unit>> = BTreeMap::new();
        for unit in units {
            by_subject
                .entry(unit.subject.as_str())
                .or_default()
                .push(unit);
        }
        for (subject, units) in by_subject {
            writeln!(
                html,
                "<section class=\"stage\"><h2>{}</h2><ul class=\"list\">",
                text(&say.subject(subject))
            )?;
            for unit in units {
                let mut note = Vec::new();
                if let Some(level) = &unit.level {
                    note.push(fill(say.level, &[&text(level)]));
                }
                if let Some(version) = &unit.version {
                    note.push(fill(say.version, &[&text(version)]));
                }
                note.push(inline(&unit.objective));
                writeln!(
                    html,
                    "<li><a href=\"{root}units/{}.html\">{}</a><span class=\"note\">{}</span></li>",
                    attr(&unit.id),
                    text(&unit.title),
                    note.join(" · ")
                )?;
            }
            writeln!(html, "</ul></section>")?;
        }
        page_end(&mut html, say)
    })();
    html
}

fn book_page(book: &Book, library: &Library, home: &str) -> String {
    let say = Phrases::for_language(&book.language);
    let mut html = String::new();
    let _ = (|| -> std::fmt::Result {
        page_start(
            &mut html,
            &book.title,
            &book.language,
            book.is_right_to_left(),
        )?;
        writeln!(
            html,
            "<nav><a href=\"{}\">{}</a></nav>",
            attr(home),
            text(say.back_to_library)
        )?;
        writeln!(html, "<header><h1>{}</h1>", text(&book.title))?;
        if let Some(description) = &book.description {
            writeln!(html, "<p class=\"objective\">{}</p>", inline(description))?;
        }
        writeln!(html, "</header>")?;
        let mut n = 0;
        for section in &book.sections {
            writeln!(
                html,
                "<section class=\"stage\"><h2>{}</h2><ul class=\"list\">",
                text(&section.title)
            )?;
            for id in &section.units {
                let Some(unit) = library.get(id) else {
                    continue;
                };
                n += 1;
                writeln!(
                    html,
                    "<li>{n}. <a href=\"../units/{}.html\">{}</a><span class=\"note\">{}</span></li>",
                    attr(&unit.id),
                    text(&unit.title),
                    inline(&unit.objective)
                )?;
            }
            writeln!(html, "</ul></section>")?;
        }
        page_end(&mut html, say)
    })();
    html
}

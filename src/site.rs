//! The offline library site: every unit and book as plain HTML files in one
//! folder, linked together with relative links.
//!
//! ```text
//! site/
//!   index.html              books and all units
//!   books/<book id>.html    a book's sections, units in order
//!   units/<unit id>.html    the same page as `yaroo export`, with a link back
//! ```
//!
//! Unit and book pages use the words of their own language (see
//! [`crate::phrases`]); the front page uses the language chosen for the site.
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
use crate::unit::Library;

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

/// Builds every page of the site, with the front page in `language`.
pub fn build_in(language: &str, title: &str, library: &Library, shelf: &Shelf) -> Vec<SiteFile> {
    let mut files = vec![SiteFile {
        path: "index.html".to_owned(),
        content: index_page(language, title, library, shelf),
    }];
    for book in &shelf.books {
        files.push(SiteFile {
            path: format!("books/{}.html", book.id),
            content: book_page(book, library),
        });
    }
    for unit in &library.units {
        files.push(SiteFile {
            path: format!("units/{}.html", unit.id),
            content: export::build_with_link(
                unit,
                Some((
                    "../index.html",
                    Phrases::for_language(&unit.language).back_to_library,
                )),
            ),
        });
    }
    files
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

fn index_page(language: &str, title: &str, library: &Library, shelf: &Shelf) -> String {
    let say = Phrases::for_language(language);
    let rtl = crate::unit::is_right_to_left_language(language);
    let mut html = String::new();
    let _ = (|| -> std::fmt::Result {
        page_start(&mut html, title, language, rtl)?;
        writeln!(html, "<header><h1>{}</h1>", text(title))?;
        writeln!(
            html,
            "<p class=\"summary\">{} · {}</p></header>",
            say.books_count(shelf.books.len()),
            say.units(library.units.len())
        )?;

        if !shelf.books.is_empty() {
            writeln!(
                html,
                "<section class=\"stage\"><h2>{}</h2><ul class=\"list\">",
                text(say.books)
            )?;
            for book in &shelf.books {
                writeln!(
                    html,
                    "<li><a href=\"books/{}.html\">{}</a><span class=\"note\">{}{}</span></li>",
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

        let mut by_subject: BTreeMap<&str, Vec<&crate::unit::Unit>> = BTreeMap::new();
        for unit in &library.units {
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
                    "<li><a href=\"units/{}.html\">{}</a><span class=\"note\">{}</span></li>",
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

fn book_page(book: &Book, library: &Library) -> String {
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
            "<nav><a href=\"../index.html\">{}</a></nav>",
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

//! Book reconstruction: a first draft of a textbook from its PDF.
//!
//! Yaroo reads the PDF with Poppler's `pdftotext`, a program that must be
//! installed on this computer (see the user guide); `pdfinfo`, if there,
//! gives the PDF's title. Each PDF page becomes one page of the textbook,
//! with the same number. The text is split into paragraphs at blank lines
//! and at lines that end a sentence; lines that start with a bullet become a
//! list. Nothing else is guessed: headings, exercises, figures and tables are
//! marked by the person who reviews the draft, page by page, against the
//! source.
//!
//! The draft is always `draft` and `private`. Yaroo never overwrites a
//! textbook that is already there, so reviewed work cannot be lost by
//! importing again.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};

use crate::textbook::{Block, Page, Rights, Source, SourceKind, Status, Textbook};

/// What the person importing tells Yaroo about the book.
#[derive(Debug, Clone)]
pub struct About {
    pub id: String,
    pub title: Option<String>,
    pub subject: String,
    pub language: String,
    pub level: Option<String>,
}

/// Makes a draft textbook from a PDF file.
pub fn from_pdf(pdf: &Path, about: &About) -> Result<Textbook> {
    let bytes = fs::read(pdf).with_context(|| format!("cannot read {}", pdf.display()))?;
    let text = run(
        "pdftotext",
        &[
            "-enc".as_ref(),
            "UTF-8".as_ref(),
            pdf.as_os_str(),
            "-".as_ref(),
        ],
    )?;
    // pdftotext ends every page with a form feed, also empty ones.
    let pages = text.matches('\u{c}').count() as u32;
    if pages == 0 {
        bail!("pdftotext found no pages in {}", pdf.display());
    }
    // The PDF's own title, when `pdfinfo` is there too (it is optional).
    let pdf_title = run("pdfinfo", &[pdf.as_os_str()]).ok().and_then(|info| {
        info.lines()
            .find_map(|l| l.strip_prefix("Title:"))
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
    });
    let file = pdf
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let title = about
        .title
        .clone()
        .or(pdf_title)
        .unwrap_or_else(|| about.id.clone());
    Ok(draft(about, title, file, pages, sha256(&bytes), &text))
}

/// Builds the draft from the text of every page, separated by form feeds as
/// `pdftotext` writes it.
pub fn draft(
    about: &About,
    title: String,
    file: String,
    pages: u32,
    sha256: String,
    text: &str,
) -> Textbook {
    let mut texts: Vec<&str> = text.split('\u{c}').collect();
    // pdftotext ends every page with a form feed, so the last piece is empty.
    texts.resize(pages as usize, "");
    Textbook {
        id: about.id.clone(),
        title,
        subtitle: None,
        subject: about.subject.clone(),
        language: about.language.clone(),
        level: about.level.clone(),
        status: Status::Draft,
        rights: Rights::Private,
        source: Source {
            kind: SourceKind::Pdf,
            file,
            pages,
            sha256: Some(sha256),
            credit: vec![],
        },
        outline: vec![],
        pages: texts
            .iter()
            .enumerate()
            .map(|(n, t)| Page {
                number: n as u32 + 1,
                printed: None,
                checked: false,
                image: None,
                to_check: vec![],
                blocks: blocks(t),
            })
            .collect(),
        additions: vec![],
    }
}

/// Splits a page's text into paragraphs and bullet lists. A paragraph ends
/// at a blank line, or at a line that ends a sentence (`.`, `?`, `!`, `:`);
/// lines that start with a bullet become a list.
pub fn blocks(text: &str) -> Vec<Block> {
    let mut out = Vec::new();
    let mut lines: Vec<&str> = Vec::new();
    let mut items: Vec<String> = Vec::new();
    let flush_paragraph = |lines: &mut Vec<&str>, out: &mut Vec<Block>| {
        if !lines.is_empty() {
            out.push(Block::Paragraph { text: join(lines) });
            lines.clear();
        }
    };
    let flush_list = |items: &mut Vec<String>, out: &mut Vec<Block>| {
        if !items.is_empty() {
            out.push(Block::List {
                items: std::mem::take(items),
                ordered: false,
            });
        }
    };
    for line in text.lines().map(str::trim) {
        if line.is_empty() {
            flush_paragraph(&mut lines, &mut out);
            flush_list(&mut items, &mut out);
        } else if let Some(item) = bullet(line) {
            flush_paragraph(&mut lines, &mut out);
            items.push(item);
        } else {
            flush_list(&mut items, &mut out);
            lines.push(line);
            if line.ends_with(['.', '?', '!', ':', '؟']) {
                flush_paragraph(&mut lines, &mut out);
            }
        }
    }
    flush_paragraph(&mut lines, &mut out);
    flush_list(&mut items, &mut out);
    out
}

/// The text after a bullet, if the line starts with one.
fn bullet(line: &str) -> Option<String> {
    let rest = line.strip_prefix(['•', '●', '▪', '◦', '–', '-', '*', '·'])?;
    rest.starts_with(' ').then(|| rest.trim().to_owned())
}

/// Joins the lines of a paragraph. A word broken with `-` at the end of a
/// line is joined without a space, keeping the hyphen for the reviewer.
fn join(lines: &[&str]) -> String {
    let mut out = String::new();
    for line in lines {
        if !out.is_empty() && !out.ends_with('-') {
            out.push(' ');
        }
        out.push_str(line);
    }
    out
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// SHA-256 of a file, to compare with `source.sha256`.
pub fn file_sha256(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
    Ok(sha256(&bytes))
}

fn run(program: &str, args: &[&std::ffi::OsStr]) -> Result<String> {
    let output = Command::new(program).args(args).output().map_err(|_| {
        anyhow::anyhow!(
            "`{program}` is not installed. Install Poppler: `sudo apt install poppler-utils` \
             (Linux), `brew install poppler` (macOS) or see the user guide (Windows)"
        )
    })?;
    if !output.status.success() {
        bail!(
            "`{program}` could not read the file: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn about() -> About {
        About {
            id: "math-5".into(),
            title: None,
            subject: "math".into(),
            language: "sv".into(),
            level: None,
        }
    }

    #[test]
    fn one_page_per_source_page_and_nothing_guessed() {
        let text = "Kapitel 1\n\nEtt decimal-\ntal har\nen decimal.\n• ett\n• två\nSlut. Nu\nny rad.\n\u{c}\u{c}Sista\n\u{c}";
        let book = draft(&about(), "M".into(), "m.pdf".into(), 3, "ab".into(), text);
        assert_eq!(book.pages.len(), 3);
        assert_eq!(book.status, Status::Draft);
        assert_eq!(book.rights, Rights::Private);
        assert_eq!(
            book.pages[0].blocks,
            vec![
                Block::Paragraph {
                    text: "Kapitel 1".into()
                },
                Block::Paragraph {
                    text: "Ett decimal-tal har en decimal.".into()
                },
                Block::List {
                    items: vec!["ett".into(), "två".into()],
                    ordered: false
                },
                Block::Paragraph {
                    text: "Slut. Nu ny rad.".into()
                },
            ]
        );
        assert!(book.pages[1].blocks.is_empty(), "an empty page stays empty");
        assert_eq!(book.pages[2].number, 3);
        assert!(book.check(None).iter().all(|p| !p.error));
    }

    #[test]
    fn a_dash_needs_a_space_to_be_a_bullet() {
        assert_eq!(bullet("– punkt"), Some("punkt".into()));
        assert_eq!(bullet("–5 grader"), None);
    }
}

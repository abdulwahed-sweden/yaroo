//! Book reconstruction: a first draft of a textbook from its PDF, or from
//! photos of its pages.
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
//! Photos of a printed book give a draft with one empty page per photo, in
//! the order of the file names, each with its photo: a person writes the
//! text from the photo. From a PDF, `pdftoppm` can also save a picture of
//! every page, so each page can be compared with its original in the
//! reader.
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

/// The kinds of picture a page photo may be.
const PHOTO_TYPES: [&str; 4] = ["jpg", "jpeg", "png", "webp"];

/// Makes a draft textbook from a folder of page photos, one page per photo
/// in the order of the file names. The photos are copied into the book's
/// `pages` folder; the pages have no text yet.
pub fn from_photos(photos: &Path, about: &About, book: &Path) -> Result<Textbook> {
    let mut names: Vec<String> = fs::read_dir(photos)
        .with_context(|| format!("cannot read {}", photos.display()))?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| is_photo(n))
        .collect();
    names.sort();
    if names.is_empty() {
        bail!(
            "{} has no photos ({})",
            photos.display(),
            PHOTO_TYPES.join(", ")
        );
    }
    let target = book.join("pages");
    fs::create_dir_all(&target)?;
    for name in &names {
        let to = target.join(name);
        if to.exists() {
            bail!(
                "{} already exists; Yaroo does not overwrite it",
                to.display()
            );
        }
        fs::copy(photos.join(name), &to).with_context(|| format!("cannot copy {name}"))?;
    }
    let file = photos
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "photos".into());
    let pages = names.len() as u32;
    let mut draft = draft(
        about,
        about.title.clone().unwrap_or_else(|| about.id.clone()),
        file,
        pages,
        String::new(),
        "",
    );
    draft.source.kind = SourceKind::Photos;
    draft.source.sha256 = None;
    for (page, name) in draft.pages.iter_mut().zip(&names) {
        page.image = Some(format!("pages/{name}"));
    }
    Ok(draft)
}

fn is_photo(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    !lower.starts_with('.')
        && PHOTO_TYPES
            .iter()
            .any(|t| lower.ends_with(&format!(".{t}")))
}

/// Saves a picture of every PDF page in the book's `pages` folder with
/// Poppler's `pdftoppm` (JPEG, at most 1200 pixels high) and sets each
/// page's `image`.
pub fn add_page_images(book: &mut Textbook, pdf: &Path, folder: &Path) -> Result<()> {
    let target = folder.join("pages");
    fs::create_dir_all(&target)?;
    let prefix = target.join("page");
    run(
        "pdftoppm",
        &[
            "-jpeg".as_ref(),
            "-jpegopt".as_ref(),
            "quality=80".as_ref(),
            "-scale-to".as_ref(),
            "1200".as_ref(),
            pdf.as_os_str(),
            prefix.as_os_str(),
        ],
    )?;
    let mut names: Vec<String> = fs::read_dir(&target)?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("page-") && n.ends_with(".jpg"))
        .collect();
    // pdftoppm pads the numbers to the same width, so names sort in order.
    names.sort();
    if names.len() != book.pages.len() {
        bail!(
            "pdftoppm made {} pictures for {} pages",
            names.len(),
            book.pages.len()
        );
    }
    for (page, name) in book.pages.iter_mut().zip(names) {
        page.image = Some(format!("pages/{name}"));
    }
    Ok(())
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
                columns: 1,
                blocks: blocks(&clean(t)),
            })
            .collect(),
        additions: vec![],
    }
}

/// Repairs what PDF text often does to Arabic: letters stored in their
/// "presentation forms" (one code for each shape, and single codes for
/// pairs such as لم or شر) become ordinary letters, and invisible
/// direction marks are taken out. Nothing else is changed: other text,
/// superscripts and fractions included, stays as it is.
pub fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            // Direction marks and embeddings (LRM, RLM, LRE … PDF, LRI … PDI).
            '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => {}
            // Arabic presentation forms A and B.
            '\u{fb50}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}' => {
                unicode_normalization::char::decompose_compatible(c, |d| out.push(d));
            }
            _ => out.push(c),
        }
    }
    out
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
    fn photos_become_empty_pages_in_name_order() {
        let dir = tempfile::tempdir().unwrap();
        let photos = dir.path().join("foton");
        fs::create_dir(&photos).unwrap();
        for name in ["02.jpg", "01.JPG", "10.png", "notes.txt", ".hidden.jpg"] {
            fs::write(photos.join(name), b"x").unwrap();
        }
        let book_folder = dir.path().join("math-5");
        let book = from_photos(&photos, &about(), &book_folder).unwrap();
        assert_eq!(book.source.kind, SourceKind::Photos);
        assert_eq!(book.source.file, "foton");
        assert_eq!(book.source.pages, 3);
        assert_eq!(book.source.sha256, None);
        let images: Vec<_> = book
            .pages
            .iter()
            .map(|p| p.image.clone().unwrap())
            .collect();
        assert_eq!(images, ["pages/01.JPG", "pages/02.jpg", "pages/10.png"]);
        assert!(book.pages.iter().all(|p| p.blocks.is_empty() && !p.checked));
        assert!(book_folder.join("pages/10.png").exists());
        assert!(book.check(None).iter().all(|p| !p.error));
        assert!(book.missing_images(&book_folder).is_empty());
        // Never overwrites a photo that is already there.
        assert!(from_photos(&photos, &about(), &book_folder).is_err());
    }

    #[test]
    fn arabic_presentation_forms_become_letters() {
        // As pdftotext gives them: "المبحث الثاني: التشريع على" in shapes.
        let raw = "\u{202b}اﳌﺒﺤﺚ اﻟﺜﺎﲏ\u{202a}: اﻟﺘﴩﻳﻊ ﻋﲆ\u{202c}";
        assert_eq!(clean(raw), "المبحث الثاني: التشريع على");
        // Everything else stays: superscripts, fractions, Swedish.
        assert_eq!(clean("3² och ½ – å"), "3² och ½ – å");
    }

    #[test]
    fn a_dash_needs_a_space_to_be_a_bullet() {
        assert_eq!(bullet("– punkt"), Some("punkt".into()));
        assert_eq!(bullet("–5 grader"), None);
    }
}

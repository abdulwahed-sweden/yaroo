//! Book reconstruction and the AI Book, from the sample PDF to the reader.

use std::path::{Path, PathBuf};
use std::process::Command;

use yaroo::aibook;
use yaroo::textbook::{Block, Rights, Status, Textbook};
use yaroo::unit::Library;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn library() -> Library {
    Library::load(&root().join("units")).unwrap()
}

fn example() -> Textbook {
    Textbook::load(&root().join("examples/textbooks/exempelbok/book.json")).unwrap()
}

/// Runs `yaroo` with a textbooks folder; returns success, stdout and stderr.
fn yaroo(textbooks: &Path, args: &[&str]) -> (bool, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_yaroo"))
        .current_dir(root())
        .arg("--textbooks")
        .arg(textbooks)
        .args(args)
        .output()
        .unwrap();
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

fn has_poppler() -> bool {
    Command::new("pdftotext").arg("-v").output().is_ok()
}

#[test]
fn a_pdf_becomes_a_draft_with_every_page_and_is_never_overwritten() {
    if !has_poppler() {
        eprintln!("skipped: pdftotext is not installed");
        return;
    }
    let folder = tempfile::tempdir().unwrap();
    let pdf = root().join("tests/fixtures/exempelbok.pdf");
    let pdf = pdf.to_str().unwrap();
    let import = [
        "textbook",
        "import",
        pdf,
        "--id",
        "exempelbok",
        "--subject",
        "math",
        "--language",
        "sv",
    ];
    let (ok, out, err) = yaroo(folder.path(), &import);
    assert!(ok, "{err}");
    assert!(out.contains("5 pages, 2 without text"), "{out}");
    let draft = Textbook::load(&folder.path().join("exempelbok/book.json")).unwrap();
    assert_eq!(draft.status, Status::Draft);
    assert_eq!(draft.rights, Rights::Private);
    assert_eq!(draft.pages.len(), 5);
    assert_eq!(draft.source.sha256, example().source.sha256);
    let text = serde_json::to_string(&draft.pages[3]).unwrap();
    assert!(
        text.contains("Vilket tal är störst, 0,5 eller 0,45?"),
        "{text}"
    );
    assert!(
        draft.pages[3]
            .blocks
            .iter()
            .all(|b| matches!(b, Block::Paragraph { .. } | Block::List { .. })),
        "a draft guesses no headings or exercises"
    );

    // Importing again must not replace the work.
    let (ok, _, err) = yaroo(folder.path(), &import);
    assert!(!ok);
    assert!(err.contains("never overwrites"), "{err}");

    let (ok, out, err) = yaroo(
        folder.path(),
        &["textbook", "check", "exempelbok", "--source", pdf],
    );
    assert!(ok, "{err}");
    assert!(out.contains("same fingerprint"), "{out}");
    assert!(err.contains("page 2 has no content"), "{err}");
}

#[test]
fn the_reviewed_example_is_complete_and_checked() {
    let book = example();
    let problems = book.check(Some(&library()));
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(book.status, Status::Reviewed);
    assert_eq!(book.checked(), (5, 5));
}

#[test]
fn the_reader_keeps_every_word_of_the_book_and_marks_additions() {
    let book = example();
    let library = library();
    let html = aibook::reader(&book, &library);
    let md = aibook::markdown(&book, &library);
    for page in &book.pages {
        assert!(html.contains(&format!("id=\"p-{}\"", page.number)));
        for block in &page.blocks {
            let words: Vec<String> = match block {
                Block::Heading { text, .. }
                | Block::Paragraph { text }
                | Block::Note { text }
                | Block::Footnote { text }
                | Block::Exercise { text, .. } => vec![text.clone()],
                Block::Figure { description } => vec![description.clone()],
                Block::List { items, .. } => items.clone(),
                Block::Table { rows } => rows.concat(),
                Block::Blank => vec![],
            };
            for w in words {
                assert!(html.contains(&w), "the reader lost: {w}");
                assert!(md.contains(&w), "the Markdown lost: {w}");
            }
        }
    }
    assert!(html.contains("Sida 4 · tryckt sida 1"));
    assert!(html.contains("<strong>Tillagt av Yaroo</strong>"));
    assert!(html.contains("href=\"units/math.place-value.decimals.sv.html\""));
    assert!(html.contains("<html lang=\"sv\" dir=\"ltr\">"));
    assert!(!html.contains("Utkast:"), "a reviewed book is not a draft");
    assert!(!html.contains("http"), "the reader needs no internet");
}

#[test]
fn building_writes_every_format_and_the_added_lessons() {
    let folder = tempfile::tempdir().unwrap();
    let out: PathBuf = folder.path().join("aibook");
    let (ok, stdout, err) = yaroo(
        &root().join("examples/textbooks"),
        &[
            "textbook",
            "build",
            "exempelbok",
            "-o",
            out.to_str().unwrap(),
        ],
    );
    assert!(ok, "{err}");
    assert!(stdout.contains("Wrote 5 file(s)"), "{stdout}");
    for file in [
        "index.html",
        "book.md",
        "book.json",
        "units/math.place-value.decimals.sv.html",
        "units/math.percent.fractions-decimals.sv.html",
    ] {
        assert!(out.join(file).is_file(), "missing {file}");
    }
    let unit =
        std::fs::read_to_string(out.join("units/math.place-value.decimals.sv.html")).unwrap();
    assert!(
        unit.contains("href=\"../index.html#p-4\""),
        "back to the page"
    );
    let copy = Textbook::load(&out.join("book.json")).unwrap();
    assert_eq!(copy, example());
}

#[test]
fn drafts_private_books_and_right_to_left_say_so() {
    let mut book = example();
    book.status = Status::Draft;
    book.rights = Rights::Private;
    book.language = "ar".into();
    book.additions.clear();
    book.pages[2].blocks.clear();
    book.pages[3].blocks.push(Block::Paragraph {
        text: "<script>alert(1)</script>".into(),
    });
    let html = aibook::reader(&book, &library());
    assert!(html.contains("dir=\"rtl\""));
    assert!(html.contains("مسودة"));
    assert!(html.contains("محتوى محمي"));
    assert!(html.contains("noindex"));
    assert!(html.contains("لم يُعَد بناء هذه الصفحة بعد"));
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
}

//! Book reconstruction and the AI Book, from the sample PDF to the reader.

use std::path::{Path, PathBuf};
use std::process::Command;

use yaroo::aibook::{self, Reader};
use yaroo::textbook::{Block, Part, Picture, Rights, Status, Textbook};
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
    let html = aibook::reader(&book, &library, None, Reader::Review);
    let md = aibook::markdown(&book, &library);
    for page in &book.pages {
        assert!(html.contains(&format!("id=\"p-{}\"", page.number)));
        for block in &page.blocks {
            for w in yaroo::textbook::block_texts(block) {
                assert!(html.contains(w), "the reader lost: {w}");
                assert!(md.contains(w), "the Markdown lost: {w}");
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
    let html = aibook::reader(&book, &library(), None, Reader::Review);
    assert!(html.contains("dir=\"rtl\""));
    assert!(html.contains("مسودة"));
    assert!(html.contains("محتوى محمي"));
    assert!(html.contains("noindex"));
    assert!(html.contains("لم يُعَد بناء هذه الصفحة بعد"));
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
}

#[test]
fn math_parts_boxes_and_pictures_are_drawn_like_the_page() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(folder.path().join("figures")).unwrap();
    // A tiny PNG is enough: the reader only has to carry it.
    std::fs::write(folder.path().join("figures/f.png"), [137, 80, 78, 71]).unwrap();
    let mut book = example();
    book.pages[3].to_check = vec!["Siffran i $\\frac{1}{2}$".into()];
    book.pages[3].blocks.push(Block::Exercise {
        label: Some("4".into()),
        text: "Beräkna".into(),
        figure: Some(Picture {
            description: "En tallinje med pilarna A, B och C".into(),
            image: Some("figures/f.png".into()),
            original: None,
        }),
        choices: vec!["$0,94 \\cdot 200$".into(), "$-8$".into()],
        parts: vec![
            Part {
                label: "d".into(),
                text: "$\\frac{19,2}{8}$".into(),
                figure: None,
            },
            Part {
                label: "e".into(),
                text: "$\\sqrt{81}$ och $10^6$".into(),
                figure: None,
            },
        ],
    });
    assert!(
        book.check(None).iter().all(|p| !p.error),
        "{:?}",
        book.check(None)
    );
    let html = aibook::reader(&book, &library(), Some(folder.path()), Reader::Review);
    assert!(html.contains("<span class=\"top\">19,2</span><span class=\"bottom\">8</span>"));
    assert!(html.contains("<sup>6</sup>"));
    assert!(html.contains("<span class=\"radicand\">81</span>"));
    assert!(html.contains("<div class=\"choices\">"));
    assert!(html.contains("0,94 · 200"));
    assert!(html.contains("−8"), "a real minus sign");
    assert!(html.contains("<span class=\"part-label\">d)</span>"));
    assert!(html.contains("src=\"data:image/png;base64,iVBORw==\""));
    assert!(html.contains("Att kontrollera mot originalet"));
    let md = aibook::markdown(&book, &library());
    assert!(
        md.contains("- d) $\\frac{19,2}{8}$"),
        "Markdown keeps the math notation"
    );
    assert!(md.contains("[ $0,94 \\cdot 200$ | $-8$ ]"));
    // A missing picture stops the build.
    let out = folder.path().join("out");
    book.pages[3].image = Some("photos/saknas.jpg".into());
    let err = aibook::write(&book, &library(), folder.path(), &out).unwrap_err();
    assert!(err.to_string().contains("photos/saknas.jpg"), "{err}");
}

#[test]
fn page_images_give_every_pdf_page_its_picture() {
    if Command::new("pdftoppm").arg("-v").output().is_err() || !has_poppler() {
        eprintln!("skipped: pdftoppm is not installed");
        return;
    }
    let folder = tempfile::tempdir().unwrap();
    let pdf = root().join("tests/fixtures/exempelbok.pdf");
    let import = [
        "textbook",
        "import",
        pdf.to_str().unwrap(),
        "--id",
        "bilder",
        "--subject",
        "math",
        "--language",
        "sv",
        "--page-images",
    ];
    let (ok, _, err) = yaroo(folder.path(), &import);
    assert!(ok, "{err}");
    let book_folder = folder.path().join("bilder");
    let draft = Textbook::load(&book_folder.join("book.json")).unwrap();
    assert!(draft.pages.iter().all(|p| p.image.is_some()));
    assert!(draft.missing_images(&book_folder).is_empty());
    assert_eq!(draft.pages[4].image.as_deref(), Some("pages/page-5.jpg"));
    let (ok, out, err) = yaroo(folder.path(), &["textbook", "build", "bilder"]);
    assert!(ok, "{out}{err}");
    // The light reader has no page photos; the review reader has them all.
    let light = std::fs::read_to_string(book_folder.join("aibook/index.html")).unwrap();
    assert_eq!(light.matches("data:image/jpeg;base64,").count(), 0);
    assert!(light.contains("href=\"review.html\""));
    let review = std::fs::read_to_string(book_folder.join("aibook/review.html")).unwrap();
    assert_eq!(review.matches("data:image/jpeg;base64,").count(), 5);
}

#[test]
fn photos_of_pages_become_a_draft() {
    let folder = tempfile::tempdir().unwrap();
    let photos = folder.path().join("foton");
    std::fs::create_dir(&photos).unwrap();
    std::fs::write(photos.join("sida-1.jpg"), b"x").unwrap();
    std::fs::write(photos.join("sida-2.jpg"), b"y").unwrap();
    let textbooks = folder.path().join("textbooks");
    let import = [
        "textbook",
        "import",
        photos.to_str().unwrap(),
        "--id",
        "foto",
        "--title",
        "Foto",
        "--subject",
        "math",
        "--language",
        "sv",
    ];
    let (ok, out, err) = yaroo(&textbooks, &import);
    assert!(ok, "{err}");
    assert!(out.contains("2 pages, 2 without text"), "{out}");
    let draft = Textbook::load(&textbooks.join("foto/book.json")).unwrap();
    assert_eq!(draft.title, "Foto");
    assert_eq!(draft.pages[1].image.as_deref(), Some("pages/sida-2.jpg"));
    let (ok, _, _) = yaroo(&textbooks, &import);
    assert!(!ok, "never overwrites");
}

#[test]
fn a_redrawn_picture_shows_its_original_only_for_review() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("figures")).unwrap();
    std::fs::write(
        folder.path().join("figures/r.svg"),
        "<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
    )
    .unwrap();
    std::fs::write(folder.path().join("figures/r.jpg"), [0xff, 0xd8]).unwrap();
    let mut book = example();
    book.pages[3].blocks.push(Block::Figure(Picture {
        description: "En rektangel, 5 cm och 3 cm".into(),
        image: Some("figures/r.svg".into()),
        original: Some("figures/r.jpg".into()),
    }));
    assert!(book.check(Some(&library())).iter().all(|p| !p.error));
    assert!(aibook::has_originals(&book));
    let light = aibook::reader(
        &book,
        &library(),
        Some(folder.path()),
        Reader::Light { review: true },
    );
    assert!(light.contains("data:image/svg+xml;base64,"));
    assert!(
        !light.contains("data:image/jpeg"),
        "no originals in the light reader"
    );
    let review = aibook::reader(&book, &library(), Some(folder.path()), Reader::Review);
    assert!(review.contains("data:image/svg+xml;base64,"));
    assert!(review.contains("data:image/jpeg;base64,/9g="));
    // An original alone, with nothing redrawn, is a mistake.
    book.pages[3].blocks.push(Block::Figure(Picture {
        description: "Fel".into(),
        image: None,
        original: Some("figures/r.jpg".into()),
    }));
    assert!(book.check(Some(&library())).iter().any(|p| p.error));
}

#[test]
fn a_contents_table_has_no_header_row_and_a_page_can_have_columns() {
    let mut book = example();
    book.pages[3].columns = 2;
    book.pages[3].blocks.push(Block::Table {
        rows: vec![
            vec!["**1 Tal**".into(), "6".into()],
            vec!["Tiosystemet".into(), "8".into()],
        ],
        header: false,
    });
    let errors: Vec<_> = book
        .check(Some(&library()))
        .into_iter()
        .filter(|p| p.error)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    let html = aibook::reader(&book, &library(), None, Reader::Light { review: false });
    assert!(html.contains("class=\"page columns-2 ch-1\""), "{html}");
    assert!(
        html.contains("<table>\n<tr><td><strong>1 Tal</strong></td>"),
        "{html}"
    );
    let json = serde_json::to_string(&book).unwrap();
    assert!(json.contains("\"header\":false") && json.contains("\"columns\":2"));
    // Tables have a header row unless they say otherwise.
    let old: Block = serde_json::from_str(r#"{"kind":"table","rows":[["a"]]}"#).unwrap();
    assert_eq!(
        old,
        Block::Table {
            rows: vec![vec!["a".into()]],
            header: true
        }
    );
    book.pages[3].columns = 4;
    assert!(
        book.check(None)
            .iter()
            .any(|p| p.error && p.message.contains("columns"))
    );
}

#[test]
fn the_pdf_is_made_from_the_light_reader() {
    let folder = tempfile::tempdir().unwrap();
    let textbooks = root().join("examples/textbooks");
    let out = folder.path().join("aibook");
    let (ok, stdout, err) = yaroo(
        &textbooks,
        &[
            "textbook",
            "build",
            "exempelbok",
            "--pdf",
            "--output",
            out.to_str().unwrap(),
        ],
    );
    if !ok && err.contains("no Chrome, Chromium or Edge browser found") {
        eprintln!("skipped: no browser for PDFs");
        return;
    }
    assert!(ok, "{stdout}{err}");
    let pdf = std::fs::read(out.join("book.pdf")).unwrap();
    assert!(pdf.starts_with(b"%PDF"));
    // An open book with no photos has no review reader.
    assert!(!out.join("review.html").exists());
}

#[test]
fn the_light_reader_looks_like_the_book_and_review_tools_stay_in_review() {
    let mut book = example();
    book.pages[3].to_check = vec!["Siffran i uppgift 2".into()];
    let light = aibook::reader(&book, &library(), None, Reader::Light { review: true });
    let review = aibook::reader(&book, &library(), None, Reader::Review);
    // The book's own page number at the foot, in the chapter's colour.
    let printed = book.pages[3].printed.clone().unwrap();
    assert!(light.contains(&format!("<p class=\"foot\"><span>{printed}</span></p>")));
    assert!(light.contains("class=\"page ch-1\""));
    // The embedded typeface.
    assert!(light.contains("font-family:\"Lexend\""));
    assert!(light.contains("data:font/woff2;base64,"));
    // The Arabic face goes only into books in Arabic script.
    assert!(!light.contains("Yaroo Naskh\";font-weight"));
    let mut arabic = example();
    arabic.language = "ar".into();
    let rtl = aibook::reader(&arabic, &library(), None, Reader::Light { review: false });
    assert!(rtl.contains("dir=\"rtl\""));
    assert!(rtl.contains("font-family:\"Yaroo Naskh\""));
    // Checking is for the review reader.
    assert!(!light.contains("Siffran i uppgift 2"));
    assert!(!light.contains("class=\"folio\""));
    assert!(review.contains("Siffran i uppgift 2"));
    assert!(review.contains("class=\"folio\""));
}

//! The AI Book: a rebuilt textbook as a light reader, plus its other formats.
//!
//! The reader is one self-contained HTML file: no internet, no outside files.
//! It shows the book's own pages with their source numbers, a table of
//! contents, search, text size, and Previous / Next. Printing it (or "Save as
//! PDF" in the print window) gives a new PDF made from the rebuilt content.
//! Everything Yaroo adds is marked "Added by Yaroo" and kept apart from the
//! original content.
//!
//! The same book is also written as Markdown ([`markdown`]) and JSON.

use std::fmt::Write;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::export::{attr, text};
use crate::notation;
use crate::phrases::{Phrases, fill};
use crate::textbook::{Block, Picture, Rights, SourceKind, Status, Textbook};
use crate::unit::Library;

const STYLE: &str = include_str!("aibook/reader.css");
const SCRIPT: &str = include_str!("aibook/reader.js");

/// Writes the AI Book into a folder: `index.html` (the light reader),
/// `review.html` (the same reader with every original page photo and
/// original picture, when the book has any), `book.md`, `book.json`, and an
/// offline page for every added unit in `units/`. Pictures are read from the
/// book's own folder and put inside the readers. Returns the number of
/// files written.
pub fn write(
    book: &Textbook,
    library: &Library,
    book_folder: &Path,
    folder: &Path,
) -> Result<usize> {
    let missing = book.missing_images(book_folder);
    if !missing.is_empty() {
        anyhow::bail!(
            "picture file(s) missing in {}: {}",
            book_folder.display(),
            missing.join(", ")
        );
    }
    fs::create_dir_all(folder).with_context(|| format!("cannot create {}", folder.display()))?;
    let mut written = 0;
    let mut put = |name: &str, content: String| -> Result<()> {
        let path = folder.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, content).with_context(|| format!("cannot write {}", path.display()))?;
        written += 1;
        Ok(())
    };
    let review = has_originals(book);
    put(
        "index.html",
        reader(book, library, Some(book_folder), Reader::Light { review }),
    )?;
    if review {
        put(
            "review.html",
            reader(book, library, Some(book_folder), Reader::Review),
        )?;
    }
    put("book.md", markdown(book, library))?;
    let mut json = serde_json::to_string_pretty(book)?;
    json.push('\n');
    put("book.json", json)?;
    let say = Phrases::for_language(&book.language);
    let mut done = std::collections::HashSet::new();
    for addition in &book.additions {
        if let Some(unit) = library.get(&addition.unit) {
            if done.insert(unit.id.clone()) {
                let back = format!("../index.html#p-{}", addition.page);
                put(
                    &format!("units/{}.html", unit.id),
                    crate::export::build_with_link(unit, Some((&back, say.back_to_book))),
                )?;
            }
        }
    }
    Ok(written)
}

/// Makes a PDF of a reader page with a Chrome, Chromium or Edge browser
/// (headless), so the PDF has the same text, maths and drawings as the
/// reader: text stays text and redrawn pictures stay drawings. The browser
/// is the one named by `YAROO_BROWSER`, or the first one found.
pub fn pdf(html: &Path, out: &Path) -> Result<()> {
    let page = fs::canonicalize(html).with_context(|| format!("cannot find {}", html.display()))?;
    let url = file_url(&page);
    let out_path = std::path::absolute(out)?;
    let browser = find_browser().ok_or_else(|| {
        anyhow::anyhow!(
            "no Chrome, Chromium or Edge browser found. Install one, or set YAROO_BROWSER \
             to the browser's program file. Without one, open the reader, print it and \
             choose \"Save as PDF\"."
        )
    })?;
    let profile = std::env::temp_dir().join(format!("yaroo-pdf-{}", std::process::id()));
    let run = |extra: &[&str]| {
        std::process::Command::new(&browser)
            .args(extra)
            .arg("--headless")
            .arg("--disable-gpu")
            .arg("--no-pdf-header-footer")
            .arg("--no-first-run")
            .arg("--disable-background-networking")
            .arg("--disable-component-update")
            .arg("--disable-sync")
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg(format!("--print-to-pdf={}", out_path.display()))
            .arg(&url)
            .output()
    };
    let _ = fs::remove_file(&out_path);
    let mut output = run(&[])?;
    if !out_path.is_file() {
        // A browser started by the administrator (root) on Linux needs this.
        output = run(&["--no-sandbox"])?;
    }
    let _ = fs::remove_dir_all(&profile);
    if !out_path.is_file() {
        anyhow::bail!(
            "{} did not make the PDF: {}",
            browser.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(())
}

/// The `file://` address of an absolute path, on every system.
fn file_url(path: &Path) -> String {
    let mut p = path.to_string_lossy().replace('\\', "/");
    if let Some(rest) = p.strip_prefix("//?/") {
        p = rest.to_owned();
    }
    let p = p.replace(' ', "%20").replace('#', "%23");
    if p.starts_with('/') {
        format!("file://{p}")
    } else {
        format!("file:///{p}")
    }
}

fn find_browser() -> Option<std::path::PathBuf> {
    if let Some(named) = std::env::var_os("YAROO_BROWSER") {
        return Some(named.into());
    }
    let names = [
        "chromium",
        "chromium-browser",
        "google-chrome",
        "google-chrome-stable",
        "microsoft-edge",
        "msedge",
        "chrome",
    ];
    let mut places: Vec<std::path::PathBuf> = Vec::new();
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            for name in names {
                places.push(dir.join(name));
                places.push(dir.join(format!("{name}.exe")));
            }
        }
    }
    places.extend(
        [
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            "/Applications/Chromium.app/Contents/MacOS/Chromium",
            "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        ]
        .map(std::path::PathBuf::from),
    );
    places.into_iter().find(|p| p.is_file())
}

/// The book's typeface, Lexend (SIL Open Font License, see
/// `aibook/fonts/OFL.txt`), made for easy reading, with plain digits. It is
/// put inside the page so every computer and the PDF show the same clear,
/// dark letters: weight 500 for text, 700 for bold. Latin letters only;
/// other scripts use the computer's fonts.
fn fonts(right_to_left: bool) -> String {
    const LATIN: [(&[u8], &str); 2] = [
        (include_bytes!("aibook/fonts/lexend-500.woff2"), "400 500"),
        (include_bytes!("aibook/fonts/lexend-700.woff2"), "600 700"),
    ];
    // Arabic script, embedded only in books that need it: Lexend has no
    // Arabic letters, so the browser takes them from this face.
    const ARABIC: [(&[u8], &str); 2] = [
        (include_bytes!("aibook/fonts/naskh-500.woff2"), "400 500"),
        (include_bytes!("aibook/fonts/naskh-700.woff2"), "600 700"),
    ];
    let face = |family: &str, (bytes, weight): &(&[u8], &str)| {
        format!(
            "@font-face{{font-family:\"{family}\";font-weight:{weight};font-style:normal;font-display:swap;\
             src:url(data:font/woff2;base64,{}) format(\"woff2\")}}\n",
            base64(bytes)
        )
    };
    let mut css: String = LATIN.iter().map(|f| face("Lexend", f)).collect();
    if right_to_left {
        css.extend(ARABIC.iter().map(|f| face("Yaroo Naskh", f)));
    }
    css
}

/// The colour class of a page's chapter: `ch-1` for the first numbered
/// chapter in the book's outline ("1 Tal", "الفصل الأول"), and so on,
/// repeating after six.
/// Pages before the first chapter, and outline parts without a number
/// ("Till läsaren"), have none.
fn chapter_class(book: &Textbook, page: u32) -> String {
    let mut chapter = 0;
    let mut current = 0;
    for entry in book.outline.iter().filter(|e| e.level == 1) {
        // A chapter: its title starts with its number, in any script
        // ("1 Tal", "٢ ..."), or with the word for chapter or part.
        const WORDS: [&str; 6] = ["الفصل", "الباب", "Kapitel", "Chapter", "chapter", "kapitel"];
        let numbered = entry.title.starts_with(char::is_numeric)
            || WORDS.iter().any(|w| entry.title.starts_with(w));
        if numbered {
            chapter += 1;
        }
        if entry.page <= page {
            current = if numbered { chapter } else { 0 };
        }
    }
    if current == 0 {
        String::new()
    } else {
        format!(" ch-{}", (current - 1) % 6 + 1)
    }
}

/// Which reader to make from the one textbook.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reader {
    /// For reading, printing and the PDF: the rebuilt text and the pictures
    /// readers see, without the photos of the original pages. `review`
    /// says whether there is a review reader to link to.
    Light { review: bool },
    /// For checking the rebuilt book: also every original page photo and,
    /// next to each redrawn picture, the picture cut from the page.
    Review,
}

/// True when the book has original page photos or original pictures.
pub fn has_originals(book: &Textbook) -> bool {
    book.pages.iter().any(|page| {
        page.image.is_some()
            || page
                .blocks
                .iter()
                .flat_map(crate::textbook::block_pictures)
                .any(|p| p.original.is_some())
    })
}

/// The reader: one offline HTML page with the whole book. Pictures are read
/// from `folder` (the book's folder) and put inside the page; without a
/// folder, only their descriptions are shown.
pub fn reader(book: &Textbook, library: &Library, folder: Option<&Path>, reader: Reader) -> String {
    let mut html = String::new();
    // Writing to a String cannot fail.
    let _ = write_reader(book, library, Images { folder, reader }, &mut html);
    html
}

/// Reads picture files and turns them into `data:` addresses.
#[derive(Clone, Copy)]
struct Images<'a> {
    folder: Option<&'a Path>,
    reader: Reader,
}

impl Images<'_> {
    fn review(&self) -> bool {
        self.reader == Reader::Review
    }

    fn data(&self, path: &str) -> Option<String> {
        let bytes = fs::read(self.folder?.join(path)).ok()?;
        let lower = path.to_ascii_lowercase();
        let mime = if lower.ends_with(".png") {
            "image/png"
        } else if lower.ends_with(".svg") {
            "image/svg+xml"
        } else if lower.ends_with(".webp") {
            "image/webp"
        } else {
            "image/jpeg"
        };
        Some(format!("data:{mime};base64,{}", base64(&bytes)))
    }
}

fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ABC[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn write_reader(
    book: &Textbook,
    library: &Library,
    images: Images,
    html: &mut String,
) -> std::fmt::Result {
    let say = Phrases::for_language(&book.language);
    let dir = if book.is_right_to_left() {
        "rtl"
    } else {
        "ltr"
    };
    writeln!(html, "<!DOCTYPE html>")?;
    writeln!(
        html,
        "<html lang=\"{}\" dir=\"{dir}\">\n<head>\n<meta charset=\"utf-8\">",
        attr(&book.language)
    )?;
    writeln!(
        html,
        "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">"
    )?;
    writeln!(
        html,
        "<meta name=\"generator\" content=\"Yaroo {}\">",
        env!("CARGO_PKG_VERSION")
    )?;
    if book.rights == Rights::Private {
        writeln!(html, "<meta name=\"robots\" content=\"noindex, nofollow\">")?;
    }
    writeln!(html, "<title>{}</title>", text(&book.title))?;
    writeln!(
        html,
        "<style>{}{STYLE}</style>\n</head>\n<body>",
        fonts(book.is_right_to_left())
    )?;

    // Tools: shown by the script; without it the book is still complete.
    writeln!(html, "<div class=\"bar top\" hidden>")?;
    writeln!(
        html,
        "<a class=\"tool\" href=\"#contents\">{}</a>",
        text(say.contents)
    )?;
    writeln!(
        html,
        "<form class=\"search\" role=\"search\"><input type=\"search\" name=\"q\" placeholder=\"{0}\" aria-label=\"{0}\"></form>",
        attr(say.search)
    )?;
    writeln!(
        html,
        "<button type=\"button\" class=\"tool smaller\" aria-label=\"{}\">A−</button>",
        attr(say.smaller_text)
    )?;
    writeln!(
        html,
        "<button type=\"button\" class=\"tool larger\" aria-label=\"{}\">A+</button>",
        attr(say.larger_text)
    )?;
    writeln!(
        html,
        "<button type=\"button\" class=\"tool print\" title=\"{0}\" aria-label=\"{0}\">PDF</button>",
        attr(say.print)
    )?;
    writeln!(html, "</div>")?;
    writeln!(html, "<p class=\"found\" aria-live=\"polite\" hidden></p>")?;

    writeln!(html, "<main>")?;
    write_cover(book, say, images.reader, html)?;
    write_contents(book, say, html)?;
    for page in &book.pages {
        let columns = if page.columns > 1 {
            format!(" columns-{}", page.columns.min(3))
        } else {
            String::new()
        };
        writeln!(
            html,
            "<section class=\"page{columns}{}\" id=\"p-{1}\" data-page=\"{1}\">",
            chapter_class(book, page.number),
            page.number
        )?;
        // The source page number and the places still to check are for
        // reviewing; a reader sees the book's own page.
        if images.review() {
            let mut folio = fill(say.page, &[&page.number]);
            if let Some(printed) = &page.printed {
                folio.push_str(" · ");
                folio.push_str(&fill(say.printed_page, &[printed]));
            }
            writeln!(html, "<p class=\"folio\">{}</p>", text(&folio))?;
        }
        if images.review() && !page.to_check.is_empty() {
            writeln!(
                html,
                "<aside class=\"to-check\"><strong>{}</strong><ul>",
                text(say.to_check)
            )?;
            for note in &page.to_check {
                writeln!(html, "<li>{}</li>", notation::html(note))?;
            }
            writeln!(html, "</ul></aside>")?;
        }
        writeln!(html, "<div class=\"body\">")?;
        if page.blocks.is_empty() {
            writeln!(html, "<p class=\"missing\">{}</p>", text(say.not_rebuilt))?;
        }
        for block in &page.blocks {
            write_block(block, say, images, html)?;
        }
        writeln!(html, "</div>")?;
        for addition in book.additions_at(page.number) {
            let title = library
                .get(&addition.unit)
                .map_or(addition.unit.as_str(), |u| u.title.as_str());
            writeln!(
                html,
                "<aside class=\"added\"><strong>{}</strong> {} <a href=\"units/{}.html\">{}</a></aside>",
                text(say.added_by_yaroo),
                text(say.practise_with),
                attr(&addition.unit),
                text(title)
            )?;
        }
        // The book's own page number, at the foot as in print.
        if let Some(printed) = &page.printed {
            writeln!(html, "<p class=\"foot\"><span>{}</span></p>", text(printed))?;
        }
        if let Some(src) = page
            .image
            .as_deref()
            .filter(|_| images.review())
            .and_then(|p| images.data(p))
        {
            writeln!(
                html,
                "<details class=\"original\"><summary>{}</summary><img src=\"{src}\" alt=\"{}\" loading=\"lazy\"></details>",
                text(say.original_page),
                attr(&fill(say.page, &[&page.number]))
            )?;
        }
        writeln!(html, "</section>")?;
    }
    writeln!(html, "<footer>{}</footer>\n</main>", text(say.page_footer))?;

    writeln!(html, "<nav class=\"bar bottom\" hidden>")?;
    writeln!(
        html,
        "<button type=\"button\" class=\"tool previous\">{}</button>",
        text(say.previous_page)
    )?;
    writeln!(
        html,
        "<span class=\"where\">1 / {}</span>",
        book.pages.len()
    )?;
    writeln!(
        html,
        "<button type=\"button\" class=\"tool next\">{}</button>",
        text(say.next_page)
    )?;
    writeln!(html, "</nav>")?;
    let words = serde_json::json!({
        "noResults": say.no_results,
        "foundOn": say.found_on,
    })
    .to_string()
    .replace('<', "\\u003c");
    writeln!(
        html,
        "<script type=\"application/json\" id=\"yaroo-words\">{words}</script>"
    )?;
    writeln!(html, "<script>{SCRIPT}</script>\n</body>\n</html>")
}

/// "Rebuilt from book.pdf (120 pages)." or "… from photos …".
fn source_line(book: &Textbook, say: &Phrases) -> String {
    match book.source.kind {
        SourceKind::Pdf => fill(say.from_source, &[&book.source.file, &book.source.pages]),
        SourceKind::Photos => fill(say.from_photos, &[&book.source.pages]),
    }
}

fn write_cover(
    book: &Textbook,
    say: &Phrases,
    reader: Reader,
    html: &mut String,
) -> std::fmt::Result {
    writeln!(html, "<header class=\"cover\">")?;
    writeln!(
        html,
        "<p class=\"meta\">{}{}</p>",
        text(&say.subject(&book.subject)),
        book.level
            .as_deref()
            .map(|l| format!(" · {}", text(&say.level(l))))
            .unwrap_or_default()
    )?;
    writeln!(html, "<h1>{}</h1>", text(&book.title))?;
    if let Some(subtitle) = &book.subtitle {
        writeln!(html, "<p class=\"subtitle\">{}</p>", text(subtitle))?;
    }
    for line in &book.source.credit {
        writeln!(html, "<p class=\"credit\">{}</p>", text(line))?;
    }
    writeln!(
        html,
        "<p class=\"source\">{}</p>",
        text(&source_line(book, say))
    )?;
    if book.status == Status::Draft {
        writeln!(html, "<p class=\"notice\">{}</p>", text(say.draft_notice))?;
    }
    if book.rights == Rights::Private {
        writeln!(html, "<p class=\"notice\">{}</p>", text(say.private_notice))?;
    }
    if reader == (Reader::Light { review: true }) {
        writeln!(
            html,
            "<p class=\"review-link\"><a href=\"review.html\">{}</a></p>",
            text(say.review_reader)
        )?;
    }
    writeln!(html, "</header>")
}

/// The book's own contents, or groups of ten pages when it has none.
fn write_contents(book: &Textbook, say: &Phrases, html: &mut String) -> std::fmt::Result {
    writeln!(
        html,
        "<nav class=\"contents\" id=\"contents\"><h2>{}</h2><ol>",
        text(say.contents)
    )?;
    if book.outline.is_empty() {
        for chunk in book.pages.chunks(10) {
            let (first, last) = (chunk[0].number, chunk[chunk.len() - 1].number);
            writeln!(
                html,
                "<li class=\"level-1\"><a href=\"#p-{first}\">{}</a></li>",
                text(&fill(
                    say.page,
                    &[&if first == last {
                        first.to_string()
                    } else {
                        format!("{first}–{last}")
                    }]
                ))
            )?;
        }
    } else {
        for entry in &book.outline {
            writeln!(
                html,
                "<li class=\"level-{}\"><a href=\"#p-{}\"><span>{}</span><span class=\"num\">{}</span></a></li>",
                entry.level.clamp(1, 3),
                entry.page,
                text(&entry.title),
                entry.page
            )?;
        }
    }
    writeln!(html, "</ol></nav>")
}

fn write_picture(
    picture: &Picture,
    say: &Phrases,
    images: Images,
    html: &mut String,
) -> std::fmt::Result {
    match picture.image.as_deref().and_then(|p| images.data(p)) {
        Some(src) => {
            let original = picture
                .original
                .as_deref()
                .filter(|_| images.review())
                .and_then(|p| images.data(p))
                .map(|o| {
                    format!(
                        "<details class=\"original\"><summary>{}</summary><img src=\"{o}\" alt=\"\" loading=\"lazy\"></details>",
                        text(say.original_picture)
                    )
                })
                .unwrap_or_default();
            // A redrawn drawing is small and sharp: in an exercise it sits
            // beside the task's words, as printed books place it.
            let drawing = if picture
                .image
                .as_deref()
                .is_some_and(|i| i.to_ascii_lowercase().ends_with(".svg"))
            {
                " drawing"
            } else {
                ""
            };
            // The description is the picture's words for screen readers;
            // the review reader also shows it, to check it.
            let caption = if images.review() {
                format!(
                    "<figcaption class=\"describe\">{}</figcaption>",
                    notation::html(&picture.description)
                )
            } else {
                String::new()
            };
            writeln!(
                html,
                "<figure class=\"figure{drawing}\"><img src=\"{src}\" alt=\"{}\">{caption}{original}</figure>",
                attr(&notation::plain(&picture.description))
            )
        }
        None => writeln!(
            html,
            "<figure class=\"figure text-only\"><figcaption><strong>{}:</strong> {}</figcaption></figure>",
            text(say.figure),
            notation::html(&picture.description)
        ),
    }
}

fn write_block(
    block: &Block,
    say: &Phrases,
    images: Images,
    html: &mut String,
) -> std::fmt::Result {
    let t = notation::html;
    match block {
        Block::Heading { level, text: x } => {
            let h = (*level).clamp(1, 3) + 1;
            writeln!(html, "<h{h}>{}</h{h}>", t(x))
        }
        Block::Paragraph { text: x } => writeln!(html, "<p>{}</p>", t(x)),
        Block::List { items, ordered } => {
            let tag = if *ordered { "ol" } else { "ul" };
            // A long list of short words (like a list of terms) goes in columns.
            let short = items.len() >= 8 && items.iter().all(|i| i.chars().count() <= 40);
            if short {
                writeln!(html, "<{tag} class=\"short\">")?;
            } else {
                writeln!(html, "<{tag}>")?;
            }
            for item in items {
                writeln!(html, "<li>{}</li>", t(item))?;
            }
            writeln!(html, "</{tag}>")
        }
        Block::Exercise {
            label,
            text: x,
            figure,
            choices,
            parts,
        } => {
            writeln!(
                html,
                "<div class=\"exercise\"><span class=\"label\">{}</span><div class=\"task\">",
                label.as_deref().map(text).unwrap_or_default()
            )?;
            if !x.is_empty() {
                writeln!(html, "<p>{}</p>", t(x))?;
            }
            if let Some(picture) = figure {
                write_picture(picture, say, images, html)?;
            }
            if !choices.is_empty() {
                writeln!(html, "<div class=\"choices\">")?;
                for choice in choices {
                    writeln!(html, "<span>{}</span>", t(choice))?;
                }
                writeln!(html, "</div>")?;
            }
            if !parts.is_empty() {
                writeln!(html, "<ol class=\"parts\">")?;
                for part in parts {
                    // A part with its own words and picture takes the whole row.
                    // A long part takes two cells, so it stays on one line.
                    let wide = if part.figure.is_some() && !part.text.is_empty() {
                        " class=\"wide\""
                    } else if notation::plain(&part.text).chars().count() > 16 {
                        " class=\"long\""
                    } else {
                        ""
                    };
                    write!(
                        html,
                        "<li{wide}><span class=\"part-label\">{})</span> {}",
                        text(&part.label),
                        t(&part.text)
                    )?;
                    if let Some(picture) = &part.figure {
                        write_picture(picture, say, images, html)?;
                    }
                    writeln!(html, "</li>")?;
                }
                writeln!(html, "</ol>")?;
            }
            writeln!(html, "</div></div>")
        }
        Block::Figure(picture) => write_picture(picture, say, images, html),
        Block::Table { rows, header } => {
            let class = if *header { " class=\"head\"" } else { "" };
            writeln!(html, "<div class=\"table\"><table{class}>")?;
            for row in rows {
                write!(html, "<tr>")?;
                for cell in row {
                    write!(html, "<td>{}</td>", t(cell))?;
                }
                writeln!(html, "</tr>")?;
            }
            writeln!(html, "</table></div>")
        }
        Block::Note { text: x } => writeln!(html, "<aside class=\"note\">{}</aside>", t(x)),
        Block::Footnote { text: x } => writeln!(html, "<p class=\"footnote\">{}</p>", t(x)),
        Block::Blank => writeln!(html, "<p class=\"missing\">{}</p>", text(say.blank_page)),
    }
}

/// The book as Markdown, page by page. Additions are marked as quotes.
pub fn markdown(book: &Textbook, library: &Library) -> String {
    let mut md = String::new();
    let _ = write_markdown(book, library, &mut md);
    md
}

fn write_markdown(book: &Textbook, library: &Library, md: &mut String) -> std::fmt::Result {
    let say = Phrases::for_language(&book.language);
    writeln!(md, "# {}\n", book.title)?;
    if let Some(subtitle) = &book.subtitle {
        writeln!(md, "{subtitle}\n")?;
    }
    for line in &book.source.credit {
        writeln!(md, "{line}  ")?;
    }
    writeln!(md, "{}\n", source_line(book, say))?;
    if book.status == Status::Draft {
        writeln!(md, "*{}*\n", say.draft_notice)?;
    }
    for page in &book.pages {
        let mut folio = fill(say.page, &[&page.number]);
        if let Some(printed) = &page.printed {
            folio.push_str(" · ");
            folio.push_str(&fill(say.printed_page, &[printed]));
        }
        writeln!(md, "---\n\n<!-- {folio} -->\n")?;
        if page.blocks.is_empty() {
            writeln!(md, "*{}*\n", say.not_rebuilt)?;
        }
        for block in &page.blocks {
            match block {
                Block::Heading { level, text } => writeln!(
                    md,
                    "{} {text}\n",
                    "#".repeat(usize::from(*level).clamp(1, 3) + 1)
                )?,
                Block::Paragraph { text } => writeln!(md, "{text}\n")?,
                Block::List { items, ordered } => {
                    for (n, item) in items.iter().enumerate() {
                        if *ordered {
                            writeln!(md, "{}. {item}", n + 1)?;
                        } else {
                            writeln!(md, "- {item}")?;
                        }
                    }
                    writeln!(md)?;
                }
                Block::Exercise {
                    label,
                    text,
                    figure,
                    choices,
                    parts,
                } => {
                    match label {
                        Some(label) => writeln!(md, "**{label}** {text}\n")?,
                        None => writeln!(md, "{text}\n")?,
                    }
                    if let Some(picture) = figure {
                        writeln!(md, "*{}:* {}\n", say.figure, picture.description)?;
                    }
                    if !choices.is_empty() {
                        writeln!(md, "[ {} ]\n", choices.join(" | "))?;
                    }
                    for part in parts {
                        writeln!(md, "- {}) {}", part.label, part.text)?;
                        if let Some(picture) = &part.figure {
                            writeln!(md, "  *{}:* {}", say.figure, picture.description)?;
                        }
                    }
                    if !parts.is_empty() {
                        writeln!(md)?;
                    }
                }
                Block::Figure(picture) => {
                    writeln!(md, "*{}:* {}\n", say.figure, picture.description)?
                }
                Block::Table { rows, header } => {
                    if !*header {
                        // Markdown tables need a header row: an empty one.
                        let width = rows.first().map_or(1, Vec::len);
                        writeln!(md, "|{}", "   |".repeat(width))?;
                        writeln!(md, "|{}", " --- |".repeat(width))?;
                    }
                    for (n, row) in rows.iter().enumerate() {
                        writeln!(md, "| {} |", row.join(" | "))?;
                        if n == 0 && *header {
                            writeln!(md, "|{}", " --- |".repeat(row.len()))?;
                        }
                    }
                    writeln!(md)?;
                }
                Block::Note { text } => writeln!(md, "> {text}\n")?,
                Block::Footnote { text } => writeln!(md, "<small>{text}</small>\n")?,
                Block::Blank => writeln!(md, "*{}*\n", say.blank_page)?,
            }
        }
        for addition in book.additions_at(page.number) {
            let title = library
                .get(&addition.unit)
                .map_or(addition.unit.as_str(), |u| u.title.as_str());
            writeln!(
                md,
                "> **{}** {} {title} (`{}`)\n",
                say.added_by_yaroo, say.practise_with, addition.unit
            )?;
        }
    }
    Ok(())
}

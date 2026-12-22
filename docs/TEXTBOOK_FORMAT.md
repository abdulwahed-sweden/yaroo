# Textbook format

A **textbook** is a book rebuilt from its source (usually a PDF), page by
page. It is the base of an **AI Book** (see `PLAN.md`, section 6b). The rules
come from Zadi, an earlier project that rebuilt university books:

- **The source is the evidence.** Do not summarise, reword or guess text,
  terms or letters. Do not change the meaning silently.
- **Every source page is a page.** Page `number` is the page's place in the
  PDF, from 1, with nothing left out: blank and front pages stay, so the
  reader can always find the place in the printed book.
- **Do not guess structure.** Size or colour alone does not make a heading or
  a footnote. A machine draft has only paragraphs and bullet lists; a person
  marks the rest.
- **A draft is a draft** until a person has compared every page with the
  source.
- **Additions are apart.** What Yaroo adds (learning units) lives in
  `additions`, never inside the pages, and is shown as "Added by Yaroo".
- **The page image is the reference.** Machine text (`pdftotext`, OCR) only
  helps. A person reads every page against the page itself, above all maths,
  fractions, symbols, drawings, tables and exercise and page numbers.
  In Arabic books machine text is often in the wrong word order and has
  its vowel marks out of place, even after the importer has repaired its
  letters; there it helps only to check spelling, and the text is read from
  the page.
- **Nothing unreadable is filled in.** What a person cannot read with
  certainty goes in the page's `to_check` list, not into the text.
- **Redraw only what is certain.** A picture whose measures are all printed
  on it may be redrawn as an SVG with exactly those labels. A picture whose
  size or position is the task (arrows on a number line, angles to measure,
  a length to measure) stays the cut-out. The cut-out of a redrawn picture
  is kept as `original` for review.
- **The look is fixed for every book.** How the readers and the PDF look
  is set once, in `BOOK_DESIGN.md`; a book's file says what the book says,
  never how it looks.
- **One source, every format.** The light reader, the review reader (with
  the original photos), the PDF, Markdown and JSON are all made from the
  same `book.json`; nobody edits one of them by hand.
- **Protected content stays private.** Rebuilt school textbooks go in the
  `textbooks/` folder, which Git ignores. Only books with `"rights": "open"`
  may be shared.

## File

Each textbook has its own folder: `textbooks/<id>/book.json`. An open example
is in `examples/textbooks/exempelbok/`.

```json
{
  "id": "exempelbok",
  "title": "Matematik 5",
  "subtitle": "Exempelbok för Yaroo",
  "subject": "math",
  "language": "sv",
  "level": "4-6",
  "status": "reviewed",
  "rights": "open",
  "source": {
    "file": "exempelbok.pdf",
    "pages": 5,
    "sha256": "1c4d…",
    "credit": ["Text: Yaroo-projektet, 2026. Fri att använda."]
  },
  "outline": [{ "title": "1 Tal i decimalform", "page": 4, "level": 1 }],
  "pages": [
    { "number": 4, "printed": "1", "checked": true, "blocks": [
      { "kind": "heading", "level": 1, "text": "1 Tal i decimalform" },
      { "kind": "paragraph", "text": "Ett tal i decimalform har ett decimaltecken." },
      { "kind": "exercise", "label": "1", "text": "Skriv som decimaltal: tre tiondelar." }
    ] }
  ],
  "additions": [{ "page": 4, "unit": "math.place-value.decimals.sv" }]
}
```

| Field | Meaning |
| :-- | :-- |
| `id` | Stable id: lowercase letters, digits and `-`, starting with a letter. The folder has the same name. |
| `title`, `subtitle` | As printed in the source. |
| `subject`, `language`, `level` | As in units (`math`, `sv`, `4-6`). |
| `status` | `draft` or `reviewed`. `reviewed` needs every page `checked`. |
| `rights` | `private` (protected: never published) or `open` (may be shared). |
| `source` | `kind`: `pdf` (the default) or `photos` (photos of the printed pages, in a folder named by `file`). The source's file name (no folder), number of pages, SHA-256, and `credit`: author, publisher, edition and year exactly as printed. Never guess them. |
| `outline` | The book's own table of contents: `title`, `page` (source page), `level` 1–3. Optional. |
| `pages` | Every source page in order: `number`, optional `printed` (the number printed on the page), `checked` (a person compared it with the source), `image` (a photo or picture of the page, relative to the book's folder, shown as "Original page"), `to_check` (places a person must still compare with the original, shown in the reader), `columns` (1, 2 or 3: how many columns the page is printed in; default 1), `blocks`. |
| `additions` | Learning units placed next to a page: `page`, `unit`. The unit must exist and be in the book's language. |

## Blocks

| `kind` | Fields | Use for |
| :-- | :-- | :-- |
| `heading` | `level` (1–3), `text` | Chapter, section and sub-section titles |
| `paragraph` | `text` | Running text |
| `list` | `items`, `ordered` | Bullet or numbered lists |
| `exercise` | `label`, `text`, `figure`, `box`, `parts` | A task from the book, with its own number ("3"). `box` is the row of choices printed in a box; `parts` are the sub-tasks `a`, `b`, … each with `label`, `text` and an optional `figure` |
| `figure` | `description`, `image`, `original` | A picture: always described in words. `image` is what readers see: the picture cut from the page, or a redrawing (`.svg`). A redrawn picture keeps its cut-out in `original`, shown only in the review reader |
| `table` | `rows`, `header` | A table; the first row is a header row unless `"header": false` (a table of contents has none) |
| `note` | `text` | A box, fact or tip printed in the book |
| `footnote` | `text` | A footnote |
| `blank` | — | A page that is empty in the source (alone on its page) |

Text is plain text: no HTML. The reader escapes it. Two marks are allowed:

- `**words**` for words printed in **bold**.
- Maths between `$` signs, in a small fixed notation:

| Write | Shows |
| :-- | :-- |
| `$\frac{19,2}{8}$` | a fraction, 19,2 over 8 |
| `$3^2$`, `$10^{6}$` | powers |
| `$\sqrt{81}$` | a square root |
| `$2,5 \cdot 8$`, `$3 \times 4$` | multiplication |
| `$65^\circ$` | degrees |
| `$\pi$`, `$\approx$` | π, ≈ |
| `$-8$` | a true minus sign (−) |

`\$` writes a dollar sign. `yaroo textbook check` reports any other command
and any `$` or `**` that is never closed. Pictures (`image`, `original`) are paths inside
the book's folder; the reader embeds them, so it still works offline.

## Work flow

1. **Import** the PDF: `yaroo textbook import book.pdf --id … --subject …
   --language …` (add `--page-images` for a picture of every page), or a
   folder of page photos: `yaroo textbook import photos/ --id … --subject …
   --language …`, one empty page per photo in file-name order. Yaroo writes
   a draft and never overwrites one that exists.
2. **Review** page by page against the page itself (PDF page or photo): fix the text, mark headings,
   exercises, notes, tables and figures, set `printed`, add the `outline`
   and `credit`, mark empty pages `blank`, and set `"checked": true`.
3. **Check**: `yaroo textbook check <id> --source book.pdf`.
4. When every page is checked, set `"status": "reviewed"`.
5. **Build** the AI Book (pictures that are missing stop the build): `yaroo textbook build <id>`.

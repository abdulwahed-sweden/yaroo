# Changelog

All notable changes are listed here. Versions follow [Semantic Versioning](https://semver.org).

## Unreleased

Learn with AI on every page, Swedish lessons for grades 4–6 and 7–9, figures, languages and levels kept apart, and a more natural reading voice.

- A learner can have a language: `yaroo learner add "Omar" --language sv`
  or `yaroo learner language omar sv`. `yaroo next` and the suggestion after
  a lesson then only offer lessons in that language. Without one, the
  suggestion after a lesson stays in that lesson's language.
- The site keeps languages apart: the front page asks for the language, and
  each language has its own library page (`library/<language>.html`) with
  only its own books and lessons. `yaroo site --only sv` builds a site with
  one language.
- `yaroo units --language sv` lists the lessons in one language.
- A learner can have a level: `--level 4-6` or `yaroo learner level omar
  7-9`. Suggestions then only come from lessons at that level.
- 15 Swedish lessons for grades 7–9 in mathematics, physics, chemistry and
  biology, from SweetLearn's drafts, converted and checked against
  Skolverket's current text, in four books: `math.grade-7-9.sv`,
  `physics.grade-7-9.sv`, `chemistry.grade-7-9.sv` and
  `biology.grade-7-9.sv`. They are drafts no teacher has reviewed yet.
- **Book reconstruction** (stage 1 of the AI Book): `yaroo textbook import`
  makes a draft from a PDF with Poppler's `pdftotext`, one page per PDF
  page, guessing nothing; `yaroo textbook check` checks that every source
  page is there in order, the content is valid and, with `--source`, that
  the PDF is the same file; `yaroo textbook build` writes the AI Book: an
  offline reader (contents, search, text size, Previous / Next, print or
  save as a new PDF), Markdown and JSON, and the pages of the lessons added
  to the book. Added lessons are marked "Added by Yaroo", apart from the
  book's own content. Drafts and protected books say so on the cover.
  Rebuilt textbooks live in `textbooks/`, outside Git. The format is in
  `docs/TEXTBOOK_FORMAT.md`, with an open example in `examples/textbooks/`.
- Textbooks can show maths (fractions, powers, roots, degrees, a true minus
  sign) with a small notation between `$` signs, and **bold** words.
  Exercises can have sub-tasks `a)`, `b)`, … and a box of choices, and
  figures can carry an image cut from the page. A page can carry its
  original photo and a list of places still to check against it; a book can
  be rebuilt from photos of its pages (`"kind": "photos"`).
- `yaroo textbook import` also takes a folder of page photos (one empty
  page per photo, with the photo), and `--page-images` saves a picture of
  every PDF page with Poppler's `pdftoppm` to compare each page with.
- One textbook, every format: `yaroo textbook build` writes a light reader
  (`index.html`, no page photos) and a review reader (`review.html`, with
  every original page photo and the cut-out under each redrawn picture);
  `--pdf` also makes `book.pdf` from the light reader with a Chrome,
  Chromium or Edge browser, one sheet per book page after a cover, text kept as text
  (the reader's own navigation contents is not printed).
- Arabic books: the importer repairs Arabic text from PDFs (letters stored
  as presentation forms become ordinary letters; hidden direction marks are
  removed), and readers of Arabic-script books embed Noto Naskh Arabic
  (OFL) with more room between lines. Chapters named "الفصل …" get chapter
  colours. New subject `law` and level `university`, named in every
  interface language.
- A book design for every rebuilt book (`docs/BOOK_DESIGN.md`): it looks
  like a printed school book, only easier to read: white pages, Lexend
  (embedded, OFL) in dark, clear weights, chapter colours, bold exercise
  numbers, the book's page number at the foot, contents with dotted
  leaders, drawings beside their task. A printed page shrinks by 15% at
  most and otherwise goes on to a second sheet. Places to check, picture
  descriptions and source page numbers are shown only in the review reader.
- Pictures can be redrawn as SVG (`image`) with the cut-out kept as
  `original`; tables can have no header row (`"header": false`); a page can
  be printed in 2 or 3 `columns`; long lists of short words go in columns.
- **Learn with AI** on every lesson page (an early test of handing a unit to
  an AI assistant, not a finished stage): one button copies the lesson pack,
  ready to paste into any AI chat. The pack now keeps the AI inside the
  lesson (no outside facts, topics or goals), asks for honest judging (an
  answer the AI gave first does not count), keeps messages short, starts the
  lesson at once and writes the report's summary in the lesson's language.
  The page still works offline and sends nothing.
- The plan has a new stage, *AI Book* (`docs/PLAN.md`, section 6b), in
  seven steps that start from the book. Rebuilt school textbooks will live
  in `/textbooks`, outside Git.
- 5 new Swedish mathematics lessons for grades 4–6, written for Yaroo from
  Skolverket's central content: place value and decimals; percent,
  fractions and decimals; perimeter and area; mean, median and mode; simple
  equations. With the two fraction lessons they make the book
  `math.grade-4-6.sv`. They are drafts no teacher has reviewed yet.
- Number answers may group thousands with a space, as Swedish does:
  `12 500` counts as 12500.
- Figures in lessons: a `figure` item with a description in words and,
  optionally, a drawing that Yaroo makes itself (number line, fraction bar
  or circle, chain of steps, series or parallel circuit, grid of squares
  for area). Pages show the
  drawing; the terminal shows the description.
- The electricity sample lesson is now under the subject `physics`
  (version 1.1), next to the other physics lessons.
- New subjects have names in every interface language: Fysik, Kemi,
  Biologi.
- A test plays every lesson with its right answers, so a mistake in an
  answer key cannot fail a learner who is right.
- Read aloud on pages picks the most natural voice the device has for the
  lesson's language, reads a little slower, and says fractions and minus
  signs as words. The user guide explains how to get natural voices on each
  kind of device, and Piper voices for Swedish and Arabic in the terminal.

## 1.1.0 — 2026-12-21

Lessons in Swedish and Arabic, and an interface that speaks the lesson's
language.

- The words around a lesson ("Goal", "Correct!", "Hint", "Read aloud", the
  names of the stages and states, the tutor chat labels, the page footer)
  now follow the lesson's language: English, Swedish and Arabic, with
  English for any other language. All the words live in the new `phrases`
  module, one table per language. Teacher tools stay in English.
- Learners can skip a question with the word of their language (`hoppa`,
  `تخطي`); `skip` still works everywhere. Choices can be separated with the
  Arabic comma (`١، ٣`).
- After a lesson, the next suggestion is a lesson in the same language when
  there is one.
- `yaroo site --language sv` writes the front page of the site in Swedish
  (or `ar`, right to left). Unit and book pages use their own language.

- The three sample lessons now also come in Swedish (`….sv`) and Arabic
  (`….ar`), linked to the same Skolverket goals, with a book per language:
  `math.fractions.sv` and `math.fractions.ar`.
- Answers typed with Arabic-Indic digits (`٣/٤`, `٠٫٢`) are read like
  `3/4` and `0.2`, in the terminal and in exported pages. Arabic text
  answers are compared without diacritics and with common spelling variants
  made equal.
- How to translate a lesson: `docs/UNIT_FORMAT.md`, section 9.
- `tests/languages.rs` keeps every translation in step with its original.

Files, commands and the meaning of evidence are unchanged (see the stability
promise in `docs/PLAN.md`, section 8). For people who use Yaroo as a Rust
library: `Suggestion::reason` is now a method, with the reason itself in
the new field `why`, and `voice::hear` takes the interface words as its
first argument.

## 1.0.0 — 2026-12-21

First stable release.

- Ready-made programs for Windows, macOS (Apple and Intel chips) and Linux
  (PC and 64-bit ARM such as Raspberry Pi), each packed with the sample
  lessons, the sample book and the documentation. The Linux programs are
  static and run on any distribution.
- Stability promise for 1.x: older files keep working, commands are not
  removed, and evidence keeps its meaning (see `docs/PLAN.md`, section 8).
- CI now tests on Linux, macOS and Windows, and on the oldest supported Rust
  (1.85). Releases are built from version tags by
  `.github/workflows/release.yml`.
- Install instructions for the ready-made programs in the README and the
  user guide; how to make a release in `CONTRIBUTING.md`.

Everything from 0.1 to 0.6 is included: lessons and progress, teacher tools,
curriculum links, books and editions, the optional local AI tutor, and voice
and accessibility.

## 0.6.0 — 2026-12-21

Voice and accessibility.

- Exported pages and the site: a "Read aloud" button on each part, using the
  browser's own speech (hidden where there is none); answer fields named by
  their question for screen readers; visible keyboard focus.
- `yaroo learn --speak` and `yaroo tutor start --speak`: read everything
  aloud with a speech program on the computer (espeak-ng, `say`, Windows'
  voice, found automatically; or any command in `YAROO_SPEAK_COMMAND`, such
  as Piper).
- `--listen`: answer by speaking through a command in
  `YAROO_LISTEN_COMMAND` (for example whisper.cpp). Press Enter on an empty
  answer; what was heard is shown and confirmed before it counts.
- `yaroo voice check` tests both.
- No new dependencies.

## 0.5.0 — 2026-12-21

Optional local AI tutor.

- `yaroo tutor start <unit>`: learn by chatting with a language model on any
  OpenAI-compatible server (llama.cpp, Ollama, …), taught with the unit's
  lesson pack. Type `/end` to finish.
- At the end the tutor writes a report; it is saved with the conversation as
  a tutor note in `yaroo-data/tutor/`, with the suggested state read from it.
  Tutor notes never change progress.
- `yaroo tutor notes [-l|-g] [--conversation]` reads the notes;
  `yaroo progress` says when notes exist.
- `yaroo tutor check` shows whether the server answers and its models.
- Servers that are not on this computer are refused unless
  `--allow-remote`. The learner's name and progress are never sent. An
  optional key is read from `YAROO_TUTOR_KEY` only. Settings:
  `--url`/`YAROO_TUTOR_URL`, `--model`/`YAROO_TUTOR_MODEL`, `--timeout`.
- No new dependencies.

## 0.4.0 — 2026-12-21

Lesson library.

- Books: `books/<id>.json` lists units in teaching order, in sections.
  `yaroo book list`, `yaroo book show <book> [-l <learner>]`, and
  `yaroo next --book <book>` to stay inside one book. `yaroo validate` checks
  books (unknown or repeated units are errors, a unit before its prerequisite
  is a warning).
- Versions and editions: units may have a `version`. `yaroo edition publish`
  freezes it with a SHA-256 fingerprint in `editions/`; `yaroo edition list`
  shows published versions. Changed content under a published version, or an
  older version, is refused, and `yaroo validate` warns about unpublished
  changes.
- Sessions record the unit's version and fingerprint. Older session files
  load unchanged.
- `yaroo site`: the whole library as an offline website. Exported pages now
  show the unit's version and fingerprint.
- `yaroo units` shows each unit's version. The sample units are version 1.0;
  a sample book `math.fractions` is included.
- New dependency: `sha2`, for fingerprints.

## 0.3.0 — 2026-12-21

Curriculum links.

- `yaroo curriculum subjects|import|list|show`: find, download and read
  compulsory-school subjects from Skolverket's open Syllabus API. Imported
  subjects are kept in `curriculum/` and work offline.
- `yaroo validate` checks `curriculum_refs` against imported subjects:
  unknown codes are errors, changed quotes are warnings.
- `yaroo coverage`: which official targets the units teach, per subject and
  grade span, as Markdown.
- Fixed the sample unit `math.fractions.equivalent`, which quoted the wrong
  official target; `math.fractions.compare` now has a curriculum reference.
- New dependency: `ureq`, used only for importing.

## 0.2.0 — 2026-12-21

Teacher tools.

- `yaroo review`: a review queue for open (written) answers, shown with the
  unit's rubric. A review is stored with the answer and counts as evidence;
  progress follows it unless newer evidence or a teacher decision exists.
- `yaroo group create|add|remove|list`: groups of learners, for example a class.
- `yaroo report`: progress report for a learner, a group or everyone, as
  Markdown or CSV.
- `--learner` now also works after `yaroo progress set`.
- `yaroo progress` counts only open answers that still wait for review.
- Data files from 0.1 load unchanged.

## 0.1.0 — 2026-12-20

First release.

- Lesson format (`unit`) with objective, success criteria, curriculum
  references, prerequisites, misconceptions and six kinds of stage.
- Answer checking for choice, number, text, fraction and open questions, with
  fraction misconception diagnosis.
- Learners, five neutral states, recorded sessions and teacher overrides,
  stored as plain JSON files.
- Commands: `units`, `show`, `validate`, `learner add|list`, `learn`, `next`,
  `progress`, `progress set`, `pack`, `export`.
- Offline single-file HTML export with right-to-left support.
- Three sample units, unit and end-to-end tests, and CI.

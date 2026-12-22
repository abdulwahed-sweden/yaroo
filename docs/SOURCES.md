# Sources — what Yaroo takes from earlier projects

Yaroo is a new project. No code was copied wholesale; each idea below was
re-implemented in a smaller, simpler form.

| Project | What it does | What Yaroo keeps | What Yaroo leaves out |
| :-- | :-- | :-- | :-- |
| **sweetlearn-core** (Rust) | Curriculum-grounded learning engine with tutor sessions, lesson packs and MCP | How Skolverket's central content is split into coded targets (`<subject>/<span>/<area>/<n>`), so codes match SweetLearn's; the learning loop (curriculum → learner → progress → next target → session → history); the five neutral learning states; portable lesson packs for any AI chat; private learner data kept out of Git | Multi-provider AI clients, MCP servers, session binding protocol, live curriculum cache |
| **sweetlearn-platform** (Rust) | Full web platform with units, editions, books, roles and evidence gate | The learning-unit format (objective, success criteria, stages, misconceptions); answer-key checking; fraction misconception diagnosis; "evidence, not activity"; no gamification; humans keep authority; books and immutable editions, as plain files with a SHA-256 fingerprint (0.4) | PostgreSQL, web server, accounts and roles, authoring workflow |
| **zadi** (Python) | Offline Arabic university books as single HTML files | One self-contained offline HTML file per lesson; mobile-friendly reading; right-to-left support; works with weak internet and power cuts; a catalogue site of linked offline pages (0.4); the rules for rebuilding a book from its PDF (the source is the evidence, every source page is a page with its number, no guessed structure, a draft stays a draft until a person checks it, additions apart from the original) and the reader's tools (contents, search, text size, Previous / Next, print to A4) for the AI Book | Its Python extraction tools and font repairs, which are specific to its books; Yaroo uses Poppler's `pdftotext` instead |
| **local-arabic-tutor** (Python) | Fully local Arabic voice tutor with llama.cpp, Whisper and Piper | Local-first and no-API-key philosophy; Arabic as a first-class language; optional local AI (0.5: `yaroo tutor` with llama.cpp) and voice (0.6: `--speak` and `--listen` with Piper and whisper.cpp) | Windows launch scripts, bundled model servers |
| **classrooms** (Rust) | School management: courses, teachers, students, enrollments | The idea of simple learner records and, later, groups of learners (roadmap 0.2) | Web framework, admin UI, Postgres schema |
| **mcp-server-schools** (Rust) and **student-mcp-server** (Python) | Student record APIs with statistics | Input validation and simple statistics over learner records | Docker, HTTP API, GPA-style grading |
| **Skolverket-MCP** (TypeScript, fork) | Access to Sweden's open school APIs | Skolverket's Syllabus API as the first curriculum source (0.3) | The MCP server itself |
| **sweetlearn** (static site) | Public demo of SweetLearn's local page | The value of a page that needs no server | — |

## Lessons taken from earlier projects

Fifteen Swedish lessons for grades 7–9 come from the **sweetlearn-platform**
content drafts (`data/units/`): mathematics (decimals, the number line,
negative numbers, adding fractions, the equals sign, polygons), physics
(series and parallel circuits, forces), chemistry (the atom, substances,
chemical reactions) and biology (the cell, photosynthesis, the microscope).
They were converted to Yaroo's format by hand-checked rules, not copied:

- English ids ending in `.sv`, Yaroo subjects (`math`, `physics`,
  `chemistry`, `biology`) and level `7-9`;
- choice answers numbered from 1; decimal answers written as text became
  number answers, so `13,25` and `13.25` both count;
- figures became Yaroo figures: number lines, fraction bars, chains of steps
  and circuits are drawn, the others (cell, atom, molecules, forces,
  triangle) keep their description in words;
- formulas became plain text (`koldioxid + vatten → glukos + syre`), the
  microscope experiment became text with materials, steps and safety, and
  the one "upload a photo" check became an open answer with the same rubric;
- every curriculum quote was checked against Skolverket's current text
  (`yaroo validate` with GRGRMAT01, GRGRFYS01, GRGRKEM01 and GRGRBIO01
  imported: no differences), and a test plays every lesson with its right
  answers.

One draft, *Ström, spänning och resistans*, was already in Yaroo as
`science.electricity.circuit.sv` and was not taken again.

**These lessons are drafts that no teacher has reviewed yet.** Their books
say so. Have a teacher look at them before relying on them.

## Lessons written for Yaroo

The earlier projects had no lessons for grades 4–6 beyond fractions, so five
Swedish mathematics lessons were written for Yaroo from Skolverket's central
content for grades 4–6 (GRGRMAT01): place value and decimals
(`taluppfattning-och-tals-anvandning/2`), percent, fractions and decimals
(`/4`, `/5`), perimeter and area (`geometri/3`), mean, median and mode
(`sannolikhet-och-statistik/4`) and simple equations (`algebra/1`, `/3`).
Every quote was checked with `yaroo validate` against the imported text.
They are drafts as well, and their book says so.

Reviewed and excluded because they are not about education: **lursystem**
(whistleblower case handling).

## Third-party files

| File | What it is | Licence |
| :-- | :-- | :-- |
| `src/aibook/fonts/lexend-500.woff2`, `lexend-700.woff2` | The Lexend typeface (Latin), from the Fontsource package `@fontsource/lexend` 5.3.1; embedded in every AI Book reader and PDF (see `BOOK_DESIGN.md`) | SIL Open Font License 1.1, copied in `src/aibook/fonts/OFL.txt` |
| `src/aibook/fonts/naskh-500.woff2`, `naskh-700.woff2` | Noto Naskh Arabic (Arabic script), from `@fontsource/noto-naskh-arabic` 5.3.1; embedded only in books in Arabic script | SIL Open Font License 1.1, copied in `src/aibook/fonts/OFL-naskh.txt` |

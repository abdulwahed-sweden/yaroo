# Yaroo — Project Plan

## 1. Vision

**Yaroo is a simple, offline-first learning tool.** A teacher (or a parent, or
the learner) writes short lessons as plain files. A learner works through them
in the terminal, in any AI chat, or in a single offline web page. Yaroo
remembers what the learner has shown they understand and suggests what to
learn next.

One sentence to remember:

> **Write a lesson once. Learn it anywhere. Remember what was understood.**

## 2. Guiding principles

| Principle | What it means in practice |
| :-- | :-- |
| **Simple first** | One program, one command per task, plain JSON files. No database, no server, no account. |
| **Offline first** | Everything works without internet. Lessons can be exported as one self-contained HTML file that opens on any phone. |
| **Evidence, not activity** | Progress changes only from answers to assessment questions, never from time spent or pages opened. |
| **Humans decide** | A teacher can always review and override a learner's state. AI can help teach, but never owns the content or the progress. |
| **AI-independent** | A lesson can be exported as a ready-to-paste prompt for any AI assistant. Yaroo itself needs no AI provider and no API key. |
| **Calm learning** | No points, streaks, leaderboards or percentages. Five neutral states describe where a learner is. |
| **Private by default** | Learner data stays in a local folder on your own machine. Nothing is sent anywhere unless you ask for it (importing a curriculum, or an AI server you choose). |
| **Any language** | Lessons declare their language. Right-to-left languages such as Arabic are fully supported in exports. |

## 3. Who it is for

- **Learners** — work through a lesson, get hints and feedback, see what to do next.
- **Teachers and parents** — write lessons, check progress, review open answers, override states.
- **Authors** — validate lesson files before sharing them.

## 4. Where the ideas come from

Yaroo was designed by reviewing the existing education projects in this
account and keeping the strongest, simplest idea from each one. See
[SOURCES.md](SOURCES.md) for the full mapping.

## 5. Scope of version 0.1

Included:

1. A documented **lesson format** (`unit`) with objective, success criteria,
   curriculum references, prerequisites, misconceptions and staged content.
2. **Automatic answer checking** for choice, number, text and fraction
   questions, with misconception diagnosis for fractions.
3. **Learners and progress** stored as local JSON files.
4. **Interactive terminal lessons** (`yaroo learn`).
5. **Next-step suggestion** based on prerequisites and state (`yaroo next`).
6. **Teacher override** of a state with a note (`yaroo progress set`).
7. **AI lesson pack**: a prompt for any AI chat (`yaroo pack`).
8. **Offline HTML export** that works on phones without internet (`yaroo export`).
9. **Validation** of lesson files with clear error messages (`yaroo validate`).
10. Sample lessons, tests and CI.

Not included (on purpose, to stay simple): user accounts, a web server, a
database, built-in AI calls and grading. (0.5 added an optional tutor that
calls a model the user runs; Yaroo itself still contains no AI.)

## 5b. Scope of version 0.2 — Teacher tools

1. **Review queue** (`yaroo review`): open answers are shown with the unit's
   rubric; the teacher marks them correct or incorrect with a note. Reviewed
   answers count as evidence.
2. **Groups** (`yaroo group create|add|remove|list`): named lists of learners,
   usable with `review` and `report`.
3. **Reports** (`yaroo report`): learners × units overview, totals per unit,
   answers waiting for review and teacher notes, as Markdown or CSV.

## 5c. Scope of version 0.3 — Curriculum links

1. **Import** (`yaroo curriculum subjects|import|list|show`): compulsory-school
   subjects from Skolverket's open Syllabus API, saved as local files with
   stable target codes.
2. **Reference checks** in `yaroo validate`: unknown codes are errors, changed
   quotes are warnings.
3. **Coverage** (`yaroo coverage`): every official target with the units that
   teach it, per subject and grade span.

Later: upper-secondary and adult-education courses, other countries'
curricula through the same file format.

## 5d. Scope of version 0.4 — Lesson library

1. **Books** (`yaroo book list|show`, `yaroo next --book`): units collected in
   teaching order, in sections, checked by `yaroo validate`.
2. **Editions** (`yaroo edition publish|list`): a unit's `version` is frozen
   with a SHA-256 fingerprint; every session records the version and
   fingerprint it used; `yaroo validate` warns when published content changed.
3. **Offline site** (`yaroo site`): all units and books as linked HTML pages
   that work without internet.

## 5e. Scope of version 0.5 — Local AI tutor (optional)

1. **Tutor chat** (`yaroo tutor start <unit>`): a conversation with a model on
   any OpenAI-compatible server (llama.cpp, Ollama, …), taught with the unit's
   lesson pack.
2. **Tutor notes** (`yaroo tutor notes`): the chat and the tutor's report,
   with a suggested state, kept in `yaroo-data/tutor/`. Never evidence.
3. **Privacy guards**: local servers only unless `--allow-remote`; no learner
   name or progress is sent; any key is read from the environment only.
4. **Check** (`yaroo tutor check`): is the server reachable, which models.

## 5f. Scope of version 0.6 — Voice and accessibility

1. **Read aloud in pages**: a button on each part of exported pages and the
   site, using the browser's own speech.
2. **Accessible pages**: answer fields named by their question, announced
   feedback, visible keyboard focus.
3. **Speaking in the terminal** (`--speak` on `learn` and `tutor start`):
   through espeak-ng, `say`, Windows' voice, Piper or any command.
4. **Answering by speaking** (`--listen`): through any listen command such
   as whisper.cpp; every spoken answer is confirmed before it counts.
5. **Check** (`yaroo voice check`).

## 6. Roadmap

| Phase | Goal | Main items |
| :-- | :-- | :-- |
| **0.1 — Foundation** ✅ | A complete, small, offline tool | Everything listed in section 5 |
| **0.2 — Teacher tools** ✅ | Help the adult in the room | Review queue for open answers, simple groups of learners, progress report export (Markdown / CSV) |
| **0.3 — Curriculum links** ✅ | Connect lessons to official goals | Optional import of curriculum targets (first provider: Sweden's Skolverket open API), coverage report per subject |
| **0.4 — Lesson library** ✅ | Share and reuse lessons | Books (ordered collections of units), versioned unit editions with checksums, library export as one offline HTML site |
| **0.5 — Local AI tutor (optional)** ✅ | Talk to a tutor without the cloud | Optional connector to any OpenAI-compatible local endpoint (for example llama.cpp), AI reports kept separate from evidence |
| **0.6 — Voice and accessibility** ✅ | Learn by listening and speaking | Read-aloud in exports, optional local speech-to-text and text-to-speech |
| **1.0 — Stable release** ✅ | Easy to get, safe to rely on | Ready-made programs for Windows, macOS and Linux (also Raspberry Pi), tests on all three systems and on the oldest supported Rust, the stability promise in section 8 |
| **1.1 — Own language** ✅ | Learn in Swedish or Arabic from start to end | The sample lessons and books in Swedish and Arabic, answers in Arabic digits, the interface words in the lesson's language |

## 6b. Next: AI Book

The next stage turns Yaroo around a **book**. The book is the foundation;
learning units and AI are tools that add to its value. Yaroo must never
become only a prompt generator.

The stages follow the project roadmap, in this order. Each stage must be
useful by itself before the next one starts.

| # | Stage | Goal | Builds on | Status |
| :-- | :-- | :-- | :-- | :-- |
| 1 | **Book reconstruction** | Rebuild a textbook from its PDF as clean, structured content, page by page, with the source page numbers kept. Output in several formats: the AI Book (HTML), a new PDF (printed from it), Markdown and JSON. A machine draft is never called reviewed | Zadi's extraction and review rules | Method approved on 8 pages of a real school textbook (rebuilt from photos, kept private): text and maths rebuilt as text, pictures redrawn as SVG only when every measure is printed on them, otherwise kept as cut-outs; light reader, review reader with the original photos, and a PDF, all from one `book.json`. Book design approved as the standard for every book (`BOOK_DESIGN.md`). The whole book waits for its remaining pages |
| 2 | **AI Book** | The rebuilt book as a light interactive reader: same content and pages, easy to move around, works offline without AI. Any part of it can be chosen and handed to an AI assistant | Zadi's reader, `site` | Started: the reader works offline (contents, search, text size, Previous / Next, print). Choosing a part for an AI assistant is not there yet |
| 3 | **Learning units in the book** | Learning units placed in a book next to the pages they support, clearly apart from the original content. Units have controlled flexibility: *how* may change, *what* may not | `unit`, `book`, SweetLearn's units | Partly there: units and unit books exist |
| 4 | **Teaching studio** | The teacher or parent *chooses* level, style, language support, parts and assessment; writing is the last resort | units | Not started |
| 5 | **Prompt compiler** | One teaching package from its sources, each with a clear authority: the textbook says *what* to teach, the unit says *what must be understood*, the studio says *how*. Conflicts are found before anything is sent. Optional picture of the page | `pack`, stages 1–4 | Early test only (see below) |
| 6 | **AI learning session** | The AI teaches inside the limits and assesses honestly at the end; an optional short result the family keeps | stage 5 | Early test only (see below) |
| 7 | **Personal learning library** | Each learner's own subjects and books. Accounts come only here | everything above | Not started |

**Early test, not a finished stage:** every lesson page has a *Learn with
AI* box that copies the unit's lesson pack for any AI chat (strict limits,
honest judging, a report at the end). It tested the hand-over from a unit to
an AI assistant, with good results. It stays in Yaroo. It does not complete
stage 2, 5 or 6: those start from the book.

Rules for this stage:

- The book works without internet and without AI. AI adds value; it is never
  required.
- A textbook's original content is fixed: never summarised, reworded or
  guessed. Additions (units, notes, AI) are kept apart from it and marked.
- A machine draft is a draft until a person has checked it page by page.
- Assessment is honest: no flattery, no pretending to understand.
- Protected textbook content stays outside the repository (`/textbooks` is
  ignored by Git) until its rights holders give a licence.
- No accounts or learner management before stage 7.

Ideas after 1.0 come from the people who use Yaroo. Each one must still pass
the principles in section 2.

Each phase must keep the principles in section 2. If a feature makes Yaroo
harder to use for a beginner, it belongs behind an option or outside the core.

## 7. Definition of done (for every change)

- The tests pass on Linux, macOS and Windows, and on Rust 1.85 (CI checks all).

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
  `cargo test` pass.
- The user guide and the glossary still describe the program truthfully.
- New names follow [GLOSSARY.md](GLOSSARY.md).
- Sample lessons still pass `yaroo validate`.

## 8. Stability promise (from 1.0)

Within version 1.x:

1. **Files keep working.** Lessons, books, editions, imported curricula and
   everything in the data folder that an older 1.x version wrote are read by
   every newer 1.x version. New fields are always optional.
2. **Commands keep working.** Commands and options are not removed or
   renamed. New ones may be added.
3. **Evidence keeps its meaning.** The five states and the rules that turn
   assessment answers into a state do not change.

Not promised: a file that uses a field added in a newer version is refused by
an older version (`yaroo validate` names the field), and the exact wording of
messages may improve. A change that breaks a promise needs version 2.0.

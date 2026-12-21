# Architecture

Yaroo is one Rust crate: a small library (`src/lib.rs`) and one command-line
program (`src/main.rs`). It has six dependencies: `serde`, `serde_json`,
`clap`, `anyhow`, `ureq` and `sha2` (for content fingerprints). There is no async runtime and no database.
Network code lives in two places only, both optional:
`curriculum::skolverket::get` (for `yaroo curriculum subjects|import`) and
`tutor::Endpoint` (for `yaroo tutor`, normally on the same computer). Both use
the operating system's certificate store; the standard proxy variables are
used except for servers on this computer, which are always reached directly.

## The learning loop

```text
  units/*.json ──► Library ──► yaroo learn ──► answers ──► Session
                     │                                        │
                     │                          state_from_evidence
                     │                                        ▼
                     └──────────► suggest_next ◄────── Progress ◄── teacher override
                                                              │
                                                     yaroo-data/*.json
```

1. **Library** — units are read from a folder and validated.
2. **Lesson** — the learner works through the stages; practice gives hints,
   assessment answers become evidence.
3. **Session** — the evidence is saved, and the state is computed from it.
4. **Progress** — the state per unit; a teacher may override it with a note.
5. **Next** — the next unit is chosen from states and prerequisites.

Side doors lead out of the library without touching progress:
**export** (one offline HTML page), **site** (all units and books as linked
offline pages), **pack** (prompt for an AI assistant), **edition**
(a frozen copy of a unit's version) and **tutor** (a chat with a local AI,
which leaves a tutor note beside the evidence, never in it).
**Voice** wraps the lesson and the tutor without changing them: a
`Narrator` speaks what is written each time the program waits for the
learner, and a `Listen` hook turns an empty answer into a spoken one that the
learner confirms. **Books** only order units; `next --book`
runs the same `suggest_next` rules over a book's units.

## Modules

| Module | Responsibility | Depends on |
| :-- | :-- | :-- |
| `unit` | Lesson format, `Library`, `validate` | `answer` |
| `answer` | `AnswerKey`, checking, `Verdict`, fraction diagnosis | `phrases` |
| `progress` | `Learner`, `Group`, `State`, `Session`, `Review`, `Progress`, `suggest_next`, `suggest_next_in` | `answer`, `phrases`, `unit` |
| `book` | `Book`, `Section`, `Shelf`, book checks | `unit` |
| `edition` | `Edition`, publishing rules, change checks | `unit`, `clock` |
| `store` | The data folder (read and write JSON safely) | `progress`, `tutor`, `clock` |
| `phrases` | The learner's interface words, one table per language (`EN`, `SV`, `AR`) | `unit`, `progress` (names only) |
| `lesson` | Interactive terminal lesson, text outline | `unit`, `answer`, `phrases`, `progress`, `voice` |
| `review` | Interactive review of open answers | `store`, `unit`, `answer` |
| `report` | Progress report as Markdown or CSV | `progress`, `unit` |
| `pack` | Lesson pack (Markdown prompt) | `unit` |
| `export` | Offline HTML page (style and script embedded) | `unit`, `answer`, `phrases` |
| `site` | Offline website: index, book pages, unit pages | `export`, `book`, `phrases`, `unit` |
| `textbook` | `Textbook` (rebuilt from its source, page by page), blocks, additions, checks | `unit`, `notation` |
| `reconstruct` | A draft textbook from a PDF, through Poppler's `pdftotext` (and `pdfinfo` for the title, if there) | `textbook` |
| `aibook` | The AI Book from one textbook: light and review readers (HTML + `aibook/reader.css`, `reader.js`; pictures embedded), PDF through a headless Chrome/Chromium/Edge, Markdown | `textbook`, `notation`, `export`, `phrases`, `unit` |
| `notation` | Maths (`$\frac{a}{b}$`, powers, roots, degrees) and bold in textbook text: checks, HTML, plain text | `export` |
| `tutor` | AI tutor conversation, `Endpoint` (OpenAI-compatible client), `TutorNote` | `pack`, `phrases`, `progress`, `unit`, `voice` |
| `voice` | `Speaker`, `Listener`, `Narrator`, spoken-answer confirmation | `phrases` |
| `curriculum` | Official curricula: model, Skolverket import, reference checks, coverage | `unit` |
| `clock` | ISO 8601 timestamps without extra crates | — |
| `main` | Command-line parsing and printing only | all |

Rules that keep the code simple:

- **Logic lives in the library; `main.rs` only connects commands to it.**
- **Input and output are passed in.** `lesson::run` takes any reader and
  writer, so tests drive a full lesson with a string.
- **Pure functions decide.** `state_from_evidence` and `suggest_next` read data
  and return a value; only `store` writes files.
- **One name per idea** (see [GLOSSARY.md](GLOSSARY.md)).

## Data folder

```text
yaroo-data/
  learners/sara.json                                  { id, display_name, created_at }
  progress/sara.json                                  { units: { <unit id>: { state, source, updated_at, note, sessions } } }
  sessions/sara/20261220T140509Z-math.fractions.equivalent.json   { learner, unit, started_at, finished_at, evidence, state, unit_version, unit_fingerprint }
  groups/class-5a.json                                { id, display_name, members, created_at }
  tutor/sara/20261221T101500Z-math.fractions.equivalent.json      { learner, unit, unit_version, unit_fingerprint, model, started_at, finished_at, messages, report, suggested_state }
```

Curricula live in their own folder, beside the units:

```text
curriculum/
  skolverket.GRGRMAT01.json    { source, subject_code, subject_name, language, url, fetched_at, spans: [ { span, areas: [ { slug, title, targets: [ { code, text } ] } ] } ] }
```

Books and editions are content, not learner data, and can be kept in Git:

```text
books/
  math.fractions.json                          { id, title, description, language, sections: [ { title, units } ] }
editions/
  math.fractions.equivalent/1.0.json           { unit_id, version, fingerprint, published_at, unit }
```

A reviewed open answer carries `"review": { "verdict", "note", "reviewed_at" }`
inside its session file. Files from older versions load unchanged: every new
field is optional.

Files are written to a temporary file first and then renamed, so a crash never
leaves half a file. All files are pretty-printed JSON that a person can read.

## Decisions

| Decision | Why |
| :-- | :-- |
| Files instead of a database | Easy to install, back up, inspect and move. Enough for a family or a class. |
| Practice is never evidence | Hints and retries are for learning; only first-try assessment answers show understanding. |
| Open answers count only after review | Only a person can judge them. The review is stored next to the answer, so the evidence stays in one place. |
| A review updates progress only from the latest session | Newer evidence and a teacher's own decision always say more than a late review of an old answer. |
| Groups store ids, not copies | A learner's data lives in one place; groups can be changed freely. |
| Curricula are imported once and kept as files | Teaching and checking work offline; a file records exactly which version was used and when. |
| Target codes come from the official headings and order | The same code is produced on every import, matching the codes SweetLearn used. |
| A year with several official blocks gets the block kind in its span | No official content is dropped or merged (for example Moderna språk). |
| Curriculum text is not shipped in the repository | Its reproduction rights are Skolverket's; each user imports it, and tests use a short excerpt. |
| References to a subject that is not imported are not checked | Curricula stay optional; nothing fails for an author who does not use them. |
| A fingerprint is SHA-256 of the unit's JSON | Any change to content, however small, is visible; the same content always gives the same code. |
| An edition is never overwritten | A session that names version 1.0 must always point at the content the learner really saw. |
| Versions are numbers joined by dots | Easy to read and to compare (`1.10` is newer than `1.9`) without a semantic-versioning library. |
| A book only lists unit ids | A unit lives in one file and may be in many books; nothing is copied. |
| The site is plain files with relative links | It opens from a USB stick or any static host, with no server and no tracking. |
| Teacher override wins until the next session | Humans keep authority, and new evidence is still respected. |
| No built-in AI | The core stays free, private and offline. The lesson pack works with any assistant, and the tutor uses a model the user runs. |
| The tutor speaks the OpenAI-compatible API | One small client works with llama.cpp, Ollama, LM Studio, vLLM and others; no provider-specific code. |
| A tutor note is never evidence | A language model can be wrong; the teacher reads the note and decides. Notes live in `tutor/`, apart from sessions and progress. |
| Interface words follow the lesson's language | A learner sees one language from start to end. The words are Rust tables with the same fields, so a missing phrase is a compile error, not an English word on an Arabic page. Teacher tools stay English: one language to maintain for them. |
| Voice uses programs the user installs | No speech engine or model in Yaroo: it stays small, and any language or voice the user has works. |
| Text goes to the speak command on standard input | Lesson text can never change the command line. |
| Speaking happens at each flush | The lesson already flushes just before it waits for the learner, so it needs no voice code of its own. |
| A spoken answer is confirmed before use | Speech-to-text can be wrong, and assessment answers are evidence. |
| Read-aloud in pages uses the browser's speech | Offline on most devices, no files to ship; the button is hidden where speech is missing. |
| Remote AI servers need `--allow-remote` | A learner's messages must never leave the computer by mistake. |
| The tutor gets no learner name or progress | It needs only the lesson and the conversation. |
| The API key is read from the environment only | It is never written to disk or shown on the command line. |
| Export records nothing | A file shared on a phone must not pretend to be evidence or collect data. |
| Unknown JSON fields are rejected | Typos in lesson files are caught early by `yaroo validate`. |

## Testing

- Unit tests sit next to the code (`#[cfg(test)]`).
- `tests/end_to_end.rs` runs full lessons against the sample units, the data
  folder in a temporary directory, the lesson pack and the export.
- `tests/curriculum.rs` covers parsing, saving, reference checks, coverage
  and the real program offline (import from `tests/fixtures/`).
- `tests/library.rs` covers books, `next --book`, the edition rules,
  fingerprints in sessions, and the site (every link resolves, nothing loads
  from the network).
- `tests/languages.rs` checks that every translation of a sample teaches
  and checks the same as the original, and runs Arabic and Swedish lessons
  with Arabic digits and a decimal comma. It also checks that the terminal,
  the pages, the site and the tutor chat use the lesson's own words, with
  English for other languages.
- `tests/voice.rs` covers spoken answers (confirmed, corrected, failed),
  the tutor hearing speech, the real program with stand-in speak and listen
  commands, and the export page's accessibility markup.
- `tests/tutor.rs` covers the tutor conversation with a stand-in chat, the
  HTTP client against a fake server on 127.0.0.1, and the real program
  (notes saved, progress unchanged, remote servers refused). No model needed.
- `tests/teacher_tools.rs` covers groups, the review queue (including the
  rules for when progress follows a review), reports and old data files.
- The exported page's script mirrors `answer.rs`; keep the two in step when
  changing checking rules.

# Glossary — the words Yaroo uses

One name per idea, used the same way in documentation, command-line output,
JSON files and Rust code.

| Term | Rust type | Meaning |
| :-- | :-- | :-- |
| **Unit** | `Unit` | One lesson with exactly one learning objective. Stored as one JSON file. |
| **Unit id** | `Unit::id` | A stable, dotted, lower-case name: `<subject>.<topic>.<concept>`, for example `math.fractions.equivalent`. |
| **Library** | `Library` | A folder of unit files (default: `units/`). |
| **Objective** | `Unit::objective` | What the learner will be able to do after the unit, in one sentence. |
| **Success criterion** | `Criterion` | One observable sign that the objective is met. A unit has 1–4. |
| **Curriculum** | `Curriculum` | One subject's official content from one publisher, stored as a local file in `curriculum/`. |
| **Grade span** | `GradeSpan` | An official year grouping, for example `4-6`. Never split into single years. |
| **Area** | `Area` | A heading inside a grade span, for example "Algebra". |
| **Target** | `Target` | One item of official content, quoted word for word, with a code `<subject>/<span>/<area>/<n>`. |
| **Coverage** | `Coverage` | Which targets are taught by at least one unit. |
| **Curriculum reference** | `CurriculumRef` | A link to an official curriculum goal (source, code, quoted text). |
| **Version** | `Unit::version` | A unit's version number such as `1.0`, raised whenever published content changes. |
| **Fingerprint** | `Unit::fingerprint` | A SHA-256 code computed from a unit's content. Equal content, equal fingerprint. |
| **Edition** | `Edition` | One published version of a unit, frozen in `editions/<unit>/<version>.json`. Never changes. |
| **Learner language** | `Learner::language` | The language a learner learns in. When set, suggestions come only from lessons in that language. |
| **Learner level** | `Learner::level` | The grade span a learner learns at, such as `4-6`. When set, suggestions come only from lessons at that level. |
| **Figure** | `figure` item, `figure` module | A picture in a lesson: always a description in words, and, if Yaroo can draw it, a drawing (number line, fraction, steps, circuit). |
| **Interface language** | `phrases` module | The language of the words around a lesson (buttons, headings, feedback). It follows the unit's `language`; English, Swedish and Arabic have their own words, others get English. |
| **Translation** | (a unit) | The same lesson in another language, with the id `<original id>.<language>`, for example `math.fractions.equivalent.ar`. Same questions and answers, own progress. |
| **Book** | `Book` | Units collected in teaching order, in sections. One JSON file in `books/`. |
| **Section** | `Section` | A titled part of a book with units in order. |
| **Shelf** | `Shelf` | All books in the books folder. |
| **Site** | `site` module | The whole library as a folder of linked offline HTML pages. |
| **Prerequisite** | `Unit::prerequisites` | The id of a unit that should be understood first. |
| **Misconception** | `Misconception` | A common wrong belief and its correction. |
| **Stage** | `Stage` | One part of a unit. Kinds, in order: `intro`, `explanation`, `example`, `practice`, `assessment`, `summary`. |
| **Item** | `Item` | One piece of content inside a stage: `text`, `example`, `question` or `key_point`. |
| **Question** | `Question` | Something the learner answers. In `practice` it is for learning; in `assessment` it is evidence. |
| **Answer key** | `AnswerKey` | How a question is checked: `choice`, `number`, `text`, `fraction` or `open`. |
| **Verdict** | `Verdict` | The result of checking one answer: `correct`, `incorrect`, `unreadable` or `needs_review`. |
| **Learner** | `Learner` | A person who learns. Only a display name and an id are stored. |
| **Learner id** | `Learner::id` | A short lower-case name made from the display name, for example `sara`. |
| **State** | `State` | Where a learner is in one unit: `not_started`, `learning`, `needs_practice`, `understood`, `review_later`. |
| **Group** | `Group` | A named list of learner ids, for example a class. Leaving a group deletes nothing. |
| **Session** | `Session` | One recorded run of a unit by a learner: the answers given, the resulting state, and the unit's version and fingerprint. |
| **Review** | `Review` | A teacher's judgement (`correct` or `incorrect`, with a note) of one open answer. |
| **Review queue** | `PendingReview` | Open answers that no teacher has judged yet. |
| **Report** | `report` module | A progress overview for a learner, a group or everyone, as Markdown or CSV. |
| **Override** | `Override` | A state set by a teacher, with a note. Always wins over the automatic state until the next session. |
| **Data folder** | `Store` | Where learners, sessions and progress are kept (default: `yaroo-data/`). |
| **Tutor** | `tutor` module | The optional AI tutor: a language model on a server the user runs, taught with the unit's lesson pack. |
| **AI server** | `Endpoint` | A server that speaks the OpenAI-compatible chat API, normally on the same computer (llama.cpp, Ollama). |
| **Tutor note** | `TutorNote` | What a tutor conversation leaves for the teacher: the chat, the tutor's report and a suggested state. Never evidence. |
| **Lesson pack** | `pack` module | A Markdown prompt that lets any AI assistant teach one unit. Every lesson page offers it under **Learn with AI** (an early test). |
| **AI Book** | `aibook` module | A rebuilt textbook as a light offline reader, with Markdown and JSON copies; later it can hand any part of itself to an AI assistant. See `PLAN.md` 6b. |
| **Textbook** | `Textbook` | A book rebuilt from its source, page by page, with the source's page numbers. Its own content is fixed. See `TEXTBOOK_FORMAT.md`. |
| **Light edition / review reader** | `aibook::Reader` | The two readers made from one textbook: the light one for reading, printing and the PDF; the review one also shows every original page photo and original picture, for checking. |
| **To check** | `Page::to_check` | A place on a rebuilt page that a person must still compare with the original page. Nothing unreadable is guessed. |
| **Book reconstruction** | `reconstruct` module | Making a first draft of a textbook from its PDF. A draft guesses nothing and stays a draft until every page is checked by a person. |
| **Addition** | `Addition` | A learning unit placed next to a page of a textbook. Always shown as "Added by Yaroo", apart from the book's own content. |
| **Export** | `export` module | A single offline HTML file for one unit. |
| **Read aloud** | (export page) | The button on each part of an exported page that speaks it with the browser's own voices. |
| **Speak command** | `Speaker` | A program on the user's computer that reads text from standard input aloud (`--speak`). |
| **Listen command** | `Listener` | A program on the user's computer that records one answer and prints the words (`--listen`). |
| **Narrator** | `Narrator` | Writes to the screen and says aloud what was written each time Yaroo waits for the learner. |

## Naming rules

- Use the words above; do not invent synonyms (for example, never "lesson
  object", "module" or "chapter" for a unit, nor "course" for a book).
- File names for units and books are their id plus `.json`; editions are
  `<unit id>/<version>.json`.
- JSON keys and enum values are `snake_case`. Rust types are `PascalCase`.
- Command names are short English verbs or nouns: `learn`, `next`, `pack`.
- States are neutral. There is no "done", "failed" or "mastered".

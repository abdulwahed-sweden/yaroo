# Yaroo

**Write a lesson once. Learn it anywhere. Remember what was understood.**

Yaroo is a simple, offline-first learning tool written in Rust. Teachers,
parents and learners use one small program to:

- **learn** a lesson in the terminal, with hints and feedback;
- **see what to learn next**, based on what the learner has shown they understand;
- **export** a lesson as one HTML page that works on any phone without internet;
- **hand a lesson to any AI assistant** with a ready-made prompt;
- **collect lessons into books** and publish the whole library as an offline
  website;
- **chat with an optional AI tutor** that runs on your own computer;
- **listen and speak**: lessons can be read aloud, and answers can be spoken.
  Exported pages work with screen readers and the keyboard.

No account, no server, no database, no API key. Everything is plain files on
your own computer. The internet is needed only to import an official
curriculum, once. The AI tutor is optional and uses a model on your own
computer.

## Quick start

Download the ready-made program for Windows, macOS or Linux (including
Raspberry Pi) from the
[latest release](https://github.com/abdulwahed-sweden/yaroo/releases/latest),
unpack it, and open a terminal in the unpacked folder. No other software is
needed. See the [User guide](docs/USER_GUIDE.md#1-install) for details.

Or build it from source with [Rust](https://rustup.rs) 1.85 or newer:

```bash
git clone https://github.com/abdulwahed-sweden/yaroo.git
cd yaroo
cargo install --path .
```

Then, inside that folder (it contains sample lessons in English, Swedish and
Arabic in `units/`):

```bash
yaroo learner add "Sara"
yaroo next
yaroo learn math.fractions.equivalent
yaroo progress
```

That is all you need to start. Read the [User guide](docs/USER_GUIDE.md) for
every command.

## All commands

| Command | What it does |
| :-- | :-- |
| `yaroo units` | List the lessons in the library |
| `yaroo show <unit>` | Show a lesson as text, with answers (for teachers) |
| `yaroo validate` | Check lesson files for mistakes |
| `yaroo learner add <name>` | Add a learner |
| `yaroo learner list` | List learners |
| `yaroo learn <unit>` | Work through a lesson and record the result (`--speak` reads it aloud, `--listen` lets the learner answer by speaking) |
| `yaroo next` | Suggest what to learn next (`--book <id>` to stay inside one book) |
| `yaroo progress` | Show a learner's progress |
| `yaroo progress set <unit> <state> --note "..."` | Set a state by hand (for teachers) |
| `yaroo export <unit>` | Save a lesson as one offline HTML page |
| `yaroo pack <unit>` | Print a prompt that lets any AI assistant teach the lesson |
| `yaroo book list` | List the books: lessons collected in teaching order |
| `yaroo book show <book>` | Show a book's sections and lessons (`-l <learner>` adds states) |
| `yaroo edition publish <unit>` | Freeze the lesson's current version so it never changes |
| `yaroo edition list [unit]` | List published versions |
| `yaroo site` | Build the whole library as an offline website (a folder of HTML files) |
| `yaroo tutor start <unit>` | Learn by chatting with an AI tutor on your own computer (optional) |
| `yaroo tutor notes` | Read the tutor's notes for the teacher (never counted as evidence) |
| `yaroo tutor check` | Check that the local AI server answers |
| `yaroo voice check` | Check the speech programs used by `--speak` and `--listen` |
| `yaroo review` | Read and judge written answers that wait for a teacher |
| `yaroo group create <name>` | Create a group of learners, for example a class |
| `yaroo group add <group> <learner>...` | Put learners in a group (`remove` takes them out) |
| `yaroo report` | Progress report for a learner, a group or everyone (Markdown or CSV) |
| `yaroo curriculum subjects [word]` | Find subject codes at Sweden's Skolverket |
| `yaroo curriculum import <code>` | Download one subject's official curriculum for offline use |
| `yaroo curriculum show <code>` | Show its targets and their codes |
| `yaroo coverage` | Which official targets your lessons cover, and which are still open |

Add `--learner <id>` when there is more than one learner. Add `--help` to any
command for details.

## How progress works

Each learner has one of five calm, neutral **states** in each lesson:

`not_started` → `learning` → `needs_practice` → `understood` (and `review_later`)

The state changes only from answers to the **assessment** questions at the
end of a lesson — never from time spent — or when a teacher sets it by hand.
Written (open) answers count once a teacher has judged them with
`yaroo review`.
There are no points, streaks or percentages.

## Writing a lesson

A lesson (a **unit**) is one JSON file in `units/` with one objective, a few
success criteria, and stages such as explanation, example, practice and
assessment. Lessons can be written in any language; the samples come in
English, Swedish (`….sv`) and Arabic (`….ar`), all linked to the same Swedish
curriculum goals. The library also has Swedish lessons for grades 4–6 in
mathematics, and for grades 7–9 in mathematics, physics, chemistry and
biology (drafts, not yet reviewed by a teacher). The words around a lesson (buttons, headings, feedback)
follow its language too. Copy a sample, change it, and run `yaroo validate`. The
[Unit format](docs/UNIT_FORMAT.md) guide explains every field.

## Books, versions and the offline site

A **book** is one small JSON file in `books/` that lists lessons in teaching
order, in sections. Give a lesson a `"version"` and publish it with
`yaroo edition publish`: the exact content is frozen in `editions/`, and every
recorded session remembers which version and content the learner saw.
`yaroo site` turns all lessons and books into a folder of linked pages that
works offline, on a USB stick or any simple web host:

```bash
yaroo book show math.fractions --learner sara
yaroo next --book math.fractions
yaroo edition publish math.fractions.equivalent
yaroo site -o site
```

## Rebuild a textbook (AI Book)

Rebuild a textbook from its PDF, page by page, and read it as an **AI Book**:
a light offline reader with contents, search, text size and Previous / Next,
plus Markdown, JSON and a new PDF. The book's own content is never changed;
added lessons are marked. Rebuilt books stay in `textbooks/`, outside Git.
See [Textbook format](docs/TEXTBOOK_FORMAT.md) and [Book design](docs/BOOK_DESIGN.md).

```bash
yaroo textbook import matte5.pdf --id matte-5 --subject math --language sv
yaroo textbook check matte-5 --source matte5.pdf
yaroo textbook build matte-5
```

## Learn with AI

Every lesson page has a **Learn with AI** box. One button copies the lesson,
with strict instructions, for any AI chat (ChatGPT, Claude, Gemini, …): the AI
teaches only that lesson, judges honestly and ends with a short report. The
page works the same without internet or AI.

## Optional AI tutor

If you run a language model on your own computer with a server that speaks the
OpenAI-compatible API, such as [llama.cpp](https://github.com/ggml-org/llama.cpp)
or [Ollama](https://ollama.com), a learner can chat with a tutor that knows
the lesson:

```bash
llama-server -m model.gguf --port 8080        # or: ollama serve
yaroo tutor start math.fractions.equivalent   # Ollama: add --url http://localhost:11434/v1
```

At the end the tutor writes a note for the teacher with a suggested state.
The note **never changes progress**: only `yaroo learn` and the teacher do.
Servers that are not on your computer are refused unless you add
`--allow-remote`. The learner's name is never sent.

## Voice and accessibility

Exported pages and the site have a **Read aloud** button on each part, using
the device's own voices, offline. Screen readers name every answer field and
announce feedback, and everything works with the keyboard.

In the terminal, Yaroo uses speech programs already on your computer (it
contains none itself):

```bash
yaroo learn math.fractions.equivalent --speak            # espeak-ng, say (macOS) or Windows' own voice
yaroo learn math.fractions.equivalent --speak --listen   # answer by speaking, e.g. with whisper.cpp
yaroo tutor start math.fractions.equivalent --speak --listen
```

A spoken answer is always shown and confirmed before it counts. See the
[User guide](docs/USER_GUIDE.md#8-voice-and-accessibility) for setting up
Piper and whisper.cpp.

## Official curricula

Yaroo can download the official Swedish curriculum from Skolverket's open API
once and keep it as a local file. Lessons point at official targets by code;
`yaroo validate` checks those codes and quotes, and `yaroo coverage` shows
which targets still have no lesson:

```bash
yaroo curriculum import GRGRMAT01
yaroo coverage --subject GRGRMAT01 --span 4-6
```

## Documentation

| Document | For whom |
| :-- | :-- |
| [User guide](docs/USER_GUIDE.md) | Learners, teachers and parents |
| [Unit format](docs/UNIT_FORMAT.md) | Lesson authors |
| [Textbook format](docs/TEXTBOOK_FORMAT.md) | People who rebuild a textbook |
| [Book design](docs/BOOK_DESIGN.md) | How every rebuilt book looks |
| [Plan and roadmap](docs/PLAN.md) | Everyone who wants to know where Yaroo is going |
| [Architecture](docs/ARCHITECTURE.md) | Developers |
| [Glossary](docs/GLOSSARY.md) | Everyone: the words Yaroo uses |
| [Sources](docs/SOURCES.md) | Which earlier projects inspired which part |
| [Contributing](CONTRIBUTING.md) | Developers |

## Privacy

Learner data is kept in `yaroo-data/` on your own computer and is ignored by
Git. Exported pages and the site record nothing. Lesson packs contain the lesson only,
never learner data. The AI tutor sends the lesson and what the learner types to
the AI server you choose (normally on your own computer), never the learner's
name or progress. Voice runs through programs on your own computer; Yaroo
stores no audio.

## Stability

From version 1.0, files made by an older 1.x version (lessons, books,
editions, curricula and the data folder) keep working in every later 1.x
version, and commands and options are not removed. See the
[plan](docs/PLAN.md#8-stability-promise-from-10).

## License

[MIT](LICENSE)

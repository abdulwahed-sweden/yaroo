# Yaroo

**Write a lesson once. Learn it anywhere. Remember what was understood.**

Yaroo is a simple, offline-first learning tool written in Rust. Teachers,
parents and learners use one small program to:

- **learn** a lesson in the terminal, with hints and feedback;
- **see what to learn next**, based on what the learner has shown they understand;
- **export** a lesson as one HTML page that works on any phone without internet;
- **hand a lesson to any AI assistant** with a ready-made prompt.

No account, no server, no database, no API key. Everything is plain files on
your own computer. The internet is needed only to import an official
curriculum, once.

## Quick start

You need [Rust](https://rustup.rs) installed.

```bash
git clone https://github.com/abdulwahed-sweden/yaroo.git
cd yaroo
cargo install --path .
```

Then, inside the `yaroo` folder (it contains sample lessons in `units/`):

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
| `yaroo learn <unit>` | Work through a lesson and record the result |
| `yaroo next` | Suggest what to learn next |
| `yaroo progress` | Show a learner's progress |
| `yaroo progress set <unit> <state> --note "..."` | Set a state by hand (for teachers) |
| `yaroo export <unit>` | Save a lesson as one offline HTML page |
| `yaroo pack <unit>` | Print a prompt that lets any AI assistant teach the lesson |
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
assessment. Copy a sample, change it, and run `yaroo validate`. The
[Unit format](docs/UNIT_FORMAT.md) guide explains every field.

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
| [Plan and roadmap](docs/PLAN.md) | Everyone who wants to know where Yaroo is going |
| [Architecture](docs/ARCHITECTURE.md) | Developers |
| [Glossary](docs/GLOSSARY.md) | Everyone: the words Yaroo uses |
| [Sources](docs/SOURCES.md) | Which earlier projects inspired which part |
| [Contributing](CONTRIBUTING.md) | Developers |

## Privacy

Learner data is kept in `yaroo-data/` on your own computer and is ignored by
Git. Exported pages record nothing. Lesson packs contain the lesson only,
never learner data.

## License

[MIT](LICENSE)

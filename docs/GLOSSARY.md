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
| **Session** | `Session` | One recorded run of a unit by a learner: the answers given and the resulting state. |
| **Review** | `Review` | A teacher's judgement (`correct` or `incorrect`, with a note) of one open answer. |
| **Review queue** | `PendingReview` | Open answers that no teacher has judged yet. |
| **Report** | `report` module | A progress overview for a learner, a group or everyone, as Markdown or CSV. |
| **Override** | `Override` | A state set by a teacher, with a note. Always wins over the automatic state until the next session. |
| **Data folder** | `Store` | Where learners, sessions and progress are kept (default: `yaroo-data/`). |
| **Lesson pack** | `pack` module | A Markdown prompt that lets any AI assistant teach one unit. |
| **Export** | `export` module | A single offline HTML file for one unit. |

## Naming rules

- Use the words above; do not invent synonyms (for example, never "lesson
  object", "module" or "chapter" for a unit).
- File names for units are the unit id plus `.json`.
- JSON keys and enum values are `snake_case`. Rust types are `PascalCase`.
- Command names are short English verbs or nouns: `learn`, `next`, `pack`.
- States are neutral. There is no "done", "failed" or "mastered".

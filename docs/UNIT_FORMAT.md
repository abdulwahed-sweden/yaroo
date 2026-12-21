# Unit format — how to write a lesson

A **unit** is one lesson with **one objective**, stored as one JSON file in
`units/`. The file name is the unit id plus `.json`.

The easiest way to start: copy a sample from `units/`, change it, and run

```bash
yaroo validate
```

## 1. A complete small example

```json
{
  "id": "math.addition.ten",
  "title": "Pairs that make ten",
  "subject": "math",
  "language": "en",
  "level": "1-3",
  "estimated_minutes": 10,
  "objective": "Find the number that makes ten together with a given number.",
  "success_criteria": [
    { "id": "c1", "statement": "Finds the missing number in a pair that makes ten." }
  ],
  "stages": [
    { "kind": "explanation", "items": [
      { "kind": "text", "body": "Ten fingers: if **3** are up, **7** are down. 3 and 7 make ten." }
    ]},
    { "kind": "assessment", "items": [
      { "kind": "question", "prompt": "4 + ? = 10",
        "answer": { "kind": "number", "value": 6 }, "criteria": ["c1"] }
    ]}
  ]
}
```

## 2. Fields of a unit

| Field | Required | Meaning |
| :-- | :-- | :-- |
| `id` | yes | Lower-case words joined by dots: `<subject>.<topic>.<concept>`. Allowed: `a-z`, `0-9`, `-`. |
| `title` | yes | A short title for people. |
| `version` | no | `1.0`, `1.1`, `2.0`, …: numbers joined by dots. Needed only to publish the unit with `yaroo edition publish`. See section 10. |
| `subject` | yes | For example `math`, `science`, `swedish`. |
| `language` | no (default `en`) | Language of the content: `en`, `sv`, `ar`, … Right-to-left languages are shown right to left, and read-aloud uses a voice for this language. |
| `level` | no | Free text, for example `4-6` or `adult`. |
| `estimated_minutes` | no | Rough time needed. |
| `objective` | yes | One sentence: what the learner will be able to do. |
| `success_criteria` | yes | 1 to 4 items `{ "id", "statement" }`: observable signs the objective is met. |
| `curriculum_refs` | no | Links to official goals: `{ "source", "code", "text" }`. Quote the official text exactly. See section 7. |
| `prerequisites` | no | Ids of units to understand first. Must exist in the library and must not form a cycle. |
| `misconceptions` | no | `{ "id", "belief", "correction" }`: common wrong ideas and how to correct them. |
| `stages` | yes | The content, see below. |

## 3. Stages

Stages appear **once each, in this order**. Leave out the ones you do not need,
but always include `assessment`.

| Kind | Purpose |
| :-- | :-- |
| `intro` | Wake curiosity, connect to daily life |
| `explanation` | Teach the idea |
| `example` | Worked examples |
| `practice` | Questions with hints and several tries. **Not** evidence. |
| `assessment` | Questions answered once. **This is the evidence** that decides progress. |
| `summary` | Key points to remember |

## 4. Items inside a stage

| Kind | Fields |
| :-- | :-- |
| `text` | `body`. Use `**bold**` and blank lines (`\n\n`) for paragraphs. |
| `example` | `problem`, `steps` (list), `answer` |
| `key_point` | `body` |
| `figure` | `description` (always), `drawing` (optional), see below |
| `question` | see below |

**Figures.** A figure always has a `description` in words: the terminal, the
lesson pack and screen readers use it, so write it to make sense without the
picture. Add a `drawing` when Yaroo can draw it; pages then show the drawing
above the description. A figure with only a description is fine.

| Drawing `kind` | Fields | Example |
| :-- | :-- | :-- |
| `number_line` | `min`, `max`, `step`; optional `label_every` (number every n-th tick) and `marks` (`value`, optional `label`) | `{ "kind": "number_line", "min": -2, "max": 2, "step": 0.5, "marks": [{ "value": -1.5 }] }` |
| `fraction` | `numerator`, `denominator` (1–24); optional `shape`: `bar` (default) or `circle` | `{ "kind": "fraction", "numerator": 3, "denominator": 4, "shape": "circle" }` |
| `steps` | `steps` (2–8 short texts); optional `cycle: true` to lead back to the first | `{ "kind": "steps", "steps": ["Fotosyntes", "Cellandning"], "cycle": true }` |
| `grid` | `columns`, `rows` (1–12): a rectangle of unit squares, for area | `{ "kind": "grid", "columns": 5, "rows": 3 }` |
| `circuit` | `connection`: `series` or `parallel`; `lamps` (1–4) | `{ "kind": "circuit", "connection": "parallel", "lamps": 3 }` |

Numbers on a number line are written as the lesson's language writes them
(`−1,5` in Swedish).

## 5. Questions

```json
{
  "kind": "question",
  "prompt": "Which unit is used for voltage?",
  "answer": { "kind": "choice", "options": ["ampere", "volt", "ohm"], "correct": [2] },
  "hints": ["Batteries are labelled with this unit."],
  "feedback": { "correct": "Yes, volt (V).", "incorrect": "Ampere is for current." },
  "criteria": ["c2"],
  "misconceptions": ["battery-stores-current"]
}
```

| Field | Meaning |
| :-- | :-- |
| `prompt` | The question. |
| `answer` | How it is checked (answer key), see below. |
| `hints` | Shown one by one after wrong tries, in practice only. |
| `feedback` | Optional `correct` and `incorrect` messages. |
| `criteria` | Success criteria the question gives evidence for. Name at least one in assessment. |
| `misconceptions` | Misconceptions whose correction is shown after a wrong answer. |

## 6. Answer keys

| Kind | Fields | How the learner's answer is checked |
| :-- | :-- | :-- |
| `choice` | `options`, `correct` (option numbers **starting at 1**) | Number or letter (`2`, `b`); several correct options: all must be chosen (`1,3`). |
| `number` | `value`, optional `tolerance`, optional `unit` | `0.2`, `0,2` and `0.2 A` all work. |
| `text` | `accepted` (list) | Case, extra spaces and a final full stop are ignored. |
| `fraction` | `value` (like `"3/4"`), optional `simplest: true` | Any equivalent fraction is correct; with `simplest`, only the simplest form. |
| `open` | `rubric` (list) | Not checked automatically. Saved for a teacher; the rubric is shown after answering. |

### Fraction diagnosis

When a fraction answer is wrong, Yaroo names the likely misconception. If your
unit has a misconception with the **same id**, your correction text is shown;
otherwise a general explanation is used.

| Id | The learner probably… |
| :-- | :-- |
| `additive` | added the same number to top and bottom |
| `one-part-only` | changed only the top or only the bottom |
| `different-factors` | multiplied top and bottom by different numbers |
| `incomplete-simplification` | simplified, but not all the way |
| `inverted` | swapped top and bottom |

## 7. Curriculum references

A reference points at one official target:

```json
"curriculum_refs": [
  {
    "source": "skolverket",
    "code": "GRGRMAT01/4-6/taluppfattning-och-tals-anvandning/1",
    "text": "Rationella tal, däribland negativa tal, och deras egenskaper samt hur talen kan delas upp och användas."
  }
]
```

The code is `<subject>/<grade span>/<area>/<number>`. Do not write it by hand:
import the subject and copy code and text from

```bash
yaroo curriculum show GRGRMAT01 --span 4-6
```

When the subject is imported, `yaroo validate` reports an unknown code as an
error and a quote that differs from the official text as a warning. A unit may
have several references, and several units may share one.

## 8. Checklist for a good unit

- One objective. If you need "and" twice, it is probably two units.
- Every success criterion is checked by at least one assessment question
  (`yaroo validate` warns otherwise).
- Practice comes before assessment and is similar, but not identical.
- Language is short and friendly. One idea per paragraph.
- No grades, points or "you failed" messages.
- Curriculum references are copied from `yaroo curriculum show`, never typed.
- After a published unit changes, its version is raised before it is shared.

## 9. Translations

A lesson can be written in several languages. Each translation is its own
unit file, and its id is the original id plus the language code:

| Language | Id | File |
| :-- | :-- | :-- |
| English (the original) | `math.fractions.equivalent` | `units/math.fractions.equivalent.json` |
| Arabic | `math.fractions.equivalent.ar` | `units/math.fractions.equivalent.ar.json` |
| Swedish | `math.fractions.equivalent.sv` | `units/math.fractions.equivalent.sv.json` |

Rules for a good translation:

- Set `language` (`ar`, `sv`, …). Arabic is shown right to left and read aloud
  with an Arabic voice.
- Translate the words; keep what is checked the same: the same stages, the
  same questions in the same order, the same correct choices, fractions and
  numbers, the same criteria and misconception ids. For `text` answers,
  list the accepted words of the new language.
- Keep `curriculum_refs` exactly as they are: the code and the quoted official
  text stay in the curriculum's own language (Swedish for Skolverket).
- Point `prerequisites` at the translations in the same language, for example
  `math.fractions.equivalent.ar`.
- Translate every misconception, including the built-in fraction ones
  (`additive`, `one-part-only`, `different-factors`,
  `incomplete-simplification`, `inverted`), so that no English explanation
  appears in the lesson.
- Make one book per language, such as `math.fractions.ar`, and give learners
  `yaroo next --book math.fractions.ar`.

You do not translate the interface: the words around the lesson ("Goal",
"Check", "Read aloud", the stage names, feedback) follow `language`
automatically for English, Swedish and Arabic. Other languages get English
words around the lesson; to add a language, copy the `EN` table in
`src/phrases.rs`, translate it and add it to `ALL` (the compiler lists any
phrase you missed).

Progress is kept per unit, so each language version has its own state: a
learner who understood the Arabic lesson is not marked in the Swedish one.
A teacher can set the other with `yaroo progress set` if that fits.

Learners may answer in their own script: Arabic-Indic digits (`٣/٤`, `٠٫٢`)
are read as `3/4` and `0.2`, a decimal comma (`0,2`) is accepted, and Arabic
words are compared without diacritics and with common spelling variants made
equal (أ/إ/آ and ا, ة and ه, ى and ي).

## 10. Versions and books

**Version.** Add `"version": "1.0"` when a unit is ready to share, and run
`yaroo edition publish <unit>`. The exact content is then frozen in
`editions/<unit>/<version>.json`. After any later change, raise the version
(`1.0` → `1.1` for small fixes, `2.0` for a rewrite) and publish again;
`yaroo validate` reminds you. Versions are compared number by number, so
`1.10` is newer than `1.9`.

**Book.** A book collects units in teaching order. It is one file in `books/`
named after its id:

```json
{
  "id": "math.fractions",
  "title": "Fractions",
  "description": "From fractions that look different but are equal, to deciding which fraction is larger.",
  "language": "en",
  "sections": [
    { "title": "Equal values", "units": ["math.fractions.equivalent"] },
    { "title": "Comparing", "units": ["math.fractions.compare"] }
  ]
}
```

| Field | Required | Meaning |
| :-- | :-- | :-- |
| `id` | yes | Like a unit id. The file name is the id plus `.json`. |
| `title` | yes | A short title for people. |
| `description` | no | One or two sentences about the book. |
| `language` | no (default `en`) | Language of the titles. |
| `sections` | yes | At least one `{ "title", "units" }`; units in teaching order. |

`yaroo validate` checks books: each unit must exist and appear only once, and
a unit placed before one of its prerequisites gets a warning. A unit may be in
several books.

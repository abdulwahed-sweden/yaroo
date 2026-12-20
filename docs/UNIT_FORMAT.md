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
| `subject` | yes | For example `math`, `science`, `swedish`. |
| `language` | no (default `en`) | Language of the content: `en`, `sv`, `ar`, … Right-to-left languages are shown right to left. |
| `level` | no | Free text, for example `4-6` or `adult`. |
| `estimated_minutes` | no | Rough time needed. |
| `objective` | yes | One sentence: what the learner will be able to do. |
| `success_criteria` | yes | 1 to 4 items `{ "id", "statement" }`: observable signs the objective is met. |
| `curriculum_refs` | no | Links to official goals: `{ "source", "code", "text" }`. Quote the official text exactly. |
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
| `question` | see below |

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

## 7. Checklist for a good unit

- One objective. If you need "and" twice, it is probably two units.
- Every success criterion is checked by at least one assessment question
  (`yaroo validate` warns otherwise).
- Practice comes before assessment and is similar, but not identical.
- Language is short and friendly. One idea per paragraph.
- No grades, points or "you failed" messages.

# Changelog

All notable changes are listed here. Versions follow [Semantic Versioning](https://semver.org).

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

# Changelog

All notable changes are listed here. Versions follow [Semantic Versioning](https://semver.org).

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

//! The lesson format: a [`Unit`] is one lesson with one objective, stored as
//! one JSON file. A [`Library`] is a folder of unit files.
//!
//! The format is documented for authors in `docs/UNIT_FORMAT.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::answer::{AnswerKey, Fraction};

/// One lesson with exactly one learning objective.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unit {
    /// Stable dotted id: `<subject>.<topic>.<concept>`.
    pub id: String,
    /// The author's version of the content, for example `1.0`. Needed to
    /// publish an edition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    pub title: String,
    pub subject: String,
    /// Language of the content as a BCP 47 tag, for example `en` or `ar`.
    #[serde(default = "default_language")]
    pub language: String,
    /// Free-form school level, for example `4-6` or `adult`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_minutes: Option<u32>,
    /// What the learner will be able to do, in one sentence.
    pub objective: String,
    pub success_criteria: Vec<Criterion>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub curriculum_refs: Vec<CurriculumRef>,
    /// Ids of units that should be understood first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prerequisites: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub misconceptions: Vec<Misconception>,
    pub stages: Vec<Stage>,
}

fn default_language() -> String {
    "en".to_owned()
}

/// One observable sign that the objective is met.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Criterion {
    pub id: String,
    pub statement: String,
}

/// A link to an official curriculum goal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CurriculumRef {
    /// Who publishes the curriculum, for example `skolverket`.
    pub source: String,
    /// The official code or identifier of the goal.
    pub code: String,
    /// The official text, quoted.
    pub text: String,
}

/// A common wrong belief and its correction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Misconception {
    pub id: String,
    pub belief: String,
    pub correction: String,
}

/// One part of a unit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub kind: StageKind,
    pub items: Vec<Item>,
}

/// The kinds of stage, in the order they must appear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageKind {
    Intro,
    Explanation,
    Example,
    Practice,
    Assessment,
    Summary,
}

impl StageKind {
    pub fn label(self) -> &'static str {
        crate::phrases::EN.stage(self)
    }
}

/// One piece of content inside a stage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Item {
    /// A paragraph of text. `**bold**` and blank-line paragraphs are allowed.
    Text { body: String },
    /// A worked example: a problem, the steps, and the answer.
    Example {
        problem: String,
        steps: Vec<String>,
        answer: String,
    },
    /// Something the learner answers.
    Question(Question),
    /// One sentence worth remembering.
    KeyPoint { body: String },
    /// A picture: always a description in words, and, if Yaroo can draw it,
    /// a drawing (see [`crate::figure`]).
    Figure {
        description: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        drawing: Option<crate::figure::Drawing>,
    },
}

/// Something the learner answers. In a `practice` stage it is for learning;
/// in an `assessment` stage it is evidence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    pub prompt: String,
    pub answer: AnswerKey,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hints: Vec<String>,
    #[serde(default, skip_serializing_if = "Feedback::is_empty")]
    pub feedback: Feedback,
    /// Success criteria this question gives evidence for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub criteria: Vec<String>,
    /// Misconceptions whose correction is shown after a wrong answer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub misconceptions: Vec<String>,
}

/// Messages shown after an answer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Feedback {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correct: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub incorrect: Option<String>,
}

impl Feedback {
    pub fn is_empty(&self) -> bool {
        self.correct.is_none() && self.incorrect.is_none()
    }
}

impl Unit {
    /// Reads one unit file.
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
        serde_json::from_str(&text)
            .with_context(|| format!("{} is not a valid unit", path.display()))
    }

    /// All questions in the `assessment` stage, in order.
    pub fn assessment_questions(&self) -> impl Iterator<Item = &Question> {
        self.questions_in(StageKind::Assessment)
    }

    /// All questions in stages of one kind, in order.
    pub fn questions_in(&self, kind: StageKind) -> impl Iterator<Item = &Question> {
        self.stages
            .iter()
            .filter(move |s| s.kind == kind)
            .flat_map(|s| s.items.iter())
            .filter_map(|item| match item {
                Item::Question(q) => Some(q),
                _ => None,
            })
    }

    pub fn misconception(&self, id: &str) -> Option<&Misconception> {
        self.misconceptions.iter().find(|m| m.id == id)
    }

    /// A SHA-256 fingerprint of the unit's content, as 64 hex digits. Any
    /// change to the content, however small, gives a different fingerprint;
    /// spacing and key order in the file do not matter.
    pub fn fingerprint(&self) -> String {
        use sha2::{Digest, Sha256};
        // Serializing the parsed unit gives one canonical form: fields in a
        // fixed order, no spacing.
        let canonical = serde_json::to_vec(self).unwrap_or_default();
        Sha256::digest(&canonical)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    /// Whether the content is written right to left.
    pub fn is_right_to_left(&self) -> bool {
        is_right_to_left_language(&self.language)
    }
}

/// Whether two language tags name the same language: only the first part
/// counts, so `sv` matches `sv-SE` and `SV`.
pub fn same_language(a: &str, b: &str) -> bool {
    let primary = |t: &str| t.split(['-', '_']).next().unwrap_or("").to_lowercase();
    primary(a) == primary(b)
}

/// Whether a language, such as `ar` or `fa-IR`, is written right to left.
pub fn is_right_to_left_language(tag: &str) -> bool {
    let primary = tag.split(['-', '_']).next().unwrap_or_default();
    matches!(primary, "ar" | "he" | "fa" | "ur" | "ps" | "ckb" | "yi")
}

/// A folder of unit files, sorted by id.
#[derive(Debug, Clone, Default)]
pub struct Library {
    pub units: Vec<Unit>,
    /// Where each unit was read from, by unit id.
    pub paths: BTreeMap<String, PathBuf>,
}

impl Library {
    /// The units in one language, in library order.
    pub fn in_language(&self, language: &str) -> Vec<&Unit> {
        self.units
            .iter()
            .filter(|u| same_language(&u.language, language))
            .collect()
    }

    /// The languages of the units, sorted, each once.
    pub fn languages(&self) -> Vec<String> {
        let mut languages: Vec<String> = self
            .units
            .iter()
            .map(|u| {
                u.language
                    .split(['-', '_'])
                    .next()
                    .unwrap_or("")
                    .to_lowercase()
            })
            .collect();
        languages.sort();
        languages.dedup();
        languages
    }

    /// Reads every `*.json` file in `dir` (not recursive).
    pub fn load(dir: &Path) -> Result<Self> {
        if !dir.is_dir() {
            bail!(
                "the library folder {} does not exist (use --units to choose another folder)",
                dir.display()
            );
        }
        let mut files: Vec<PathBuf> = fs::read_dir(dir)
            .with_context(|| format!("cannot read {}", dir.display()))?
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .collect();
        files.sort();

        let mut library = Self::default();
        for path in files {
            let unit = Unit::load(&path)?;
            if let Some(previous) = library.paths.get(&unit.id) {
                bail!(
                    "unit id `{}` is used by both {} and {}",
                    unit.id,
                    previous.display(),
                    path.display()
                );
            }
            library.paths.insert(unit.id.clone(), path);
            library.units.push(unit);
        }
        library.units.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(library)
    }

    pub fn get(&self, id: &str) -> Option<&Unit> {
        self.units.iter().find(|u| u.id == id)
    }

    /// Finds a unit by id, with a helpful error listing close matches.
    pub fn find(&self, id: &str) -> Result<&Unit> {
        if let Some(unit) = self.get(id) {
            return Ok(unit);
        }
        let similar: Vec<&str> = self
            .units
            .iter()
            .map(|u| u.id.as_str())
            .filter(|candidate| candidate.contains(id) || id.contains(*candidate))
            .collect();
        if similar.is_empty() {
            bail!("no unit with id `{id}` (run `yaroo units` to list them)")
        }
        bail!(
            "no unit with id `{id}`. Did you mean: {}?",
            similar.join(", ")
        )
    }
}

/// How serious a validation problem is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Warning,
    Error,
}

/// One problem found by [`validate`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub level: Level,
    pub unit: String,
    pub message: String,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let level = match self.level {
            Level::Error => "error",
            Level::Warning => "warning",
        };
        write!(f, "{level}: {}: {}", self.unit, self.message)
    }
}

/// Checks every unit in a library against the authoring rules.
pub fn validate(library: &Library) -> Vec<Problem> {
    let mut problems = Vec::new();
    for unit in &library.units {
        let mut report = |level: Level, message: String| {
            problems.push(Problem {
                level,
                unit: unit.id.clone(),
                message,
            });
        };
        validate_unit(unit, library, &mut report);
    }
    for cycle_member in prerequisite_cycles(library) {
        problems.push(Problem {
            level: Level::Error,
            unit: cycle_member,
            message: "prerequisites form a cycle".to_owned(),
        });
    }
    problems
}

fn validate_unit(unit: &Unit, library: &Library, report: &mut impl FnMut(Level, String)) {
    use Level::{Error, Warning};

    if !is_valid_id(&unit.id) {
        report(
            Error,
            "id must be lower-case words separated by dots, for example `math.fractions.equivalent`"
                .to_owned(),
        );
    }
    if let Some(path) = library.paths.get(&unit.id) {
        let expected = format!("{}.json", unit.id);
        if path.file_name().and_then(|n| n.to_str()) != Some(expected.as_str()) {
            report(Error, format!("file should be named `{expected}`"));
        }
    }
    if let Some(version) = &unit.version {
        if !is_valid_version(version) {
            report(
                Error,
                format!("version `{version}` must be numbers separated by dots, for example `1.0`"),
            );
        }
    }
    for (field, value) in [
        ("title", &unit.title),
        ("subject", &unit.subject),
        ("objective", &unit.objective),
        ("language", &unit.language),
    ] {
        if value.trim().is_empty() {
            report(Error, format!("`{field}` must not be empty"));
        }
    }

    // Success criteria.
    let criteria: BTreeSet<&str> = unit
        .success_criteria
        .iter()
        .map(|c| c.id.as_str())
        .collect();
    if !(1..=4).contains(&unit.success_criteria.len()) {
        report(
            Error,
            "a unit needs between 1 and 4 success criteria".to_owned(),
        );
    }
    if criteria.len() != unit.success_criteria.len() {
        report(Error, "success criterion ids must be unique".to_owned());
    }

    // Misconceptions.
    let misconceptions: BTreeSet<&str> =
        unit.misconceptions.iter().map(|m| m.id.as_str()).collect();
    if misconceptions.len() != unit.misconceptions.len() {
        report(Error, "misconception ids must be unique".to_owned());
    }

    // Prerequisites.
    for prerequisite in &unit.prerequisites {
        if prerequisite == &unit.id {
            report(Error, "a unit cannot be its own prerequisite".to_owned());
        } else if library.get(prerequisite).is_none() {
            report(
                Error,
                format!("prerequisite `{prerequisite}` is not in the library"),
            );
        }
    }

    // Stages: canonical order, no repeats, an assessment with questions.
    let kinds: Vec<StageKind> = unit.stages.iter().map(|s| s.kind).collect();
    if kinds.windows(2).any(|w| w[0] >= w[1]) {
        report(
            Error,
            "stages must appear once each, in this order: intro, explanation, example, practice, assessment, summary"
                .to_owned(),
        );
    }
    for stage in &unit.stages {
        if stage.items.is_empty() {
            report(
                Error,
                format!("the `{:?}` stage has no items", stage.kind).to_lowercase(),
            );
        }
    }
    if unit.assessment_questions().next().is_none() {
        report(
            Error,
            "an `assessment` stage with at least one question is required".to_owned(),
        );
    }

    // Figures.
    for stage in &unit.stages {
        for (index, item) in stage.items.iter().enumerate() {
            let Item::Figure {
                description,
                drawing,
            } = item
            else {
                continue;
            };
            let at = format!("{:?} item {}", stage.kind, index + 1).to_lowercase();
            if description.trim().is_empty() {
                report(
                    Error,
                    format!("{at}: a figure needs a description in words"),
                );
            }
            if let Some(problem) = drawing.as_ref().and_then(|d| d.problem()) {
                report(Error, format!("{at}: {problem}"));
            }
        }
    }

    // Questions.
    let mut covered = BTreeSet::new();
    for stage in &unit.stages {
        for (index, item) in stage.items.iter().enumerate() {
            let Item::Question(question) = item else {
                continue;
            };
            let at = format!("{:?} question {}", stage.kind, index + 1).to_lowercase();
            if question.prompt.trim().is_empty() {
                report(Error, format!("{at}: prompt must not be empty"));
            }
            if let Some(message) = answer_key_problem(&question.answer) {
                report(Error, format!("{at}: {message}"));
            }
            for id in &question.criteria {
                if !criteria.contains(id.as_str()) {
                    report(Error, format!("{at}: unknown success criterion `{id}`"));
                }
                if stage.kind == StageKind::Assessment {
                    covered.insert(id.as_str());
                }
            }
            for id in &question.misconceptions {
                if !misconceptions.contains(id.as_str()) {
                    report(Error, format!("{at}: unknown misconception `{id}`"));
                }
            }
            if stage.kind == StageKind::Assessment && question.criteria.is_empty() {
                report(
                    Warning,
                    format!("{at}: name the success criteria this question checks"),
                );
            }
        }
    }
    for criterion in &unit.success_criteria {
        if !covered.contains(criterion.id.as_str()) {
            report(
                Warning,
                format!(
                    "success criterion `{}` is not checked by any assessment question",
                    criterion.id
                ),
            );
        }
    }
}

fn answer_key_problem(key: &AnswerKey) -> Option<String> {
    match key {
        AnswerKey::Choice { options, correct } => {
            if options.len() < 2 {
                Some("a choice question needs at least 2 options".to_owned())
            } else if correct.is_empty() {
                Some("a choice question needs at least one correct option".to_owned())
            } else if correct.iter().any(|&i| i == 0 || i > options.len()) {
                Some(format!(
                    "correct options are numbered from 1 to {}",
                    options.len()
                ))
            } else {
                None
            }
        }
        AnswerKey::Number {
            value, tolerance, ..
        } => (!value.is_finite() || !tolerance.is_finite() || *tolerance < 0.0).then(|| {
            "number value and tolerance must be finite, tolerance not negative".to_owned()
        }),
        AnswerKey::Text { accepted } => (accepted.is_empty()
            || accepted.iter().any(|a| a.trim().is_empty()))
        .then(|| "a text question needs at least one non-empty accepted answer".to_owned()),
        AnswerKey::Fraction { value, .. } => Fraction::parse(value)
            .is_none()
            .then(|| format!("`{value}` is not a fraction like `3/4`")),
        AnswerKey::Open { rubric } => rubric
            .is_empty()
            .then(|| "an open question needs a rubric for the reviewer".to_owned()),
    }
}

/// Whether `version` is numbers separated by dots, for example `1`, `1.2` or
/// `1.2.3`.
pub fn is_valid_version(version: &str) -> bool {
    !version.is_empty()
        && version
            .split('.')
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
}

/// Compares two valid versions number by number (`1.10` is newer than `1.9`).
pub fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let numbers = |v: &str| -> Vec<u64> { v.split('.').map(|p| p.parse().unwrap_or(0)).collect() };
    let (mut a, mut b) = (numbers(a), numbers(b));
    let len = a.len().max(b.len());
    a.resize(len, 0);
    b.resize(len, 0);
    a.cmp(&b)
}

/// Whether `id` is lower-case words (`a-z`, `0-9`, `-`) joined by dots, with
/// at least two words.
pub fn is_valid_id(id: &str) -> bool {
    let parts: Vec<&str> = id.split('.').collect();
    parts.len() >= 2
        && parts.iter().all(|part| {
            !part.is_empty()
                && !part.starts_with('-')
                && !part.ends_with('-')
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        })
}

/// Units that are part of a prerequisite cycle.
fn prerequisite_cycles(library: &Library) -> Vec<String> {
    #[derive(Clone, Copy, PartialEq)]
    enum Mark {
        Visiting,
        Done,
    }
    fn visit<'a>(
        id: &'a str,
        library: &'a Library,
        marks: &mut BTreeMap<&'a str, Mark>,
        stack: &mut Vec<&'a str>,
        found: &mut BTreeSet<String>,
    ) {
        match marks.get(id) {
            Some(Mark::Done) => return,
            Some(Mark::Visiting) => {
                if let Some(start) = stack.iter().position(|s| *s == id) {
                    found.extend(stack[start..].iter().map(|s| (*s).to_owned()));
                }
                return;
            }
            None => {}
        }
        marks.insert(id, Mark::Visiting);
        stack.push(id);
        if let Some(unit) = library.get(id) {
            for prerequisite in &unit.prerequisites {
                if prerequisite != id {
                    visit(prerequisite, library, marks, stack, found);
                }
            }
        }
        stack.pop();
        marks.insert(id, Mark::Done);
    }

    let mut marks = BTreeMap::new();
    let mut found = BTreeSet::new();
    for unit in &library.units {
        visit(&unit.id, library, &mut marks, &mut Vec::new(), &mut found);
    }
    found.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids() {
        assert!(is_valid_id("math.fractions.equivalent"));
        assert!(is_valid_id("science.electricity.closed-circuit"));
        assert!(!is_valid_id("math"));
        assert!(!is_valid_id("Math.Fractions"));
        assert!(!is_valid_id("math..fractions"));
        assert!(!is_valid_id("math.-x"));
    }

    #[test]
    fn versions() {
        use std::cmp::Ordering::*;
        assert!(is_valid_version("1") && is_valid_version("1.2.3"));
        assert!(!is_valid_version("v1") && !is_valid_version("1..2") && !is_valid_version(""));
        assert_eq!(compare_versions("1.10", "1.9"), Greater);
        assert_eq!(compare_versions("1.0", "1"), Equal);
        assert_eq!(compare_versions("0.9", "1.0"), Less);
    }

    #[test]
    fn fingerprints_follow_content_not_formatting() {
        let unit: Unit = serde_json::from_str(MINIMAL).unwrap();
        let spaced: Unit = serde_json::from_str(&MINIMAL.replace(": ", ":    ")).unwrap();
        assert_eq!(unit.fingerprint(), spaced.fingerprint());
        assert_eq!(unit.fingerprint().len(), 64);
        let mut changed = unit.clone();
        changed.title.push('!');
        assert_ne!(unit.fingerprint(), changed.fingerprint());
    }

    #[test]
    fn right_to_left() {
        let mut unit: Unit = serde_json::from_str(MINIMAL).unwrap();
        assert!(!unit.is_right_to_left());
        unit.language = "ar-SA".to_owned();
        assert!(unit.is_right_to_left());
    }

    pub const MINIMAL: &str = r#"{
        "id": "test.basic.one",
        "title": "One",
        "subject": "test",
        "objective": "Answer one question.",
        "success_criteria": [{ "id": "c1", "statement": "Answers." }],
        "stages": [{ "kind": "assessment", "items": [
            { "kind": "question", "prompt": "1 + 1?", "answer": { "kind": "number", "value": 2 }, "criteria": ["c1"] }
        ]}]
    }"#;

    #[test]
    fn minimal_unit_is_valid() {
        let unit: Unit = serde_json::from_str(MINIMAL).unwrap();
        let library = Library {
            units: vec![unit],
            paths: BTreeMap::new(),
        };
        assert_eq!(validate(&library), vec![]);
    }

    #[test]
    fn finds_cycles_and_bad_order() {
        let mut a: Unit = serde_json::from_str(MINIMAL).unwrap();
        a.id = "test.cycle.a".to_owned();
        a.prerequisites = vec!["test.cycle.b".to_owned()];
        let mut b = a.clone();
        b.id = "test.cycle.b".to_owned();
        b.prerequisites = vec!["test.cycle.a".to_owned()];
        b.stages.push(b.stages[0].clone());
        let library = Library {
            units: vec![a, b],
            paths: BTreeMap::new(),
        };
        let problems = validate(&library);
        assert!(problems.iter().any(|p| p.message.contains("cycle")));
        assert!(problems.iter().any(|p| p.message.contains("in this order")));
    }
}

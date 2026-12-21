//! Learners, sessions and progress.
//!
//! A learner's [`State`] in a unit changes only in two ways:
//! 1. by a recorded [`Session`] — from the answers to assessment questions;
//! 2. by a teacher [`Override`] — a state set by hand, with a note.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::answer::Verdict;
use crate::phrases::{EN, Phrases, fill};
use crate::unit::{Library, Unit};

/// A person who learns. Only a display name, an id and, if chosen, the
/// language of the lessons are stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Learner {
    pub id: String,
    pub display_name: String,
    pub created_at: String,
    /// The language this learner learns in, such as `sv`. Suggestions then
    /// come only from lessons in this language. `None`: any language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The grade span this learner learns at, such as `4-6`. Suggestions
    /// then come only from lessons at this level (or with no level).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
}

impl Learner {
    /// The units this learner should be offered: in the learner's language
    /// and at the learner's level, when these are set.
    pub fn suitable<'a>(&self, library: &'a Library) -> Vec<&'a Unit> {
        library
            .units
            .iter()
            .filter(|u| {
                self.language
                    .as_deref()
                    .is_none_or(|l| crate::unit::same_language(&u.language, l))
            })
            .filter(|u| {
                self.level
                    .as_deref()
                    .is_none_or(|l| u.level.as_deref().is_none_or(|ul| ul == l))
            })
            .collect()
    }
}

/// A named list of learners, for example a class. A learner can be in
/// several groups; leaving a group deletes nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Group {
    pub id: String,
    pub display_name: String,
    /// Learner ids, sorted.
    pub members: Vec<String>,
    pub created_at: String,
}

/// Turns a display name into a learner or group id: lower-case ASCII letters and
/// digits joined by `-`. Returns `None` if nothing usable is left.
pub fn learner_id_from_name(name: &str) -> Option<String> {
    let mut id = String::new();
    for c in name.trim().chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            id.push(c);
        } else if !id.is_empty() && !id.ends_with('-') {
            id.push('-');
        }
    }
    let id = id.trim_end_matches('-').to_owned();
    (!id.is_empty()).then_some(id)
}

/// Where a learner is in one unit. The states are neutral on purpose: there is
/// no "done" and no "failed".
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    NotStarted,
    Learning,
    NeedsPractice,
    Understood,
    ReviewLater,
}

impl State {
    pub const ALL: [State; 5] = [
        Self::NotStarted,
        Self::Learning,
        Self::NeedsPractice,
        Self::Understood,
        Self::ReviewLater,
    ];

    /// The name used in files and on the command line.
    pub fn name(self) -> &'static str {
        match self {
            Self::NotStarted => "not_started",
            Self::Learning => "learning",
            Self::NeedsPractice => "needs_practice",
            Self::Understood => "understood",
            Self::ReviewLater => "review_later",
        }
    }

    /// A friendly label for people.
    pub fn label(self) -> &'static str {
        crate::phrases::EN.state(self)
    }

    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim().to_lowercase().replace(['-', ' '], "_");
        Self::ALL.into_iter().find(|s| s.name() == text)
    }
}

impl std::fmt::Display for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

/// One answered question inside a session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnswerRecord {
    pub prompt: String,
    pub answer: String,
    pub verdict: Verdict,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diagnosis: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub criteria: Vec<String>,
    /// A teacher's judgement of an open answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<Review>,
}

impl AnswerRecord {
    /// The verdict that counts: a teacher's review wins over the automatic one.
    pub fn effective_verdict(&self) -> Verdict {
        self.review.as_ref().map_or(self.verdict, |r| r.verdict)
    }

    /// An open answer that no teacher has judged yet.
    pub fn awaits_review(&self) -> bool {
        self.verdict == Verdict::NeedsReview && self.review.is_none()
    }
}

/// A teacher's judgement of an open answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Review {
    /// `correct` or `incorrect`.
    pub verdict: Verdict,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub reviewed_at: String,
}

/// One recorded run of a unit by a learner.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub learner: String,
    pub unit: String,
    pub started_at: String,
    pub finished_at: String,
    /// Answers to assessment questions only: practice is never evidence.
    pub evidence: Vec<AnswerRecord>,
    pub state: State,
    /// The unit's version when the session was recorded, if it had one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_version: Option<String>,
    /// The unit's content fingerprint when the session was recorded, so a
    /// teacher can tell exactly which content the learner saw.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_fingerprint: Option<String>,
}

/// The automatic state that follows from a session's assessment answers.
///
/// - every checkable answer correct → `understood`
/// - at least half correct → `needs_practice`
/// - otherwise → `learning`
///
/// Open answers count only after a teacher has reviewed them (`yaroo
/// review`); until then they do not change the state.
pub fn state_from_evidence(evidence: &[AnswerRecord]) -> State {
    let checkable: Vec<Verdict> = evidence
        .iter()
        .map(AnswerRecord::effective_verdict)
        .filter(|v| *v != Verdict::NeedsReview)
        .collect();
    if checkable.is_empty() {
        return State::Learning;
    }
    let correct = checkable.iter().filter(|v| **v == Verdict::Correct).count();
    if correct == checkable.len() {
        State::Understood
    } else if correct * 2 >= checkable.len() {
        State::NeedsPractice
    } else {
        State::Learning
    }
}

/// Where a state came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Session,
    Teacher,
}

/// A state set by a teacher, with a note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Override {
    pub state: State,
    pub note: String,
}

/// A learner's current state in one unit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitProgress {
    pub state: State,
    pub source: Source,
    pub updated_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// How many sessions of this unit the learner has recorded.
    #[serde(default)]
    pub sessions: u32,
}

/// A learner's states in all units they have touched. Units that are missing
/// are `not_started`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    pub units: BTreeMap<String, UnitProgress>,
}

impl Progress {
    pub fn state(&self, unit: &str) -> State {
        self.units
            .get(unit)
            .map_or(State::NotStarted, |progress| progress.state)
    }

    /// Records the outcome of a session.
    pub fn apply_session(&mut self, session: &Session) {
        let entry = self
            .units
            .entry(session.unit.clone())
            .or_insert(UnitProgress {
                state: State::NotStarted,
                source: Source::Session,
                updated_at: String::new(),
                note: None,
                sessions: 0,
            });
        entry.state = session.state;
        entry.source = Source::Session;
        entry.updated_at = session.finished_at.clone();
        entry.note = None;
        entry.sessions += 1;
    }

    /// Records a teacher override.
    pub fn apply_override(&mut self, unit: &str, change: Override, at: String) {
        let sessions = self.units.get(unit).map_or(0, |p| p.sessions);
        self.units.insert(
            unit.to_owned(),
            UnitProgress {
                state: change.state,
                source: Source::Teacher,
                updated_at: at,
                note: (!change.note.trim().is_empty()).then_some(change.note),
                sessions,
            },
        );
    }
}

/// A suggestion for what to learn next, and why.
#[derive(Debug, Clone, PartialEq)]
pub struct Suggestion<'a> {
    pub unit: &'a Unit,
    pub why: Why,
}

/// Why a unit is suggested.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// It is marked `needs_practice` or `review_later`.
    Marked(State),
    /// The learner is still `learning` it.
    Started,
    /// Not started, and it builds on nothing.
    GoodStart,
    /// Not started, and everything it builds on is understood.
    Ready,
}

impl Why {
    /// The reason in the words of `phrases`.
    pub fn text(self, phrases: &Phrases) -> String {
        match self {
            Self::Marked(state) => {
                fill(phrases.why_marked, &[&phrases.state(state).to_lowercase()])
            }
            Self::Started => phrases.why_started.to_owned(),
            Self::GoodStart => phrases.why_start.to_owned(),
            Self::Ready => phrases.why_ready.to_owned(),
        }
    }
}

impl Suggestion<'_> {
    /// The reason in plain English words.
    pub fn reason(&self) -> String {
        self.why.text(&EN)
    }
}

/// Suggests what to learn next, in this order:
/// 1. a unit marked `needs_practice` or `review_later`;
/// 2. a unit the learner is still `learning`;
/// 3. a unit not started yet whose prerequisites are all `understood`.
pub fn suggest_next<'a>(library: &'a Library, progress: &Progress) -> Option<Suggestion<'a>> {
    let units: Vec<&Unit> = library.units.iter().collect();
    suggest_next_in(&units, progress)
}

/// Like [`suggest_next`], but only among `units` and in their order, for
/// example the units of a book in teaching order.
pub fn suggest_next_in<'a>(units: &[&'a Unit], progress: &Progress) -> Option<Suggestion<'a>> {
    let with_state = |wanted: &[State]| {
        units
            .iter()
            .copied()
            .find(|u| wanted.contains(&progress.state(&u.id)))
    };
    if let Some(unit) = with_state(&[State::NeedsPractice, State::ReviewLater]) {
        let state = progress.state(&unit.id);
        return Some(Suggestion {
            unit,
            why: Why::Marked(state),
        });
    }
    if let Some(unit) = with_state(&[State::Learning]) {
        return Some(Suggestion {
            unit,
            why: Why::Started,
        });
    }
    units
        .iter()
        .copied()
        .find(|u| {
            progress.state(&u.id) == State::NotStarted
                && u.prerequisites
                    .iter()
                    .all(|p| progress.state(p) == State::Understood)
        })
        .map(|unit| Suggestion {
            unit,
            why: if unit.prerequisites.is_empty() {
                Why::GoodStart
            } else {
                Why::Ready
            },
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(verdict: Verdict) -> AnswerRecord {
        AnswerRecord {
            prompt: String::new(),
            answer: String::new(),
            verdict,
            diagnosis: None,
            criteria: vec![],
            review: None,
        }
    }

    #[test]
    fn ids_from_names() {
        assert_eq!(learner_id_from_name("Sara"), Some("sara".into()));
        assert_eq!(
            learner_id_from_name("  Anna Maria  "),
            Some("anna-maria".into())
        );
        assert_eq!(learner_id_from_name("Ali_2!"), Some("ali-2".into()));
        assert_eq!(learner_id_from_name("سارة"), None);
    }

    #[test]
    fn states_parse() {
        assert_eq!(State::parse("needs-practice"), Some(State::NeedsPractice));
        assert_eq!(State::parse("Review later"), Some(State::ReviewLater));
        assert_eq!(State::parse("done"), None);
    }

    #[test]
    fn evidence_decides_state() {
        use Verdict::*;
        let states =
            |v: &[Verdict]| state_from_evidence(&v.iter().copied().map(record).collect::<Vec<_>>());
        assert_eq!(states(&[Correct, Correct]), State::Understood);
        assert_eq!(states(&[Correct, NeedsReview]), State::Understood);
        assert_eq!(states(&[Correct, Incorrect]), State::NeedsPractice);
        assert_eq!(states(&[Correct, Incorrect, Incorrect]), State::Learning);
        assert_eq!(states(&[NeedsReview]), State::Learning);
        assert_eq!(states(&[]), State::Learning);

        let mut reviewed = vec![record(Correct), record(NeedsReview)];
        assert!(reviewed[1].awaits_review());
        reviewed[1].review = Some(Review {
            verdict: Incorrect,
            note: None,
            reviewed_at: String::new(),
        });
        assert!(!reviewed[1].awaits_review());
        assert_eq!(state_from_evidence(&reviewed), State::NeedsPractice);
    }
}

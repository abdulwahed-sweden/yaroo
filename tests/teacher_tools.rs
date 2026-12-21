//! Phase 0.2: groups, the review queue and progress reports.

use std::collections::BTreeMap;
use std::io::Cursor;
use std::path::Path;

use yaroo::answer::Verdict;
use yaroo::progress::{AnswerRecord, Override, Session, State, state_from_evidence};
use yaroo::report::{self, Format, LearnerReport};
use yaroo::store::Store;
use yaroo::unit::Library;
use yaroo::{clock, review};

const COMPARE: &str = "math.fractions.compare";
const OPEN_PROMPT: &str =
    "Explain in your own words how you know which fraction is larger: 5/6 or 7/9.";

fn library() -> Library {
    Library::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("units")).unwrap()
}

fn answer(prompt: &str, verdict: Verdict) -> AnswerRecord {
    AnswerRecord {
        prompt: prompt.into(),
        answer: "my answer".into(),
        verdict,
        diagnosis: None,
        criteria: vec![],
        review: None,
    }
}

/// Records a `math.fractions.compare` session: two checked answers and one
/// open answer.
fn record(store: &Store, learner: &str, finished_at: &str, second: Verdict) -> Session {
    let evidence = vec![
        answer("Write 3/4 with the denominator 20.", Verdict::Correct),
        answer("Which is larger: 3/5 or 2/3?", second),
        answer(OPEN_PROMPT, Verdict::NeedsReview),
    ];
    let session = Session {
        learner: learner.into(),
        unit: COMPARE.into(),
        started_at: finished_at.into(),
        finished_at: finished_at.into(),
        state: state_from_evidence(&evidence),
        evidence,
        unit_version: None,
        unit_fingerprint: None,
    };
    store.record_session(&session).unwrap();
    session
}

#[test]
fn groups_hold_learners_by_id() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    store.add_learner("Sara").unwrap();
    store.add_learner("Omar").unwrap();

    let group = store.create_group("Class 5A", None).unwrap();
    assert_eq!(group.id, "class-5a");
    assert!(
        store.create_group("Class 5A", None).is_err(),
        "ids are unique"
    );
    assert!(
        store.create_group("الصف", None).is_err(),
        "needs an explicit id"
    );
    store.create_group("الصف الخامس", Some("grade-5")).unwrap();

    let group = store
        .add_to_group("class-5a", &["sara".into(), "omar".into(), "sara".into()])
        .unwrap();
    assert_eq!(group.members, ["omar", "sara"]);
    assert!(store.add_to_group("class-5a", &["nobody".into()]).is_err());

    let group = store
        .remove_from_group("class-5a", &["omar".into()])
        .unwrap();
    assert_eq!(group.members, ["sara"]);
    assert!(
        store
            .remove_from_group("class-5a", &["omar".into()])
            .is_err()
    );
    assert!(
        store.learner("omar").is_ok(),
        "leaving a group deletes nothing"
    );
    assert_eq!(store.groups().unwrap().len(), 2);
}

#[test]
fn a_review_counts_the_open_answer_and_updates_progress() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    store.add_learner("Sara").unwrap();
    record(&store, "sara", "2026-12-01T10:00:00Z", Verdict::Correct);
    // Before review the open answer does not count: 2 of 2 correct.
    assert_eq!(
        store.progress("sara").unwrap().state(COMPARE),
        State::Understood
    );

    let pending = store.pending_reviews("sara").unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].answer().prompt, OPEN_PROMPT);

    let outcome = store
        .apply_review(
            &pending[0],
            Verdict::Incorrect,
            "  Compared the tops only  ",
        )
        .unwrap();
    assert!(outcome.progress_updated);
    assert_eq!(outcome.session_state, State::NeedsPractice);
    assert_eq!(
        store.progress("sara").unwrap().state(COMPARE),
        State::NeedsPractice
    );

    let session = &store.sessions("sara").unwrap()[0];
    let saved = session.evidence[2].review.as_ref().unwrap();
    assert_eq!(saved.verdict, Verdict::Incorrect);
    assert_eq!(saved.note.as_deref(), Some("Compared the tops only"));
    assert!(store.pending_reviews("sara").unwrap().is_empty());
    assert!(
        store
            .apply_review(&pending[0], Verdict::Correct, "")
            .is_err(),
        "an answer is reviewed once"
    );
}

#[test]
fn a_review_never_replaces_newer_evidence_or_a_teacher_decision() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    store.add_learner("Sara").unwrap();
    record(&store, "sara", "2026-12-01T10:00:00Z", Verdict::Incorrect);
    record(&store, "sara", "2026-12-02T10:00:00Z", Verdict::Correct);

    // Reviewing the older session changes that session only.
    let pending = store.pending_reviews("sara").unwrap();
    assert_eq!(pending.len(), 2);
    let outcome = store
        .apply_review(&pending[0], Verdict::Correct, "")
        .unwrap();
    assert!(!outcome.progress_updated);
    assert_eq!(
        store.progress("sara").unwrap().state(COMPARE),
        State::Understood
    );

    // A teacher decision is kept.
    store
        .set_state(
            "sara",
            COMPARE,
            Override {
                state: State::ReviewLater,
                note: String::new(),
            },
        )
        .unwrap();
    let outcome = store
        .apply_review(&pending[1], Verdict::Incorrect, "")
        .unwrap();
    assert!(!outcome.progress_updated);
    assert_eq!(
        store.progress("sara").unwrap().state(COMPARE),
        State::ReviewLater
    );

    assert!(
        store
            .apply_review(&pending[1], Verdict::NeedsReview, "")
            .is_err()
    );
}

#[test]
fn the_interactive_review_skips_and_quits() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    let library = library();
    store.add_learner("Sara").unwrap();
    store.add_learner("Omar").unwrap();
    record(&store, "sara", "2026-12-01T10:00:00Z", Verdict::Correct);
    record(&store, "omar", "2026-12-01T11:00:00Z", Verdict::Correct);
    record(&store, "omar", "2026-12-02T11:00:00Z", Verdict::Correct);
    let mut items = store.pending_reviews("sara").unwrap();
    items.extend(store.pending_reviews("omar").unwrap());

    // Skip Sara, an unknown key then "correct" with a note for Omar, then quit.
    let input = "s\nyes\nc\nClear explanation\nq\n";
    let mut out = Vec::new();
    let summary = review::run(&store, &library, &items, &mut Cursor::new(input), &mut out).unwrap();
    assert_eq!(summary.reviewed, 1);
    assert_eq!(summary.skipped, 1);

    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("[1/3] Sara · Comparing fractions"));
    assert!(
        text.contains("Uses a common denominator"),
        "shows the rubric"
    );
    assert!(text.contains("Please type c, i, s or q."));
    assert_eq!(store.pending_reviews("sara").unwrap().len(), 1);
    assert_eq!(store.pending_reviews("omar").unwrap().len(), 1);
}

#[test]
fn reports_show_states_waiting_answers_and_notes() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    // The three English sample lessons keep the expected tables short.
    let mut library = library();
    library.units.retain(|u| u.language == "en");
    assert_eq!(library.units.len(), 3);
    store.add_learner("Sara").unwrap();
    store.add_learner("Omar, Jr").unwrap();
    record(&store, "sara", "2026-12-01T10:00:00Z", Verdict::Correct);
    store
        .set_state(
            "omar-jr",
            "science.electricity.circuit",
            Override {
                state: State::ReviewLater,
                note: "Was \"absent\", catch up".into(),
            },
        )
        .unwrap();

    let rows: Vec<LearnerReport> = store
        .learners()
        .unwrap()
        .into_iter()
        .map(|learner| {
            let mut waiting = BTreeMap::new();
            for item in store.pending_reviews(&learner.id).unwrap() {
                *waiting.entry(item.session.unit.clone()).or_insert(0) += 1;
            }
            LearnerReport {
                progress: store.progress(&learner.id).unwrap(),
                learner,
                waiting,
            }
        })
        .collect();
    let now = clock::now();

    let md = report::build("Class 5A", &now, &library, &rows, Format::Markdown);
    assert!(md.starts_with("# Progress report: Class 5A"));
    assert!(md.contains("| Sara | Understood ✎ | · | · |"), "{md}");
    assert!(md.contains("| Omar, Jr | · | · | Review |"), "{md}");
    assert!(md.contains("- Sara: 1 open answer(s)"));
    assert!(md.contains("Review later: Was \"absent\", catch up"));
    assert!(md.contains("| `math.fractions.compare` | 1 | 0 | 0 | 0 | 1 |"));

    let csv = report::build("Class 5A", &now, &library, &rows, Format::Csv);
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines.len(), 1 + 2 * library.units.len());
    assert!(lines.iter().any(|l| l.starts_with(
        "omar-jr,\"Omar, Jr\",science.electricity.circuit,\"Current, voltage and resistance\",review_later,teacher,"
    ) && l.ends_with(",0,0,\"Was \"\"absent\"\", catch up\"")));
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("sara,Sara,math.fractions.compare,")
                && l.contains(",understood,session,2026-12-01T10:00:00Z,1,1,"))
    );

    let empty = report::build("Nobody", &now, &library, &[], Format::Markdown);
    assert!(empty.contains("Nothing to report yet."));
}

#[test]
fn sessions_saved_by_version_0_1_still_load() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    store.add_learner("Sara").unwrap();
    let old = r#"{"learner":"sara","unit":"math.fractions.compare","started_at":"x","finished_at":"x",
        "evidence":[{"prompt":"p","answer":"a","verdict":"needs_review"}],"state":"learning"}"#;
    let folder = dir.path().join("sessions/sara");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("old.json"), old).unwrap();
    assert_eq!(store.pending_reviews("sara").unwrap().len(), 1);
}

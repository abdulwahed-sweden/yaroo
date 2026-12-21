//! End-to-end tests: the sample library, a full lesson, the data folder,
//! the lesson pack and the offline export.

use std::io::Cursor;
use std::path::Path;

use yaroo::answer::Verdict;
use yaroo::progress::{Override, Session, State, state_from_evidence, suggest_next};
use yaroo::store::Store;
use yaroo::unit::{Level, Library, validate};
use yaroo::{clock, export, lesson, pack};

fn library() -> Library {
    Library::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("units")).unwrap()
}

#[test]
fn sample_units_are_valid() {
    let library = library();
    assert!(library.units.len() >= 3);
    let problems = validate(&library);
    assert!(
        problems.iter().all(|p| p.level != Level::Error),
        "{problems:#?}"
    );
    assert!(
        problems.is_empty(),
        "sample units should have no warnings: {problems:#?}"
    );
}

/// Answers for `math.fractions.equivalent`: Enter for the three text-only
/// stages, three practice answers, then three assessment answers.
fn run_equivalent(assessment: [&str; 3]) -> Vec<yaroo::progress::AnswerRecord> {
    let library = library();
    let unit = library.get("math.fractions.equivalent").unwrap();
    let script = format!("\n\n\n2\n6/8\n2/3\n{}\n", assessment.join("\n"));
    let mut output = Vec::new();
    let evidence = lesson::run(unit, &mut Cursor::new(script), &mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("Equivalent fractions"));
    assert!(text.contains("Check your understanding"));
    evidence
}

#[test]
fn a_perfect_lesson_is_understood() {
    let evidence = run_equivalent(["6/15", "2/3", "2"]);
    assert_eq!(evidence.len(), 3);
    assert!(evidence.iter().all(|a| a.verdict == Verdict::Correct));
    assert_eq!(state_from_evidence(&evidence), State::Understood);
}

#[test]
fn mistakes_are_diagnosed_and_lower_the_state() {
    let evidence = run_equivalent(["6/15", "4/6", "1"]);
    assert_eq!(
        evidence[1].diagnosis.as_deref(),
        Some("incomplete-simplification")
    );
    assert_eq!(evidence[2].verdict, Verdict::Incorrect);
    assert_eq!(state_from_evidence(&evidence), State::Learning);
}

#[test]
fn skipped_assessment_questions_count_as_incorrect() {
    let evidence = run_equivalent(["skip", "2/3", "2"]);
    assert_eq!(evidence[0].verdict, Verdict::Incorrect);
    assert_eq!(state_from_evidence(&evidence), State::NeedsPractice);
}

#[test]
fn input_that_ends_early_saves_nothing() {
    let library = library();
    let unit = library.get("math.fractions.equivalent").unwrap();
    let result = lesson::run(unit, &mut Cursor::new("\n\n"), &mut Vec::new());
    assert!(result.is_err());
}

#[test]
fn the_data_folder_records_sessions_and_overrides() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    // The English sample lessons, as for a learner who learns in English.
    let mut library = library();
    library.units.retain(|u| u.language == "en");

    let sara = store.add_learner("Sara").unwrap();
    assert_eq!(sara.id, "sara");
    assert!(store.add_learner("sara").is_err(), "ids must be unique");
    assert!(store.add_learner("سارة").is_err(), "needs an explicit id");
    store.add_learner_with_id("سارة", "sara-2").unwrap();
    assert_eq!(store.learners().unwrap().len(), 2);

    // A new learner starts with the unit that has no prerequisites.
    let next = suggest_next(&library, &store.progress("sara").unwrap()).unwrap();
    assert_eq!(next.unit.id, "math.fractions.equivalent");

    let evidence = run_equivalent(["6/15", "2/3", "2"]);
    let session = Session {
        learner: "sara".into(),
        unit: "math.fractions.equivalent".into(),
        started_at: clock::now(),
        finished_at: clock::now(),
        state: state_from_evidence(&evidence),
        evidence,
        unit_version: None,
        unit_fingerprint: None,
    };
    store.record_session(&session).unwrap();
    assert_eq!(store.sessions("sara").unwrap().len(), 1);

    let progress = store.progress("sara").unwrap();
    assert_eq!(
        progress.state("math.fractions.equivalent"),
        State::Understood
    );
    // The prerequisite is understood, so the next unit unlocks.
    let next = suggest_next(&library, &progress).unwrap();
    assert_eq!(next.unit.id, "math.fractions.compare");

    // A teacher override wins and is kept with its note.
    store
        .set_state(
            "sara",
            "math.fractions.equivalent",
            Override {
                state: State::ReviewLater,
                note: "Revise before the test".into(),
            },
        )
        .unwrap();
    let progress = store.progress("sara").unwrap();
    let entry = &progress.units["math.fractions.equivalent"];
    assert_eq!(entry.state, State::ReviewLater);
    assert_eq!(entry.note.as_deref(), Some("Revise before the test"));
    assert_eq!(entry.sessions, 1);
    let next = suggest_next(&library, &progress).unwrap();
    assert_eq!(next.unit.id, "math.fractions.equivalent");

    assert!(
        store
            .set_state(
                "nobody",
                "math.fractions.equivalent",
                Override {
                    state: State::Learning,
                    note: String::new()
                }
            )
            .is_err()
    );
}

#[test]
fn lesson_pack_hides_nothing_the_tutor_needs() {
    let library = library();
    let unit = library.get("math.fractions.compare").unwrap();
    let text = pack::build(unit);
    assert!(text.starts_with("# Lesson pack: Comparing fractions"));
    assert!(text.contains("YAROO REPORT"));
    assert!(text.contains("unit: math.fractions.compare"));
    assert!(text.contains("A bigger denominator means a bigger fraction."));
    assert!(text.contains("expected answer:* 15/20"));
}

#[test]
fn export_is_one_offline_page() {
    let library = library();
    let mut unit = library.get("science.electricity.circuit").unwrap().clone();
    let html = export::build(&unit);
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert!(html.contains("dir=\"ltr\""));
    assert!(html.contains("<style>") && html.contains("<script>"));
    assert!(
        !html.contains("http://") && !html.contains("https://"),
        "no outside links"
    );
    assert!(html.contains("<strong>current</strong>"));

    unit.language = "ar".into();
    unit.title = "<التيار>".into();
    let html = export::build(&unit);
    assert!(html.contains("lang=\"ar\" dir=\"rtl\""));
    assert!(html.contains("&lt;التيار&gt;"), "titles are escaped");
}

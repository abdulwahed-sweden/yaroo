//! Lessons in several languages: every translation (`<unit id>.<language>`)
//! must teach and check exactly what the original does, and learners must be
//! able to answer in their own script.

use std::io::Cursor;
use std::path::Path;

use yaroo::answer::{AnswerKey, Verdict};
use yaroo::book::Shelf;
use yaroo::lesson;
use yaroo::progress::{State, state_from_evidence};
use yaroo::unit::{Item, Library, Unit};

fn library() -> Library {
    Library::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("units")).unwrap()
}

/// What a lesson checks, without its wording: stage kinds, and for each
/// question its answer key (except words, which are translated), criteria and
/// misconceptions.
fn shape(unit: &Unit) -> Vec<String> {
    let mut shape = vec![
        format!("level {:?}", unit.level),
        format!("subject {}", unit.subject),
        format!(
            "criteria {:?}",
            unit.success_criteria
                .iter()
                .map(|c| &c.id)
                .collect::<Vec<_>>()
        ),
        format!(
            "refs {:?}",
            unit.curriculum_refs
                .iter()
                .map(|r| (&r.source, &r.code, &r.text))
                .collect::<Vec<_>>()
        ),
    ];
    for stage in &unit.stages {
        shape.push(format!("stage {:?}", stage.kind));
        for item in &stage.items {
            let Item::Question(q) = item else { continue };
            let key = match &q.answer {
                AnswerKey::Choice { options, correct } => {
                    format!("choice of {} {correct:?}", options.len())
                }
                AnswerKey::Text { .. } => "text".to_owned(),
                AnswerKey::Open { rubric } => format!("open, {} points", rubric.len()),
                other => serde_json::to_string(other).unwrap(),
            };
            shape.push(format!(
                "question {key} {:?} {:?} hints {}",
                q.criteria,
                q.misconceptions,
                q.hints.len()
            ));
        }
    }
    shape
}

const TRANSLATIONS: [(&str, &str); 2] = [("ar", "ar"), ("sv", "sv")];

#[test]
fn translations_teach_and_check_the_same() {
    let library = library();
    let originals: Vec<&Unit> = library
        .units
        .iter()
        .filter(|u| {
            !TRANSLATIONS
                .iter()
                .any(|(suffix, _)| u.id.ends_with(&format!(".{suffix}")))
        })
        .collect();
    assert!(originals.len() >= 3);
    for original in originals {
        for (suffix, language) in TRANSLATIONS {
            let id = format!("{}.{suffix}", original.id);
            let translation = library
                .get(&id)
                .unwrap_or_else(|| panic!("{id} is missing"));
            assert_eq!(translation.language, language, "{id}");
            assert_eq!(translation.version, original.version, "{id}");
            assert_eq!(
                shape(translation),
                shape(original),
                "{id} differs from {}",
                original.id
            );
            // Prerequisites point at the same lesson in the same language.
            let expected: Vec<String> = original
                .prerequisites
                .iter()
                .map(|p| format!("{p}.{suffix}"))
                .collect();
            assert_eq!(translation.prerequisites, expected, "{id}");
            // Every misconception of the original is explained in the translation.
            for m in &original.misconceptions {
                assert!(
                    translation.misconception(&m.id).is_some(),
                    "{id} lacks {}",
                    m.id
                );
            }
        }
    }
}

#[test]
fn each_language_has_its_book() {
    let shelf = Shelf::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("books")).unwrap();
    for (suffix, language) in TRANSLATIONS {
        let book = shelf.find(&format!("math.fractions.{suffix}")).unwrap();
        assert_eq!(book.language, language);
        assert!(
            book.unit_ids()
                .all(|id| id.ends_with(&format!(".{suffix}")))
        );
    }
    assert!(shelf.find("math.fractions.ar").unwrap().is_right_to_left());
}

#[test]
fn an_arabic_lesson_answered_with_arabic_digits() {
    let library = library();
    let unit = library.get("math.fractions.equivalent.ar").unwrap();
    // Three text stages, three practice answers, three assessment answers.
    let script = "\n\n\n٢\n٦/٨\n٢/٣\n٦/١٥\n٤/٦\n٢\n";
    let mut output = Vec::new();
    let evidence = lesson::run(unit, &mut Cursor::new(script), &mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    let verdicts: Vec<Verdict> = evidence.iter().map(|a| a.verdict).collect();
    assert_eq!(
        verdicts,
        [Verdict::Correct, Verdict::Incorrect, Verdict::Correct]
    );
    // The mistake is explained in Arabic, from the lesson itself.
    assert!(text.contains("تابع القسمة حتى لا يبقى عامل مشترك"), "{text}");
    assert_eq!(state_from_evidence(&evidence), State::NeedsPractice);
}

#[test]
fn a_swedish_lesson_answered_with_a_decimal_comma() {
    let library = library();
    let unit = library.get("science.electricity.circuit.sv").unwrap();
    let script = "\n\n\n2\n0,2\n3\nen sluten krets\nSpänningen driver.\n";
    let evidence = lesson::run(unit, &mut Cursor::new(script), &mut Vec::new()).unwrap();
    assert_eq!(evidence[0].verdict, Verdict::Correct);
    assert_eq!(evidence[1].verdict, Verdict::Correct);
    assert_eq!(evidence[2].verdict, Verdict::NeedsReview);
}

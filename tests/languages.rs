//! Lessons in several languages: every translation (`<unit id>.<language>`)
//! must teach and check exactly what the original does, and learners must be
//! able to answer in their own script.

use std::io::Cursor;
use std::path::Path;

use yaroo::answer::{AnswerKey, Verdict};
use yaroo::book::Shelf;
use yaroo::export;
use yaroo::lesson;
use yaroo::progress::{State, state_from_evidence};
use yaroo::site;
use yaroo::tutor::{self, Chat, Message};
use yaroo::unit::{Item, Library, Unit};
use yaroo::voice;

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
    // The words around the lesson are Arabic too.
    for words in ["الهدف:", "تحقق من فهمك", "صحيح!", "اكتب كسراً مثل 3/4 > "]
    {
        assert!(text.contains(words), "missing {words}: {text}");
    }
    for english in ["Goal:", "Correct!", "Type a", "Check your understanding"] {
        assert!(!text.contains(english), "English {english}: {text}");
    }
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

#[test]
fn a_swedish_lesson_speaks_swedish_and_skips_with_hoppa() {
    let library = library();
    let unit = library.get("math.fractions.equivalent.sv").unwrap();
    let script = "\n\n\nhoppa\n5/8\n6/8\nskip\n6/15\n2/3\n2\n";
    let mut output = Vec::new();
    let evidence = lesson::run(unit, &mut Cursor::new(script), &mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    assert_eq!(evidence.len(), 3);
    for words in [
        "Mål:",
        "Du ska visa att du:",
        "(Skriv `hoppa` för att hoppa över en fråga.)",
        "--- Övning ---",
        "Överhoppad. Svaret är: 2. 3/6",
        "Inte riktigt.",
        "Rätt!",
        "Skriv ett bråk, till exempel 3/4 > ",
        "--- Kontrollera din förståelse ---",
    ] {
        assert!(text.contains(words), "missing {words}: {text}");
    }
    assert!(!text.contains("Goal:"), "{text}");
}

#[test]
fn offline_pages_use_the_lesson_language() {
    let library = library();
    let arabic = export::build(library.get("math.fractions.equivalent.ar").unwrap());
    for words in [
        "<html lang=\"ar\" dir=\"rtl\">",
        "<strong>الهدف:</strong>",
        "hidden>اقرأ بصوت عالٍ</button>",
        "<h2>تحقق من فهمك</h2>",
        "<button type=\"submit\">تحقّق</button>",
        "الرياضيات",
        "الإصدار 1.0 · البصمة ",
        "id=\"yaroo-words\"",
        "\"pleaseAnswer\":\"من فضلك أجب أولاً.\"",
        "(أو كسر مكافئ له)",
    ] {
        assert!(arabic.contains(words), "missing {words}");
    }
    for english in [
        ">Read aloud<",
        ">Check<",
        "Goal:",
        "Made with",
        "or an equivalent",
    ] {
        assert!(!arabic.contains(english), "English {english}");
    }

    let swedish = export::build(library.get("science.electricity.circuit.sv").unwrap());
    for words in [
        ">Läs upp<",
        ">Kontrollera<",
        "<strong>Mål:</strong>",
        "Naturvetenskap",
    ] {
        assert!(swedish.contains(words), "missing {words}");
    }

    let english = export::build(library.get("math.fractions.equivalent").unwrap());
    assert!(english.contains("hidden>Read aloud</button>"));
    assert!(english.contains("<strong>Goal:</strong>"));
}

#[test]
fn a_language_without_its_own_words_gets_english() {
    let library = library();
    let mut unit = library.get("math.fractions.equivalent").unwrap().clone();
    unit.language = "fi".to_owned();
    let page = export::build(&unit);
    assert!(page.contains("<html lang=\"fi\" dir=\"ltr\">"));
    assert!(page.contains("<strong>Goal:</strong>"));
    let mut output = Vec::new();
    lesson::run(
        &unit,
        &mut Cursor::new("\n\n\n2\n6/8\n2/3\n6/15\n2/3\n2\n"),
        &mut output,
    )
    .unwrap();
    assert!(String::from_utf8(output).unwrap().contains("Correct!"));
}

#[test]
fn the_site_links_back_in_each_language() {
    let library = library();
    let shelf = Shelf::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("books")).unwrap();
    let files = site::build_in("ar", "مكتبة", &library, &shelf);
    let page = |path: &str| {
        &files
            .iter()
            .find(|f| f.path == path)
            .unwrap_or_else(|| panic!("no {path}"))
            .content
    };
    let index = page("index.html");
    assert!(index.contains("<html lang=\"ar\" dir=\"rtl\">"));
    assert!(index.contains("<h2>الكتب</h2>"));
    assert!(index.contains("الرياضيات"));
    assert!(page("units/math.fractions.equivalent.ar.html").contains(">→ المكتبة</a>"));
    assert!(page("units/math.fractions.equivalent.sv.html").contains(">← Bibliotek</a>"));
    assert!(page("units/math.fractions.equivalent.html").contains(">← Library</a>"));
    assert!(page("books/math.fractions.sv.html").contains(">← Bibliotek</a>"));
    assert!(page("books/math.fractions.sv.html").contains("Gjord med Yaroo"));
}

/// A tutor that always says the same thing.
struct Parrot;

impl Chat for Parrot {
    fn reply(&mut self, _messages: &[Message]) -> anyhow::Result<String> {
        Ok("أحسنت.".to_owned())
    }
}

#[test]
fn the_tutor_chat_is_labelled_in_the_lesson_language() {
    let library = library();
    let unit = library.get("math.fractions.equivalent.ar").unwrap();
    let mut output = Vec::new();
    tutor::run(
        unit,
        &mut Parrot,
        &mut Cursor::new("مرحباً\n/end\n"),
        &mut output,
    )
    .unwrap();
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("المرشد: أحسنت."), "{text}");
    assert!(text.contains("أنت: "), "{text}");
    assert!(text.contains("المرشد يكتب ملاحظة لمعلمك"), "{text}");
    // Read aloud without the labels.
    assert_eq!(
        voice::speakable("المرشد: أحسنت.\nأنت: شكراً"),
        "أحسنت.\nشكراً"
    );
    assert_eq!(voice::speakable("Handledaren: Bra!"), "Bra!");
}

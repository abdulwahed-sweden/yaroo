//! Lesson library tests: books, versioned editions, sessions that remember
//! the content they used, and the offline site.

use std::fs;
use std::path::Path;

use yaroo::book::{self, Shelf};
use yaroo::edition::{Editions, Published};
use yaroo::phrases::EN;
use yaroo::progress::{Override, Progress, Session, State, suggest_next_in};
use yaroo::site;
use yaroo::store::Store;
use yaroo::unit::{Level, Library};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn library() -> Library {
    Library::load(&root().join("units")).unwrap()
}

fn shelf() -> Shelf {
    Shelf::load(&root().join("books")).unwrap()
}

#[test]
fn sample_books_are_valid() {
    let library = library();
    let shelf = shelf();
    assert!(!shelf.books.is_empty());
    let problems = book::validate(&shelf, &library);
    assert!(problems.is_empty(), "{problems:#?}");

    let fractions = shelf.find("math.fractions").unwrap();
    let ids: Vec<&str> = fractions.unit_ids().collect();
    assert_eq!(
        ids,
        ["math.fractions.equivalent", "math.fractions.compare"],
        "book keeps teaching order"
    );
}

#[test]
fn missing_books_folder_is_an_empty_shelf() {
    let dir = tempfile::tempdir().unwrap();
    let shelf = Shelf::load(&dir.path().join("no-such-folder")).unwrap();
    assert!(shelf.books.is_empty());
}

#[test]
fn book_problems_are_reported() {
    let dir = tempfile::tempdir().unwrap();
    // Unknown unit, a duplicate, and a unit placed before its prerequisite.
    fs::write(
        dir.path().join("bad.book.json"),
        r#"{
          "id": "bad.book",
          "title": "Bad book",
          "sections": [
            { "title": "One", "units": ["math.fractions.compare", "no.such.unit"] },
            { "title": "Two", "units": ["math.fractions.equivalent", "math.fractions.compare"] }
          ]
        }"#,
    )
    .unwrap();
    let shelf = Shelf::load(dir.path()).unwrap();
    let problems = book::validate(&shelf, &library());
    let errors = problems.iter().filter(|p| p.level == Level::Error).count();
    let warnings = problems
        .iter()
        .filter(|p| p.level == Level::Warning)
        .count();
    assert_eq!(errors, 2, "unknown unit and duplicate: {problems:#?}");
    assert_eq!(warnings, 1, "prerequisite order: {problems:#?}");
    assert!(problems.iter().all(|p| p.unit == "book bad.book"));
}

#[test]
fn next_in_book_follows_teaching_order_and_prerequisites() {
    let library = library();
    let shelf = shelf();
    let units = shelf.find("math.fractions").unwrap().units(&library);

    let mut progress = Progress::default();
    let first = suggest_next_in(&units, &progress).unwrap();
    assert_eq!(first.unit.id, "math.fractions.equivalent");

    // Even listed first, a unit waits for its prerequisites.
    let reversed: Vec<_> = units.iter().rev().copied().collect();
    let first = suggest_next_in(&reversed, &progress).unwrap();
    assert_eq!(first.unit.id, "math.fractions.equivalent");

    let understood = Override {
        state: State::Understood,
        note: String::new(),
    };
    progress.apply_override("math.fractions.equivalent", understood, "t".into());
    let next = suggest_next_in(&units, &progress).unwrap();
    assert_eq!(next.unit.id, "math.fractions.compare");

    // A unit outside the book is never suggested.
    let only_compare = vec![units[1]];
    progress.apply_override(
        "math.fractions.compare",
        Override {
            state: State::Understood,
            note: String::new(),
        },
        "t".into(),
    );
    assert!(suggest_next_in(&only_compare, &progress).is_none());
}

#[test]
fn editions_follow_the_version_rules() {
    let dir = tempfile::tempdir().unwrap();
    let editions = Editions::new(dir.path());
    let mut unit = library().get("math.fractions.equivalent").unwrap().clone();

    // No version: refused.
    let versioned = unit.version.take();
    assert!(editions.publish(&unit).is_err());
    unit.version = versioned;
    assert_eq!(unit.version.as_deref(), Some("1.0"));

    // First publish writes a file; the same content again does nothing.
    let Published::New(path) = editions.publish(&unit).unwrap() else {
        panic!("first publish should write a new edition");
    };
    assert!(path.ends_with("math.fractions.equivalent/1.0.json"));
    assert_eq!(
        editions.publish(&unit).unwrap(),
        Published::AlreadyPublished
    );

    // Changed content under the same version: refused, with a suggestion.
    unit.title.push_str(" (new)");
    let error = editions.publish(&unit).unwrap_err().to_string();
    assert!(error.contains("1.1"), "{error}");

    // Raised version: accepted. An older version: refused.
    unit.version = Some("1.1".into());
    assert!(matches!(editions.publish(&unit), Ok(Published::New(_))));
    unit.version = Some("0.9".into());
    assert!(editions.publish(&unit).is_err());

    let list = editions.list("math.fractions.equivalent").unwrap();
    let versions: Vec<&str> = list.iter().map(|e| e.version.as_str()).collect();
    assert_eq!(versions, ["1.0", "1.1"]);
    let old = editions.get("math.fractions.equivalent", "1.0").unwrap();
    assert!(
        !old.unit.title.ends_with("(new)"),
        "an edition never changes"
    );
    assert_eq!(old.fingerprint, old.unit.fingerprint());
}

#[test]
fn changes_after_publishing_are_warned_about() {
    let dir = tempfile::tempdir().unwrap();
    let editions = Editions::new(dir.path());
    let mut library = library();
    for unit in &library.units {
        editions.publish(unit).unwrap();
    }
    assert!(editions.check_changes(&library).unwrap().is_empty());

    library.units[0].title.push_str(" (edited)");
    let problems = editions.check_changes(&library).unwrap();
    assert_eq!(problems.len(), 1, "{problems:#?}");
    assert_eq!(problems[0].level, Level::Warning);
    assert!(problems[0].message.contains("raise the version"));
}

#[test]
fn sessions_remember_the_content_version() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    let learner = store.add_learner("Sara").unwrap();
    let library = library();
    let unit = library.get("math.fractions.equivalent").unwrap();

    let session = Session {
        learner: learner.id.clone(),
        unit: unit.id.clone(),
        started_at: "2026-01-01T10:00:00Z".into(),
        finished_at: "2026-01-01T10:10:00Z".into(),
        evidence: Vec::new(),
        state: State::Learning,
        unit_version: unit.version.clone(),
        unit_fingerprint: Some(unit.fingerprint()),
    };
    store.record_session(&session).unwrap();
    let saved = store.sessions(&learner.id).unwrap();
    assert_eq!(saved, [session]);
    assert_eq!(saved[0].unit_version.as_deref(), Some("1.0"));
    assert_eq!(saved[0].unit_fingerprint.as_ref().unwrap().len(), 64);
}

#[test]
fn fingerprint_changes_with_content_only() {
    let library = library();
    let unit = library.get("math.fractions.equivalent").unwrap();
    let same = unit.clone();
    assert_eq!(unit.fingerprint(), same.fingerprint());
    let mut changed = unit.clone();
    changed.title.push('!');
    assert_ne!(unit.fingerprint(), changed.fingerprint());
}

#[test]
fn site_is_linked_and_offline() {
    let library = library();
    let shelf = shelf();
    let files = site::build("Test library", &library, &shelf);

    let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
    assert!(paths.contains(&"index.html"));
    assert!(paths.contains(&"books/math.fractions.html"));
    for unit in &library.units {
        let page = format!("units/{}.html", unit.id);
        assert!(paths.contains(&page.as_str()), "missing {page}");
    }
    let languages = library.languages();
    assert!(languages.len() > 1, "the samples come in several languages");
    assert_eq!(
        files.len(),
        1 + languages.len() + shelf.books.len() + library.units.len()
    );

    for file in &files {
        assert!(
            !file.content.contains("http://") && !file.content.contains("https://"),
            "{} must not load anything from the network",
            file.path
        );
    }

    let page = |path: &str| &files.iter().find(|f| f.path == path).unwrap().content;
    assert!(page("index.html").contains("href=\"library/en.html\""));
    let english = page("library/en.html");
    let summary = format!(
        "{} · {}",
        EN.books_count(shelf.books.iter().filter(|b| b.language == "en").count()),
        EN.units(library.in_language("en").len())
    );
    assert!(english.contains(&summary), "{english}");
    assert!(english.contains("href=\"../books/math.fractions.html\""));
    assert!(english.contains("href=\"../units/science.electricity.circuit.html\""));
    let book = page("books/math.fractions.html");
    assert!(book.contains("href=\"../units/math.fractions.equivalent.html\""));
    assert!(book.contains("href=\"../library/en.html\""));
    let unit = page("units/math.fractions.compare.html");
    assert!(unit.contains("href=\"../library/en.html\""));
    assert!(unit.contains("Version 1.0 · fingerprint "));

    // Every relative link points at a page the site contains.
    for file in &files {
        let base = Path::new(&file.path).parent().unwrap();
        for link in file.content.split("href=\"").skip(1) {
            let target = link.split('"').next().unwrap();
            if target.starts_with('#') {
                continue;
            }
            let resolved = normalize(&base.join(target));
            assert!(
                paths.contains(&resolved.as_str()),
                "{} links to missing {target}",
                file.path
            );
        }
    }

    let dir = tempfile::tempdir().unwrap();
    let index_path = site::write(dir.path(), &files).unwrap();
    assert!(index_path.ends_with("index.html"));
    assert!(
        dir.path()
            .join("units/math.fractions.compare.html")
            .exists()
    );
}

/// Resolves `..` in a relative path.
fn normalize(path: &Path) -> String {
    let mut parts: Vec<String> = Vec::new();
    for part in path.components() {
        match part {
            std::path::Component::ParentDir => {
                parts.pop();
            }
            std::path::Component::Normal(p) => parts.push(p.to_string_lossy().into_owned()),
            _ => {}
        }
    }
    parts.join("/")
}

/// The right answer to a question, typed as a learner would.
fn right_answer(answer: &yaroo::answer::AnswerKey) -> String {
    use yaroo::answer::AnswerKey;
    match answer {
        AnswerKey::Choice { correct, .. } => correct
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(","),
        AnswerKey::Number { value, .. } => value.to_string(),
        AnswerKey::Text { accepted } => accepted[0].clone(),
        AnswerKey::Fraction { value, .. } => value.clone(),
        AnswerKey::Open { .. } => "My own explanation.".to_owned(),
    }
}

/// Every lesson can be played to the end, and every answer key accepts its
/// own right answer: a mistake in a key would fail a learner who is right.
#[test]
fn every_lesson_accepts_its_own_right_answers() {
    use yaroo::answer::Verdict;
    use yaroo::unit::Item;
    let library = library();
    for unit in &library.units {
        let mut script = String::new();
        let last = unit.stages.len() - 1;
        for (n, stage) in unit.stages.iter().enumerate() {
            let mut asked = false;
            for item in &stage.items {
                if let Item::Question(q) = item {
                    asked = true;
                    let answer = right_answer(&q.answer);
                    assert_ne!(
                        q.answer.check(&answer).verdict,
                        Verdict::Incorrect,
                        "{}: `{}` is not accepted for `{}`",
                        unit.id,
                        answer,
                        q.prompt
                    );
                    script.push_str(&answer);
                    script.push('\n');
                }
            }
            if !asked && n != last {
                script.push('\n');
            }
        }
        let evidence = yaroo::lesson::run(unit, &mut std::io::Cursor::new(script), &mut Vec::new())
            .unwrap_or_else(|e| panic!("{}: {e}", unit.id));
        assert!(
            evidence.iter().all(|a| a.verdict != Verdict::Incorrect),
            "{}: {evidence:?}",
            unit.id
        );
    }
}

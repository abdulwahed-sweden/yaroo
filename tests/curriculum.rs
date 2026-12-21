//! Phase 0.3: importing a curriculum, checking unit references and coverage.

use std::path::{Path, PathBuf};
use std::process::Command;

use yaroo::curriculum::{self, CurriculumSet, skolverket};
use yaroo::unit::{Level, Library};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn fixture() -> String {
    std::fs::read_to_string(root().join("tests/fixtures/skolverket-GRGRMAT01-excerpt.json"))
        .unwrap()
}

/// The units the curriculum excerpt was made for: the first sample lessons
/// in every language. The excerpt holds only a few targets, so the rest of
/// the library is checked against the full curriculum, not here.
const SAMPLES: [&str; 3] = [
    "math.fractions.equivalent",
    "math.fractions.compare",
    "science.electricity.circuit",
];

fn is_sample(id: &str) -> bool {
    SAMPLES
        .iter()
        .any(|s| id == *s || id.strip_prefix(s).is_some_and(|rest| rest.starts_with('.')))
}

fn library() -> Library {
    let mut library = Library::load(&root().join("units")).unwrap();
    library.units.retain(|u| is_sample(&u.id));
    library
}

/// A folder with copies of the sample unit files.
fn sample_folder(dir: &Path) -> PathBuf {
    let units = dir.join("units");
    std::fs::create_dir_all(&units).unwrap();
    for unit in library().units {
        let name = format!("{}.json", unit.id);
        std::fs::copy(root().join("units").join(&name), units.join(&name)).unwrap();
    }
    // The books of the samples: the fraction books.
    let books = dir.join("books");
    std::fs::create_dir_all(&books).unwrap();
    for language in ["", ".ar", ".sv"] {
        let name = format!("math.fractions{language}.json");
        std::fs::copy(root().join("books").join(&name), books.join(&name)).unwrap();
    }
    units
}

#[test]
fn a_subject_is_parsed_into_spans_areas_and_coded_targets() {
    let c = skolverket::parse_subject(&fixture(), "file:x", "2026-12-21T00:00:00Z").unwrap();
    assert_eq!(c.source, "skolverket");
    assert_eq!(c.subject_code, "GRGRMAT01");
    assert_eq!(c.subject_name, "Matematik");
    assert_eq!(c.file_name(), "skolverket.GRGRMAT01.json");
    let spans: Vec<&str> = c.spans.iter().map(|s| s.span.as_str()).collect();
    assert_eq!(spans, ["4-6", "7-9"]);
    let codes: Vec<&str> = c.targets().map(|(_, _, t)| t.code.as_str()).collect();
    assert_eq!(
        codes,
        [
            "GRGRMAT01/4-6/taluppfattning-och-tals-anvandning/1",
            "GRGRMAT01/4-6/taluppfattning-och-tals-anvandning/2",
            "GRGRMAT01/4-6/algebra/1",
            "GRGRMAT01/7-9/algebra/1",
        ]
    );
}

#[test]
fn curricula_are_saved_and_loaded_offline() {
    let dir = tempfile::tempdir().unwrap();
    let missing = CurriculumSet::load(&dir.path().join("nothing")).unwrap();
    assert!(
        missing.curricula.is_empty(),
        "a missing folder is an empty set"
    );

    let c = skolverket::parse_subject(&fixture(), "file:x", "now").unwrap();
    let path = CurriculumSet::save(dir.path(), &c).unwrap();
    assert!(path.ends_with("skolverket.GRGRMAT01.json"));
    let set = CurriculumSet::load(dir.path()).unwrap();
    assert_eq!(set.curricula, vec![c]);
    assert!(
        set.find("grgrmat01").is_ok(),
        "codes match in any letter case"
    );
    assert!(
        set.find("GRGRFYS01")
            .unwrap_err()
            .to_string()
            .contains("yaroo curriculum import GRGRFYS01")
    );
}

#[test]
fn unit_references_are_checked_against_imported_curricula() {
    let c = skolverket::parse_subject(&fixture(), "file:x", "now").unwrap();
    let set = CurriculumSet { curricula: vec![c] };
    let mut library = library();
    // The samples are correct: no problems. The physics reference is not
    // checked because physics is not imported.
    assert_eq!(curriculum::check_refs(&library, &set), vec![]);

    let unit = library
        .units
        .iter_mut()
        .find(|u| u.id == "math.fractions.equivalent")
        .unwrap();
    unit.curriculum_refs[0].text = "Rationella tal, däribland   negativa tal, och deras egenskaper samt hur talen kan delas upp och användas.".into();
    assert_eq!(
        curriculum::check_refs(&library, &set),
        vec![],
        "spacing is ignored"
    );

    let unit = library
        .units
        .iter_mut()
        .find(|u| u.id == "math.fractions.equivalent")
        .unwrap();
    unit.curriculum_refs[0].text = "Something else.".into();
    let problems = curriculum::check_refs(&library, &set);
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].level, Level::Warning);
    assert!(
        problems[0]
            .message
            .contains("differs from the official text")
    );

    let unit = library
        .units
        .iter_mut()
        .find(|u| u.id == "math.fractions.equivalent")
        .unwrap();
    unit.curriculum_refs[0].code = "GRGRMAT01/4-6/taluppfattning-och-tals-anvandning/99".into();
    let problems = curriculum::check_refs(&library, &set);
    assert_eq!(problems[0].level, Level::Error);
    assert!(problems[0].message.contains("does not exist"));
}

#[test]
fn coverage_shows_covered_and_open_targets() {
    let c = skolverket::parse_subject(&fixture(), "file:x", "now").unwrap();
    let library = library();
    let md = curriculum::coverage_report(&library, &[&c], None);
    assert!(md.contains("## Matematik (GRGRMAT01, skolverket)"));
    assert!(md.contains("| 4-6 | 1 of 3 |"));
    assert!(md.contains("| 7-9 | 0 of 1 |"));
    assert!(md.contains(
        "  - `GRGRMAT01/4-6/taluppfattning-och-tals-anvandning/1` → `math.fractions.compare`, `math.fractions.compare.ar`, `math.fractions.compare.sv`, `math.fractions.equivalent`, `math.fractions.equivalent.ar`, `math.fractions.equivalent.sv`"
    ));
    assert!(md.contains("  - `GRGRMAT01/4-6/algebra/1` → no unit yet"));

    let only = curriculum::coverage_report(&library, &[&c], Some("7-9"));
    assert!(!only.contains("| 4-6 |"));
    let none = curriculum::coverage_report(&library, &[], None);
    assert!(none.contains("No curriculum is imported yet"));
}

/// The real program, offline: import from a saved answer, validate, coverage.
#[test]
fn the_command_line_works_offline() {
    let dir = tempfile::tempdir().unwrap();
    let curriculum_dir = dir.path().join("curriculum");
    let units_dir = sample_folder(dir.path());
    let yaroo = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_yaroo"))
            .args(args)
            .arg("--units")
            .arg(&units_dir)
            .arg("--books")
            .arg(dir.path().join("books"))
            .arg("--curriculum")
            .arg(&curriculum_dir)
            .output()
            .unwrap();
        (
            output.status.success(),
            String::from_utf8(output.stdout).unwrap() + &String::from_utf8(output.stderr).unwrap(),
        )
    };
    let fixture_path = root().join("tests/fixtures/skolverket-GRGRMAT01-excerpt.json");
    let fixture_arg = fixture_path.to_str().unwrap();

    let (ok, text) = yaroo(&[
        "curriculum",
        "import",
        "GRGRFYS01",
        "--from-file",
        fixture_arg,
    ]);
    assert!(!ok && text.contains("answer is for `GRGRMAT01`"), "{text}");

    let (ok, text) = yaroo(&[
        "curriculum",
        "import",
        "GRGRMAT01",
        "--from-file",
        fixture_arg,
    ]);
    assert!(ok, "{text}");
    assert!(text.contains("2 grade span(s), 4 target(s)"));
    assert!(Path::new(&curriculum_dir.join("skolverket.GRGRMAT01.json")).exists());

    let (ok, text) = yaroo(&["curriculum", "list"]);
    assert!(ok && text.contains("GRGRMAT01"));
    let (ok, text) = yaroo(&["curriculum", "show", "GRGRMAT01", "--span", "7-9"]);
    assert!(ok && text.contains("GRGRMAT01/7-9/algebra/1") && !text.contains("4-6"));
    let (ok, text) = yaroo(&["curriculum", "show", "GRGRMAT01", "--span", "1-3"]);
    assert!(!ok && text.contains("available: 4-6, 7-9"));
    let (ok, text) = yaroo(&["validate"]);
    assert!(ok && text.contains("0 error(s), 0 warning(s)"), "{text}");
    let (ok, text) = yaroo(&["coverage", "--subject", "GRGRMAT01"]);
    assert!(ok && text.contains("| 4-6 | 1 of 3 |"));
}

//! Voice and accessibility tests: spoken answers in lessons and in the tutor
//! chat, the read-aloud wrapper, the real program's voice flags, and the
//! accessible export page. No microphone or speaker is needed: stand-in
//! commands play their part.

use std::collections::VecDeque;
use std::io::Cursor;
use std::path::Path;

use anyhow::{Result, bail};
use yaroo::answer::Verdict;
use yaroo::progress::{State, state_from_evidence};
use yaroo::tutor::{self, Chat, Message, Role};
use yaroo::unit::{Library, Unit};
use yaroo::voice::Listen;
use yaroo::{export, lesson};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn unit(id: &str) -> Unit {
    let library = Library::load(&root().join("units")).unwrap();
    library.get(id).unwrap().clone()
}

/// Hears what it is told to, in order. `Err` stands for a broken microphone.
struct ScriptedEars(VecDeque<Result<String>>);

impl ScriptedEars {
    fn new(heard: Vec<Result<&str>>) -> Self {
        Self(heard.into_iter().map(|h| h.map(str::to_owned)).collect())
    }
}

impl Listen for ScriptedEars {
    fn listen(&mut self) -> Result<String> {
        self.0
            .pop_front()
            .unwrap_or_else(|| bail!("nothing more to hear"))
    }
}

#[test]
fn spoken_answers_are_confirmed_before_they_count() {
    let unit = unit("math.fractions.equivalent");
    let mut ears = ScriptedEars::new(vec![
        Ok("2"),                               // practice: accepted with Enter
        Ok("six fifteenths"),                  // assessment 1: corrected by typing
        Err(anyhow::anyhow!("no microphone")), // assessment 2: falls back to typing
        Ok(""),                                // assessment 3: nothing heard …
        Ok("2."),                              // … then heard and accepted
    ]);
    // Three Enters for the text stages; then each "" asks the ears.
    let script = [
        "", "", "", // text stages
        "", "", // practice 1: listen, confirm
        "6/8", "2/3", // practice 2 and 3 typed
        "", "6/15", // assessment 1: listen, then type a correction
        "", "2/3", // assessment 2: listen fails, type
        "", "", "", // assessment 3: hears nothing, listen again, confirm
    ]
    .join("\n")
        + "\n";
    let mut output = Vec::new();
    let evidence =
        lesson::run_with_listener(&unit, &mut Cursor::new(script), &mut output, &mut ears).unwrap();
    let text = String::from_utf8(output).unwrap();

    assert!(text.contains("press Enter without typing"), "{text}");
    assert!(
        text.contains("I heard: 2\nPress Enter to use this"),
        "{text}"
    );
    assert!(text.contains("I heard: six fifteenths"), "{text}");
    assert!(text.contains("I could not listen: no microphone"), "{text}");
    assert!(text.contains("I heard nothing"), "{text}");

    let answers: Vec<&str> = evidence.iter().map(|a| a.answer.as_str()).collect();
    assert_eq!(answers, ["6/15", "2/3", "2"], "confirmed answers only");
    assert!(evidence.iter().all(|a| a.verdict == Verdict::Correct));
    assert_eq!(state_from_evidence(&evidence), State::Understood);
}

#[test]
fn without_listening_an_empty_answer_is_asked_again() {
    let unit = unit("math.fractions.equivalent");
    let script = "\n\n\n\n2\n6/8\n2/3\n6/15\n2/3\n2\n";
    let mut output = Vec::new();
    let evidence = lesson::run(&unit, &mut Cursor::new(script), &mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    assert!(!text.contains("Listening"));
    assert!(!text.contains("press Enter without typing"));
    assert_eq!(state_from_evidence(&evidence), State::Understood);
}

struct EchoTutor;

impl Chat for EchoTutor {
    fn reply(&mut self, messages: &[Message]) -> Result<String> {
        let last = &messages.last().unwrap().content;
        Ok(format!("You said: {last}"))
    }
}

#[test]
fn the_tutor_hears_spoken_messages() {
    let unit = unit("math.fractions.equivalent");
    let mut ears = ScriptedEars::new(vec![Ok("Is one half two quarters?")]);
    let mut output = Vec::new();
    let conversation = tutor::run_with_listener(
        &unit,
        &mut EchoTutor,
        &mut Cursor::new("\n\n/end\n"),
        &mut output,
        &mut ears,
    )
    .unwrap();
    let typed: Vec<&str> = conversation
        .messages
        .iter()
        .filter(|m| m.role == Role::User && !m.content.starts_with("[Yaroo]"))
        .map(|m| m.content.as_str())
        .collect();
    assert_eq!(typed, ["Is one half two quarters?"]);
    let text = String::from_utf8(output).unwrap();
    assert!(
        text.contains("Tutor: You said: Is one half two quarters?"),
        "{text}"
    );
}

#[test]
fn exported_pages_are_accessible() {
    let unit = unit("math.fractions.equivalent");
    let html = export::build(&unit);

    // One hidden read-aloud button for the header and one per stage.
    assert_eq!(
        html.matches("class=\"speak\" aria-pressed=\"false\" hidden>Read aloud</button>")
            .count(),
        1 + unit.stages.len()
    );
    assert!(html.contains("speechSynthesis"));
    assert!(html.contains(":focus-visible"));

    // Every answer field is named by its question, and the names exist.
    let fields = html.matches("<input name=\"answer\"").count()
        + html.matches("<textarea name=\"answer\"").count();
    let groups =
        html.matches("role=\"radiogroup\"").count() + html.matches("role=\"group\"").count();
    assert_eq!(
        html.matches("aria-labelledby=\"q").count(),
        fields + groups,
        "{html}"
    );
    for n in 1..=(fields + groups) {
        assert_eq!(
            html.matches(&format!("id=\"q{n}\"")).count(),
            1,
            "question {n} needs exactly one id"
        );
    }
    assert!(html.contains("aria-live=\"polite\""));
}

#[cfg(unix)]
mod program {
    use std::path::Path;
    use std::process::{Command, Output, Stdio};

    use super::root;

    fn yaroo(data: &Path, args: &[&str], stdin: &str, env: &[(&str, &str)]) -> Output {
        use std::io::Write;
        let mut command = Command::new(env!("CARGO_BIN_EXE_yaroo"));
        command
            .args(args)
            .arg("--units")
            .arg(root().join("units"))
            .arg("--data")
            .arg(data)
            .env_remove("YAROO_SPEAK_COMMAND")
            .env_remove("YAROO_LISTEN_COMMAND")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for (key, value) in env {
            command.env(key, value);
        }
        let mut child = command.spawn().unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(stdin.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    fn text(output: &Output) -> String {
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    }

    #[test]
    fn learn_speaks_and_listens_with_the_given_commands() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let spoken = dir.path().join("spoken.txt");
        assert!(
            yaroo(&data, &["learner", "add", "Sara"], "", &[])
                .status
                .success()
        );

        let speak = format!(
            "{{ echo \"[$YAROO_LANGUAGE]\"; cat; echo; }} >> '{}'",
            spoken.display()
        );
        let output = yaroo(
            &data,
            &["learn", "math.fractions.equivalent", "--speak", "--listen"],
            // The last assessment answer is spoken: Enter to listen, Enter to confirm.
            "\n\n\n2\n6/8\n2/3\n6/15\n2/3\n\n\n",
            &[
                ("YAROO_SPEAK_COMMAND", speak.as_str()),
                ("YAROO_LISTEN_COMMAND", "echo 2"),
            ],
        );
        let said = text(&output);
        assert!(output.status.success(), "{said}");
        assert!(said.contains("I heard: 2"), "{said}");
        assert!(
            said.contains("Your state in this unit is now: Understood"),
            "{said}"
        );

        let spoken = std::fs::read_to_string(&spoken).unwrap();
        assert!(spoken.starts_with("[en]\nHello Sara!"), "{spoken}");
        assert!(spoken.contains("Introduction\nCut a pizza"), "{spoken}");
        assert!(!spoken.contains("==="), "decoration is not spoken");
        assert!(spoken.contains("Your state in this unit is now: Understood"));
    }

    #[test]
    fn missing_voice_programs_are_explained() {
        let dir = tempfile::tempdir().unwrap();
        assert!(
            yaroo(dir.path(), &["learner", "add", "Sara"], "", &[])
                .status
                .success()
        );
        let output = yaroo(
            dir.path(),
            &["learn", "math.fractions.equivalent", "--listen"],
            "",
            &[],
        );
        assert!(!output.status.success());
        assert!(
            text(&output).contains("YAROO_LISTEN_COMMAND"),
            "{}",
            text(&output)
        );

        // With no speech program on PATH, --speak explains what to install.
        let mut command = Command::new(env!("CARGO_BIN_EXE_yaroo"));
        let output = command
            .args(["learn", "math.fractions.equivalent", "--speak", "--units"])
            .arg(root().join("units"))
            .arg("--data")
            .arg(dir.path())
            .env("PATH", dir.path())
            .env_remove("YAROO_SPEAK_COMMAND")
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(text(&output).contains("espeak-ng"), "{}", text(&output));
    }

    #[test]
    fn voice_check_says_and_hears() {
        let dir = tempfile::tempdir().unwrap();
        let spoken = dir.path().join("spoken.txt");
        let speak = format!("cat > '{}'", spoken.display());
        let output = yaroo(
            dir.path(),
            &["voice", "check", "--language", "sv"],
            "",
            &[
                ("YAROO_SPEAK_COMMAND", speak.as_str()),
                ("YAROO_LISTEN_COMMAND", "echo \"$YAROO_LANGUAGE hej\""),
            ],
        );
        let said = text(&output);
        assert!(output.status.success(), "{said}");
        assert!(said.contains("I heard: sv hej"), "{said}");
        assert_eq!(
            std::fs::read_to_string(&spoken).unwrap(),
            "Hello! This is how Yaroo sounds."
        );
    }
}

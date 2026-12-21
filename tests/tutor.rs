//! AI tutor tests. No real model is needed: a stand-in chat drives the
//! conversation, and a tiny fake server on 127.0.0.1 answers like an
//! OpenAI-compatible server, so the real HTTP code and the real program are
//! tested offline.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Cursor, Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

use anyhow::{Result, bail};
use yaroo::progress::State;
use yaroo::store::Store;
use yaroo::tutor::{self, Chat, Endpoint, Message, Role, TutorNote};
use yaroo::unit::{Library, Unit};

const REPORT: &str = "YAROO REPORT\nunit: math.fractions.equivalent\nc1: shown — explained 2/4 = 1/2\nmisconceptions seen: none\nsuggested state: needs_practice\nsummary: Good start. Needs more practice.";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn unit() -> Unit {
    let library = Library::load(&root().join("units")).unwrap();
    library.get("math.fractions.equivalent").unwrap().clone()
}

/// Answers from a script and remembers what it was sent.
struct ScriptedChat {
    replies: VecDeque<Result<String>>,
    seen: Vec<Vec<Message>>,
}

impl ScriptedChat {
    fn new(replies: Vec<Result<String>>) -> Self {
        Self {
            replies: replies.into(),
            seen: Vec::new(),
        }
    }
}

impl Chat for ScriptedChat {
    fn reply(&mut self, messages: &[Message]) -> Result<String> {
        self.seen.push(messages.to_vec());
        self.replies
            .pop_front()
            .unwrap_or_else(|| bail!("no more replies"))
    }
}

#[test]
fn conversation_ends_with_a_report() {
    let unit = unit();
    let mut chat = ScriptedChat::new(vec![
        Ok("Hello! What do you know about fractions?".into()),
        Ok("<think>check it</think>Yes, 2/4 and 1/2 are equal.".into()),
        Ok(REPORT.into()),
    ]);
    let mut output = Vec::new();
    let input = "\nIs 2/4 the same as 1/2?\n/end\n";
    let conversation = tutor::run(&unit, &mut chat, &mut Cursor::new(input), &mut output).unwrap();
    let text = String::from_utf8(output).unwrap();

    assert!(text.contains("Tutor: Hello!"), "{text}");
    assert!(
        text.contains("Tutor: Yes, 2/4 and 1/2 are equal."),
        "{text}"
    );
    assert!(
        !text.contains("YAROO REPORT"),
        "the report is for the teacher"
    );
    assert_eq!(conversation.learner_messages(), 1);
    assert_eq!(conversation.report.as_deref(), Some(REPORT));
    assert_eq!(tutor::suggested_state(REPORT), Some(State::NeedsPractice));

    // Every request starts with the instructions, built from the lesson pack.
    for request in &chat.seen {
        assert_eq!(request[0].role, Role::System);
        assert!(
            request[0]
                .content
                .contains("Lesson pack: Equivalent fractions")
        );
    }
    // The stored conversation leaves out the instructions and the report request.
    assert!(conversation.messages.iter().all(|m| m.role != Role::System));
    let last = conversation.messages.last().unwrap();
    assert_eq!(last.role, Role::Assistant);
    assert_eq!(last.content, "Yes, 2/4 and 1/2 are equal.");
}

#[test]
fn a_failed_answer_lets_the_learner_try_again() {
    let unit = unit();
    let mut chat = ScriptedChat::new(vec![
        Ok("Hello!".into()),
        Err(anyhow::anyhow!("server busy")),
        Ok("Now it works.".into()),
        Ok(REPORT.into()),
    ]);
    let mut output = Vec::new();
    let conversation = tutor::run(
        &unit,
        &mut chat,
        &mut Cursor::new("first try\nsecond try\n"),
        &mut output,
    )
    .unwrap();
    let text = String::from_utf8(output).unwrap();
    assert!(
        text.contains("The tutor did not answer: server busy"),
        "{text}"
    );
    let typed: Vec<&str> = conversation
        .messages
        .iter()
        .filter(|m| m.role == Role::User && !m.content.starts_with("[Yaroo]"))
        .map(|m| m.content.as_str())
        .collect();
    assert_eq!(typed, ["second try"], "the failed message is not kept");
    assert!(
        conversation.report.is_some(),
        "end of input also ends the talk"
    );
}

#[test]
fn silence_needs_no_report() {
    let unit = unit();
    let mut chat = ScriptedChat::new(vec![Ok("Hello!".into())]);
    let conversation = tutor::run(
        &unit,
        &mut chat,
        &mut Cursor::new("/end\n"),
        &mut Vec::new(),
    )
    .unwrap();
    assert_eq!(conversation.learner_messages(), 0);
    assert_eq!(conversation.report, None);
    assert_eq!(chat.seen.len(), 1, "no report was asked for");
}

#[test]
fn notes_never_change_progress() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    let learner = store.add_learner("Sara").unwrap();
    let note = TutorNote {
        learner: learner.id.clone(),
        unit: "math.fractions.equivalent".into(),
        unit_version: Some("1.0".into()),
        unit_fingerprint: unit().fingerprint(),
        model: "test-model".into(),
        started_at: "2026-01-01T10:00:00Z".into(),
        finished_at: "2026-01-01T10:20:00Z".into(),
        messages: vec![Message::new(Role::User, "hi")],
        report: Some(REPORT.into()),
        suggested_state: Some(State::Understood),
    };
    let path = store.record_tutor_note(&note).unwrap();
    assert!(path.starts_with(dir.path().join("tutor").join("sara")));
    assert_eq!(store.tutor_notes("sara").unwrap(), [note]);
    assert_eq!(
        store
            .progress("sara")
            .unwrap()
            .state("math.fractions.equivalent"),
        State::NotStarted
    );
    assert!(store.sessions("sara").unwrap().is_empty());
}

/// A fake OpenAI-compatible server. Returns its base address and the
/// requests it receives.
/// Requests a fake server received, as (request line, body).
type RequestLog = Arc<Mutex<Vec<(String, String)>>>;

fn fake_server(replies: Vec<&'static str>) -> (String, RequestLog) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!(
        "http://127.0.0.1:{}/v1",
        listener.local_addr().unwrap().port()
    );
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    let replies = Mutex::new(VecDeque::from(replies));
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut request_line = String::new();
            reader.read_line(&mut request_line).unwrap();
            let mut length = 0;
            loop {
                let mut header = String::new();
                reader.read_line(&mut header).unwrap();
                if header.trim().is_empty() {
                    break;
                }
                if let Some((name, value)) = header.split_once(':') {
                    if name.eq_ignore_ascii_case("content-length") {
                        length = value.trim().parse().unwrap();
                    }
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let request_line = request_line.trim().to_owned();
            log.lock()
                .unwrap()
                .push((request_line.clone(), String::from_utf8(body).unwrap()));
            let answer = if request_line.starts_with("GET /v1/models") {
                r#"{"object":"list","data":[{"id":"tiny-tutor","object":"model"}]}"#.to_owned()
            } else {
                let content = replies.lock().unwrap().pop_front().unwrap_or("…");
                serde_json::json!({
                    "choices": [{ "index": 0, "message": { "role": "assistant", "content": content } }]
                })
                .to_string()
            };
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}",
                answer.len()
            );
        }
    });
    (url, seen)
}

#[test]
fn endpoint_speaks_the_openai_compatible_api() {
    let (url, seen) = fake_server(vec!["Hi there!"]);
    let mut endpoint = Endpoint::new(&url).unwrap().with_key(Some("secret".into()));
    assert!(endpoint.is_local());
    assert_eq!(endpoint.models().unwrap(), ["tiny-tutor"]);
    assert_eq!(endpoint.choose_model().unwrap(), "tiny-tutor");

    let reply = endpoint
        .reply(&[
            Message::new(Role::System, "Be kind."),
            Message::new(Role::User, "Hello"),
        ])
        .unwrap();
    assert_eq!(reply, "Hi there!");

    let seen = seen.lock().unwrap();
    let (line, body) = seen.last().unwrap();
    assert!(line.starts_with("POST /v1/chat/completions"), "{line}");
    let body: serde_json::Value = serde_json::from_str(body).unwrap();
    assert_eq!(body["model"], "tiny-tutor");
    assert_eq!(body["stream"], false);
    assert_eq!(body["messages"][0]["role"], "system");
    assert_eq!(body["messages"][1]["content"], "Hello");
}

fn yaroo(data: &Path, args: &[&str], stdin: &str, tutor_url: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_yaroo"))
        .args(args)
        .arg("--units")
        .arg(root().join("units"))
        .arg("--data")
        .arg(data)
        .arg("--books")
        .arg(root().join("books"))
        .env("YAROO_TUTOR_URL", tutor_url)
        .env_remove("YAROO_TUTOR_MODEL")
        .env_remove("YAROO_TUTOR_KEY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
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
fn the_program_talks_saves_a_note_and_keeps_progress() {
    let (url, _) = fake_server(vec!["Hello! Shall we start?", "Exactly right.", REPORT]);
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path();
    assert!(
        yaroo(data, &["learner", "add", "Sara"], "", &url)
            .status
            .success()
    );

    let output = yaroo(
        data,
        &["tutor", "start", "math.fractions.equivalent"],
        "2/4 is 1/2\n/end\n",
        &url,
    );
    let said = text(&output);
    assert!(output.status.success(), "{said}");
    assert!(said.contains("Your tutor today is tiny-tutor"), "{said}");
    assert!(said.contains("Tutor: Exactly right."), "{said}");
    assert!(said.contains("Your progress has not changed"), "{said}");
    assert!(
        !data.join("progress").exists(),
        "a tutor note is never evidence"
    );

    let output = yaroo(data, &["tutor", "notes"], "", &url);
    let said = text(&output);
    assert!(
        said.contains("Suggested state: needs_practice (not applied)"),
        "{said}"
    );
    assert!(said.contains("YAROO REPORT"), "{said}");
    assert!(!said.contains("Learner: 2/4 is 1/2"));
    let said = text(&yaroo(
        data,
        &["tutor", "notes", "--conversation"],
        "",
        &url,
    ));
    assert!(said.contains("Learner: 2/4 is 1/2"), "{said}");

    let said = text(&yaroo(data, &["progress"], "", &url));
    assert!(
        said.contains("1 tutor note(s), not counted as evidence"),
        "{said}"
    );

    let said = text(&yaroo(data, &["tutor", "check"], "", &url));
    assert!(said.contains("model: tiny-tutor"), "{said}");
}

#[test]
fn remote_servers_need_permission() {
    let dir = tempfile::tempdir().unwrap();
    let output = yaroo(
        dir.path(),
        &["tutor", "check"],
        "",
        "https://ai.example.com/v1",
    );
    assert!(!output.status.success());
    assert!(
        text(&output).contains("--allow-remote"),
        "{}",
        text(&output)
    );
}

#[test]
fn a_missing_server_is_explained() {
    // A port that was free a moment ago: nothing listens there.
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let dir = tempfile::tempdir().unwrap();
    let url = format!("http://127.0.0.1:{port}/v1");
    let output = yaroo(dir.path(), &["tutor", "check"], "", &url);
    assert!(!output.status.success());
    assert!(
        text(&output).contains("cannot reach the AI server"),
        "{}",
        text(&output)
    );
}

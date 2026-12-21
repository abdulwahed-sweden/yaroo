//! Voice: optional speaking and listening through programs on this computer.
//!
//! Yaroo contains no speech engine. It runs one the user has installed:
//!
//! - a **speak command** reads text from standard input and says it aloud
//!   (for example `espeak-ng --stdin`, `say -f -` or Piper);
//! - a **listen command** records one answer and prints what was said on
//!   standard output (for example a small script around whisper.cpp).
//!
//! Both get the lesson's language in the environment variable
//! `YAROO_LANGUAGE`. Text goes to the speak command on standard input, never
//! inside the command line, so lesson text cannot change the command.
//!
//! Spoken answers are always shown and confirmed before they are used,
//! because assessment answers are evidence.

use std::io::{BufRead, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};

use crate::phrases::{self, Phrases};

/// Something that hears one answer.
pub trait Listen {
    /// Records one answer and returns the words that were heard.
    fn listen(&mut self) -> Result<String>;

    /// Whether listening is turned on.
    fn available(&self) -> bool {
        true
    }
}

/// Listening turned off: the learner types.
pub struct NoListening;

impl Listen for NoListening {
    fn listen(&mut self) -> Result<String> {
        bail!("listening is not turned on")
    }

    fn available(&self) -> bool {
        false
    }
}

/// Says text aloud with the speak command.
#[derive(Debug, Clone)]
pub struct Speaker {
    command: String,
    language: String,
}

impl Speaker {
    pub fn new(command: impl Into<String>, language: &str) -> Self {
        Self {
            command: command.into(),
            language: language.to_owned(),
        }
    }

    pub fn command(&self) -> &str {
        &self.command
    }

    /// Says `text` and waits until it has been said.
    pub fn speak(&self, text: &str) -> Result<()> {
        let text = speakable(text);
        if text.is_empty() {
            return Ok(());
        }
        let mut child = shell(&self.command)
            .env("YAROO_LANGUAGE", &self.language)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("cannot start the speak command `{}`", self.command))?;
        if let Some(mut stdin) = child.stdin.take() {
            // A command that stops reading early is not an error here; its exit
            // status below says whether it worked.
            let _ = stdin.write_all(text.as_bytes());
        }
        let output = child.wait_with_output()?;
        if !output.status.success() {
            bail!(
                "the speak command `{}` failed: {}",
                self.command,
                first_line(&output.stderr)
            );
        }
        Ok(())
    }
}

/// Hears answers with the listen command.
#[derive(Debug, Clone)]
pub struct Listener {
    command: String,
    language: String,
}

impl Listener {
    pub fn new(command: impl Into<String>, language: &str) -> Self {
        Self {
            command: command.into(),
            language: language.to_owned(),
        }
    }

    pub fn command(&self) -> &str {
        &self.command
    }
}

impl Listen for Listener {
    fn listen(&mut self) -> Result<String> {
        let output = shell(&self.command)
            .env("YAROO_LANGUAGE", &self.language)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .with_context(|| format!("cannot start the listen command `{}`", self.command))?;
        if !output.status.success() {
            bail!(
                "the listen command `{}` failed: {}",
                self.command,
                first_line(&output.stderr)
            );
        }
        Ok(clean_heard(&String::from_utf8_lossy(&output.stdout)))
    }
}

/// Writes to the screen as usual, and says aloud what was written each time
/// the output is flushed, which the lesson and the tutor do just before they
/// wait for the learner. If speaking fails once, it stops with a message and
/// the lesson goes on in text.
pub struct Narrator<W: Write> {
    inner: W,
    speaker: Option<Speaker>,
    pending: String,
}

impl<W: Write> Narrator<W> {
    pub fn new(inner: W, speaker: Option<Speaker>) -> Self {
        Self {
            inner,
            speaker,
            pending: String::new(),
        }
    }
}

impl<W: Write> Write for Narrator<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let written = self.inner.write(buf)?;
        if self.speaker.is_some() {
            self.pending
                .push_str(&String::from_utf8_lossy(&buf[..written]));
        }
        Ok(written)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()?;
        let text = std::mem::take(&mut self.pending);
        if let Some(speaker) = &self.speaker {
            if let Err(error) = speaker.speak(&text) {
                self.speaker = None;
                writeln!(self.inner, "\n(Speaking stopped: {error:#})")?;
                self.inner.flush()?;
            }
        }
        Ok(())
    }
}

/// Asks for a spoken answer, shows what was heard and lets the learner
/// accept it with Enter or type something else. Returns `None` when nothing
/// usable was heard; the learner is then asked again as usual.
pub fn hear<L, R, W>(
    say: &Phrases,
    listener: &mut L,
    input: &mut R,
    out: &mut W,
) -> Result<Option<String>>
where
    L: Listen + ?Sized,
    R: BufRead,
    W: Write,
{
    writeln!(out, "{}", say.listening)?;
    out.flush()?;
    let heard = match listener.listen() {
        Ok(heard) => clean_heard(&heard),
        Err(error) => {
            writeln!(
                out,
                "{} {error:#}\n{}",
                say.could_not_listen, say.type_instead
            )?;
            return Ok(None);
        }
    };
    if heard.is_empty() {
        writeln!(out, "{}", say.heard_nothing)?;
        return Ok(None);
    }
    write!(out, "{} {heard}\n{}", say.heard, say.use_or_type)?;
    out.flush()?;
    let mut line = String::new();
    if input.read_line(&mut line)? == 0 {
        return Ok(Some(heard));
    }
    let typed = line.trim();
    Ok(Some(if typed.is_empty() {
        heard
    } else {
        typed.to_owned()
    }))
}

/// Text as it should be said: without the decoration that helps on screen,
/// such as `=====` lines, `---` around headings, bullets, `>` prompts,
/// backticks, Markdown `**bold**` and `#` headings (which AI tutors often
/// write), and the `Tutor:` / `You:` labels of the tutor chat in every
/// interface language.
pub fn speakable(text: &str) -> String {
    let mut lines = Vec::new();
    for line in text.lines() {
        let mut line = line.trim();
        if line.chars().all(|c| c == '=' || c == '-') {
            continue;
        }
        line = line.trim_start_matches("--- ").trim_end_matches(" ---");
        line = line
            .strip_prefix("* ")
            .or_else(|| line.strip_prefix("- "))
            .unwrap_or(line);
        line = line.strip_suffix('>').unwrap_or(line).trim_end();
        for phrases in phrases::ALL {
            for label in [phrases.tutor, phrases.you] {
                if let Some(rest) = line.strip_prefix(label).and_then(|r| r.strip_prefix(':')) {
                    line = rest.trim_start();
                }
            }
        }
        let line = line.trim_start_matches('#').replace("**", "");
        let line: String = line.chars().filter(|c| !"`[]".contains(*c)).collect();
        let line = line.trim().to_owned();
        if !line.is_empty() {
            lines.push(line);
        }
    }
    lines.join("\n")
}

/// The words a listen command printed, without timestamps or notes such as
/// `[BLANK_AUDIO]`, extra space, or a final full stop (speech-to-text adds
/// one after most answers, and `2.` should count as `2`). Question marks stay.
pub fn clean_heard(text: &str) -> String {
    let mut words = String::new();
    let mut depth = 0usize;
    for c in text.chars() {
        match c {
            '[' => depth += 1,
            ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 => words.push(c),
            _ => {}
        }
    }
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    words.trim_end_matches(['.', '。']).trim().to_owned()
}

/// A speak command for this computer, if a known speech program is
/// installed: `espeak-ng` or `espeak` (Linux and others), `say` (macOS), or
/// Windows' built-in voice through PowerShell.
pub fn detect_speak_command() -> Option<String> {
    let path = std::env::var_os("PATH")?;
    let found = |name: &str| {
        std::env::split_paths(&path)
            .any(|dir| is_program(&dir.join(name)) || is_program(&dir.join(format!("{name}.exe"))))
    };
    if found("espeak-ng") {
        return Some("espeak-ng --stdin -v \"$YAROO_LANGUAGE\"".to_owned());
    }
    if found("espeak") {
        return Some("espeak --stdin -v \"$YAROO_LANGUAGE\"".to_owned());
    }
    if cfg!(target_os = "macos") && found("say") {
        return Some("say -f -".to_owned());
    }
    if cfg!(windows) && found("powershell") {
        return Some(
            "powershell -NoProfile -Command \"Add-Type -AssemblyName System.Speech; (New-Object System.Speech.Synthesis.SpeechSynthesizer).Speak([Console]::In.ReadToEnd())\"".to_owned(),
        );
    }
    None
}

fn is_program(path: &Path) -> bool {
    path.is_file()
}

/// Runs a command line with the system shell.
fn shell(command: &str) -> Command {
    if cfg!(windows) {
        let mut shell = Command::new("cmd");
        shell.args(["/C", command]);
        shell
    } else {
        let mut shell = Command::new("sh");
        shell.args(["-c", command]);
        shell
    }
}

fn first_line(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let line = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    if line.is_empty() {
        "it ended with an error".to_owned()
    } else {
        line.trim().to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speaks_words_not_decoration() {
        let screen = "\nEquivalent fractions\n====================\nGoal: Find **equal** fractions.\n--- Practice ---\n  * Multiply top and bottom.\nfraction like 3/4 > ";
        assert_eq!(
            speakable(screen),
            "Equivalent fractions\nGoal: Find equal fractions.\nPractice\nMultiply top and bottom.\nfraction like 3/4"
        );
        assert_eq!(
            speakable("(Type `skip` to skip.)\n[Press Enter to continue] "),
            "(Type skip to skip.)\nPress Enter to continue"
        );
        assert_eq!(speakable("\nTutor: Hello!\n\nYou: "), "Hello!");
        assert_eq!(speakable("-3 is negative"), "-3 is negative");
    }

    #[test]
    fn cleans_what_was_heard() {
        assert_eq!(clean_heard(" [BLANK_AUDIO]\n"), "");
        assert_eq!(
            clean_heard("[00:00:00.000 --> 00:00:02.000]   Three quarters.\n"),
            "Three quarters"
        );
        assert_eq!(clean_heard("  2. "), "2");
        assert_eq!(clean_heard("Why is that?"), "Why is that?");
    }

    #[cfg(unix)]
    #[test]
    fn runs_the_commands_with_the_language() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("said.txt");
        let speaker = Speaker::new(
            format!(
                "{{ echo \"$YAROO_LANGUAGE\"; cat; }} > '{}'",
                file.display()
            ),
            "sv",
        );
        speaker.speak("--- Intro ---\nHej!").unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "sv\nIntro\nHej!");

        let mut listener = Listener::new("echo \" [BLANK_AUDIO] 3/4.\"", "en");
        assert_eq!(listener.listen().unwrap(), "3/4");

        let failing = Speaker::new("echo broken >&2; exit 3", "en");
        let error = failing.speak("hello").unwrap_err().to_string();
        assert!(error.contains("broken"), "{error}");
    }

    #[cfg(unix)]
    #[test]
    fn narrator_speaks_at_each_flush_and_stops_after_a_failure() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("said.txt");
        let speaker = Speaker::new(format!("cat >> '{}'", file.display()), "en");
        let mut narrator = Narrator::new(Vec::new(), Some(speaker));
        write!(narrator, "Hello\nQ: 1 + 1? > ").unwrap();
        narrator.flush().unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "Hello\nQ: 1 + 1?");

        let mut narrator = Narrator::new(Vec::new(), Some(Speaker::new("exit 1", "en")));
        write!(narrator, "one").unwrap();
        narrator.flush().unwrap();
        write!(narrator, "two").unwrap();
        narrator.flush().unwrap();
        let screen = String::from_utf8(narrator.inner).unwrap();
        assert_eq!(screen.matches("Speaking stopped").count(), 1, "{screen}");
        assert!(screen.ends_with("two"));
    }
}

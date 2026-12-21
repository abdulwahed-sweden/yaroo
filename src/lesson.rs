//! An interactive lesson in the terminal.
//!
//! The runner reads answers from any [`BufRead`] and writes to any [`Write`],
//! so it is the same code in the terminal and in tests.

use std::io::{BufRead, Write};

use anyhow::{Result, bail};

use crate::answer::{AnswerKey, Checked, Verdict, fraction_misconception};
use crate::phrases::Phrases;
use crate::progress::AnswerRecord;
use crate::unit::{Item, Question, StageKind, Unit};
use crate::voice::{self, Listen, NoListening};

/// How many unreadable answers in a row are allowed before moving on.
const MAX_UNREADABLE: usize = 3;

/// Runs a whole unit and returns the answers to assessment questions.
pub fn run<R: BufRead, W: Write>(
    unit: &Unit,
    input: &mut R,
    out: &mut W,
) -> Result<Vec<AnswerRecord>> {
    run_with_listener(unit, input, out, &mut NoListening)
}

/// Like [`run`], but the learner may also answer by speaking: an empty
/// answer starts the listener, and what was heard is confirmed before use.
pub fn run_with_listener<R: BufRead, W: Write>(
    unit: &Unit,
    input: &mut R,
    out: &mut W,
    listener: &mut dyn Listen,
) -> Result<Vec<AnswerRecord>> {
    let say = Phrases::for_language(&unit.language);
    writeln!(out, "\n{}", unit.title)?;
    writeln!(out, "{}", "=".repeat(unit.title.chars().count()))?;
    writeln!(out, "{}: {}", say.goal, plain(&unit.objective))?;
    writeln!(out, "{}", say.you_will_show)?;
    for criterion in &unit.success_criteria {
        writeln!(out, "  - {}", plain(&criterion.statement))?;
    }
    writeln!(out, "{}", say.skip_tip)?;
    if listener.available() {
        writeln!(out, "{}", say.speak_tip)?;
    }

    let mut evidence = Vec::new();
    for stage in &unit.stages {
        writeln!(out, "\n--- {} ---\n", say.stage(stage.kind))?;
        if stage.kind == StageKind::Assessment {
            writeln!(out, "{}\n", say.assessment_intro)?;
        }
        let mut asked = false;
        for item in &stage.items {
            match item {
                Item::Text { body } => writeln!(out, "{}\n", plain(body))?,
                Item::KeyPoint { body } => writeln!(out, "  * {}", plain(body))?,
                Item::Figure { description, .. } => {
                    writeln!(out, "[{}] {}\n", say.figure, plain(description))?
                }
                Item::Example {
                    problem,
                    steps,
                    answer,
                } => {
                    writeln!(out, "{}: {}", say.problem, plain(problem))?;
                    for (n, step) in steps.iter().enumerate() {
                        writeln!(out, "  {}. {}", n + 1, plain(step))?;
                    }
                    writeln!(out, "{}: {}\n", say.answer, plain(answer))?;
                }
                Item::Question(question) => {
                    asked = true;
                    if stage.kind == StageKind::Assessment {
                        evidence.push(assess(unit, say, question, input, out, listener)?);
                    } else {
                        practise(unit, say, question, input, out, listener)?;
                    }
                }
            }
        }
        let is_last = std::ptr::eq(stage, unit.stages.last().unwrap_or(stage));
        if !asked && !is_last {
            write!(out, "{}", say.press_enter)?;
            out.flush()?;
            read_line(input)?;
        }
    }
    writeln!(out)?;
    out.flush()?;
    Ok(evidence)
}

/// A practice question: several tries, with hints after wrong answers.
fn practise<R: BufRead, W: Write>(
    unit: &Unit,
    say: &Phrases,
    question: &Question,
    input: &mut R,
    out: &mut W,
    listener: &mut dyn Listen,
) -> Result<()> {
    show_question(say, question, out)?;
    let tries = (question.hints.len() + 1).max(2);
    for attempt in 0..tries {
        let Some((_, checked)) = ask(say, question, input, out, listener)? else {
            writeln!(
                out,
                "{} {} {}\n",
                say.skipped,
                say.the_answer_is,
                question.answer.describe_in(say)
            )?;
            return Ok(());
        };
        match checked.verdict {
            Verdict::Correct => {
                writeln!(
                    out,
                    "{}\n",
                    with_feedback(say.correct, &question.feedback.correct)
                )?;
                return Ok(());
            }
            Verdict::NeedsReview => {
                writeln!(out, "{}", say.compare)?;
                if let AnswerKey::Open { rubric } = &question.answer {
                    for point in rubric {
                        writeln!(out, "  - {}", plain(point))?;
                    }
                }
                writeln!(out)?;
                return Ok(());
            }
            Verdict::Incorrect | Verdict::Unreadable => {
                writeln!(
                    out,
                    "{}",
                    with_feedback(say.not_quite, &question.feedback.incorrect)
                )?;
                explain_mistake(unit, say, question, &checked, out)?;
                if attempt + 1 < tries {
                    if let Some(hint) = question.hints.get(attempt) {
                        writeln!(out, "{}: {}", say.hint, plain(hint))?;
                    }
                    writeln!(out, "{}", say.try_again)?;
                } else {
                    writeln!(
                        out,
                        "{} {}\n",
                        say.the_answer_is,
                        question.answer.describe_in(say)
                    )?;
                }
            }
        }
    }
    Ok(())
}

/// An assessment question: one try, no hints, feedback afterwards.
fn assess<R: BufRead, W: Write>(
    unit: &Unit,
    say: &Phrases,
    question: &Question,
    input: &mut R,
    out: &mut W,
    listener: &mut dyn Listen,
) -> Result<AnswerRecord> {
    show_question(say, question, out)?;
    let (answer, checked) = match ask(say, question, input, out, listener)? {
        Some(result) => result,
        None => (
            String::new(),
            Checked {
                verdict: Verdict::Incorrect,
                diagnosis: None,
            },
        ),
    };
    match checked.verdict {
        Verdict::Correct => writeln!(
            out,
            "{}\n",
            with_feedback(say.correct, &question.feedback.correct)
        )?,
        Verdict::NeedsReview => writeln!(out, "{}\n", say.saved_for_review)?,
        Verdict::Incorrect | Verdict::Unreadable => {
            writeln!(
                out,
                "{}",
                with_feedback(say.not_this_time, &question.feedback.incorrect)
            )?;
            explain_mistake(unit, say, question, &checked, out)?;
            writeln!(
                out,
                "{} {}\n",
                say.the_answer_is,
                question.answer.describe_in(say)
            )?;
        }
    }
    Ok(AnswerRecord {
        prompt: question.prompt.clone(),
        answer,
        verdict: match checked.verdict {
            Verdict::Unreadable => Verdict::Incorrect,
            other => other,
        },
        diagnosis: checked.diagnosis.map(str::to_owned),
        criteria: question.criteria.clone(),
        review: None,
    })
}

fn show_question<W: Write>(say: &Phrases, question: &Question, out: &mut W) -> Result<()> {
    writeln!(out, "{}: {}", say.question, plain(&question.prompt))?;
    if let AnswerKey::Choice { options, .. } = &question.answer {
        for (n, option) in options.iter().enumerate() {
            writeln!(out, "   {}. {}", n + 1, plain(option))?;
        }
    }
    Ok(())
}

/// Reads one answer. Returns `None` when the learner types `skip` (or the
/// skip word of the lesson's language). Unreadable answers are asked again,
/// up to [`MAX_UNREADABLE`] times.
fn ask<R: BufRead, W: Write>(
    say: &Phrases,
    question: &Question,
    input: &mut R,
    out: &mut W,
    listener: &mut dyn Listen,
) -> Result<Option<(String, Checked)>> {
    let mut unreadable = 0;
    loop {
        write!(out, "{} > ", question.answer.how_to_answer_in(say))?;
        out.flush()?;
        let Some(line) = read_line(input)? else {
            bail!("the input ended before the lesson was finished; nothing was saved");
        };
        let mut answer = line.trim().to_owned();
        if answer.is_empty() && listener.available() {
            match voice::hear(say, listener, input, out)? {
                Some(heard) => answer = heard,
                None => continue,
            }
        }
        if say.is_skip(&answer) {
            return Ok(None);
        }
        let checked = question.answer.check(&answer);
        if checked.verdict == Verdict::Unreadable {
            unreadable += 1;
            if unreadable < MAX_UNREADABLE {
                writeln!(
                    out,
                    "{} {}.",
                    say.unreadable,
                    question.answer.how_to_answer_in(say)
                )?;
                continue;
            }
        }
        return Ok(Some((answer, checked)));
    }
}

fn explain_mistake<W: Write>(
    unit: &Unit,
    say: &Phrases,
    question: &Question,
    checked: &Checked,
    out: &mut W,
) -> Result<()> {
    if let Some(id) = checked.diagnosis {
        match unit.misconception(id) {
            Some(m) => writeln!(out, "{} {}", say.watch_out, plain(&m.correction))?,
            None => {
                if let Some(text) = fraction_misconception::explain_in(id, say) {
                    writeln!(out, "{} {text}", say.watch_out)?;
                }
            }
        }
    }
    for id in &question.misconceptions {
        if checked.diagnosis == Some(id.as_str()) {
            continue;
        }
        if let Some(m) = unit.misconception(id) {
            writeln!(out, "{} {}", say.remember, plain(&m.correction))?;
        }
    }
    Ok(())
}

/// Reads a line; `None` at the end of input.
fn read_line<R: BufRead>(input: &mut R) -> Result<Option<String>> {
    let mut line = String::new();
    Ok((input.read_line(&mut line)? > 0).then_some(line))
}

/// A short verdict followed by the unit's own feedback, if any.
fn with_feedback(verdict: &str, feedback: &Option<String>) -> String {
    match feedback {
        Some(text) => format!("{verdict} {}", plain(text)),
        None => verdict.to_owned(),
    }
}

/// Removes the `**bold**` markers for plain-text output.
pub fn plain(text: &str) -> String {
    text.replace("**", "")
}

/// The whole unit as plain text, with the expected answers, for teachers and
/// authors. Nothing is asked.
pub fn outline(unit: &Unit) -> String {
    let mut text = String::new();
    let mut line = |s: String| {
        text.push_str(&s);
        text.push('\n');
    };
    line(format!("{} ({})", unit.title, unit.id));
    line(format!(
        "Subject: {}   Language: {}",
        unit.subject, unit.language
    ));
    if let Some(level) = &unit.level {
        line(format!("Level: {level}"));
    }
    line(format!("Goal: {}", plain(&unit.objective)));
    for c in &unit.success_criteria {
        line(format!("  [{}] {}", c.id, plain(&c.statement)));
    }
    if !unit.prerequisites.is_empty() {
        line(format!("Builds on: {}", unit.prerequisites.join(", ")));
    }
    for stage in &unit.stages {
        line(format!("\n--- {} ---", stage.kind.label()));
        for item in &stage.items {
            match item {
                Item::Text { body } => line(plain(body)),
                Item::KeyPoint { body } => line(format!("  * {}", plain(body))),
                Item::Figure { description, .. } => {
                    line(format!("[Picture] {}", plain(description)))
                }
                Item::Example {
                    problem,
                    steps,
                    answer,
                } => {
                    line(format!("Problem: {}", plain(problem)));
                    for (n, step) in steps.iter().enumerate() {
                        line(format!("  {}. {}", n + 1, plain(step)));
                    }
                    line(format!("Answer: {}", plain(answer)));
                }
                Item::Question(q) => {
                    line(format!("Q: {}", plain(&q.prompt)));
                    if let AnswerKey::Choice { options, .. } = &q.answer {
                        for (n, option) in options.iter().enumerate() {
                            line(format!("   {}. {}", n + 1, plain(option)));
                        }
                    }
                    line(format!("   -> {}", q.answer.describe()));
                }
            }
        }
    }
    text
}

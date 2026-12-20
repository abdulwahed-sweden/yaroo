//! The review queue: a teacher reads each open answer next to the unit's
//! rubric and marks it correct or incorrect, with an optional note.
//!
//! Like the lesson runner, it reads from any [`BufRead`] and writes to any
//! [`Write`], so tests drive it with a string.

use std::io::{BufRead, Write};

use anyhow::Result;

use crate::answer::{AnswerKey, Verdict};
use crate::lesson::plain;
use crate::store::{PendingReview, Store};
use crate::unit::{Item, Library, StageKind};

/// What happened in one review run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Summary {
    pub reviewed: usize,
    pub skipped: usize,
}

/// Goes through `items` one by one. The teacher types `c` (correct),
/// `i` (incorrect), `s` (skip) or `q` (quit).
pub fn run<R: BufRead, W: Write>(
    store: &Store,
    library: &Library,
    items: &[PendingReview],
    input: &mut R,
    out: &mut W,
) -> Result<Summary> {
    let mut summary = Summary::default();
    for (n, item) in items.iter().enumerate() {
        let answer = item.answer();
        let learner = store
            .learner(&item.session.learner)
            .map_or_else(|_| item.session.learner.clone(), |l| l.display_name);
        let unit_title = library
            .get(&item.session.unit)
            .map_or(item.session.unit.as_str(), |u| u.title.as_str());

        writeln!(
            out,
            "\n[{}/{}] {learner} · {unit_title}",
            n + 1,
            items.len()
        )?;
        writeln!(
            out,
            "Answered: {}",
            item.session.finished_at.get(..10).unwrap_or_default()
        )?;
        writeln!(out, "Question: {}", plain(&answer.prompt))?;
        writeln!(
            out,
            "Answer:   {}",
            if answer.answer.is_empty() {
                "(empty)"
            } else {
                &answer.answer
            }
        )?;
        let rubric = rubric_for(library, &item.session.unit, &answer.prompt);
        if !rubric.is_empty() {
            writeln!(out, "A good answer:")?;
            for point in &rubric {
                writeln!(out, "  - {}", plain(point))?;
            }
        }

        let verdict = loop {
            write!(out, "Correct, incorrect, skip or quit? [c/i/s/q] > ")?;
            out.flush()?;
            let Some(line) = read_line(input)? else {
                return Ok(summary);
            };
            match line.trim().to_lowercase().as_str() {
                "c" | "correct" => break Some(Verdict::Correct),
                "i" | "incorrect" => break Some(Verdict::Incorrect),
                "s" | "skip" | "" => break None,
                "q" | "quit" => return Ok(summary),
                _ => writeln!(out, "Please type c, i, s or q.")?,
            }
        };
        let Some(verdict) = verdict else {
            summary.skipped += 1;
            continue;
        };
        write!(out, "Note for the record (optional, Enter to skip) > ")?;
        out.flush()?;
        let note = read_line(input)?.unwrap_or_default();
        let outcome = store.apply_review(item, verdict, &note)?;
        summary.reviewed += 1;
        if outcome.progress_updated {
            writeln!(
                out,
                "Saved. {learner} is now \"{}\" in this unit.",
                outcome.session_state
            )?;
        } else {
            writeln!(
                out,
                "Saved. The learner's current state was not changed (a newer session or a teacher decision counts)."
            )?;
        }
    }
    Ok(summary)
}

/// The rubric of the open assessment question with this prompt, if the unit
/// is still in the library.
fn rubric_for(library: &Library, unit: &str, prompt: &str) -> Vec<String> {
    library
        .get(unit)
        .into_iter()
        .flat_map(|u| u.stages.iter())
        .filter(|s| s.kind == StageKind::Assessment)
        .flat_map(|s| s.items.iter())
        .find_map(|item| match item {
            Item::Question(q) if q.prompt == prompt => match &q.answer {
                AnswerKey::Open { rubric } => Some(rubric.clone()),
                _ => None,
            },
            _ => None,
        })
        .unwrap_or_default()
}

fn read_line<R: BufRead>(input: &mut R) -> Result<Option<String>> {
    let mut line = String::new();
    Ok((input.read_line(&mut line)? > 0).then_some(line))
}

//! Progress reports for teachers and parents, as Markdown (to read, print or
//! paste) or CSV (to open in a spreadsheet).

use std::collections::BTreeMap;
use std::fmt::Write;

use crate::progress::{Learner, Progress, Source, State};
use crate::unit::Library;

/// Everything a report needs to know about one learner.
#[derive(Debug, Clone)]
pub struct LearnerReport {
    pub learner: Learner,
    pub progress: Progress,
    /// Open answers waiting for review, by unit id.
    pub waiting: BTreeMap<String, usize>,
}

/// The file format of a report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Markdown,
    Csv,
}

impl Format {
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_lowercase().as_str() {
            "md" | "markdown" => Some(Self::Markdown),
            "csv" => Some(Self::Csv),
            _ => None,
        }
    }

    /// Guesses the format from a file name: `.csv` is CSV, anything else Markdown.
    pub fn from_file_name(name: &str) -> Self {
        if name.to_lowercase().ends_with(".csv") {
            Self::Csv
        } else {
            Self::Markdown
        }
    }
}

/// Builds a report. `title` names who it is about, for example a group.
pub fn build(
    title: &str,
    generated_at: &str,
    library: &Library,
    learners: &[LearnerReport],
    format: Format,
) -> String {
    let mut text = String::new();
    // Writing to a String cannot fail.
    let _ = match format {
        Format::Markdown => markdown(title, generated_at, library, learners, &mut text),
        Format::Csv => csv(library, learners, &mut text),
    };
    text
}

/// A short cell label, so the table stays narrow.
fn short(state: State) -> &'static str {
    match state {
        State::NotStarted => "·",
        State::Learning => "Learning",
        State::NeedsPractice => "Practice",
        State::Understood => "Understood",
        State::ReviewLater => "Review",
    }
}

fn markdown(
    title: &str,
    generated_at: &str,
    library: &Library,
    learners: &[LearnerReport],
    md: &mut String,
) -> std::fmt::Result {
    writeln!(md, "# Progress report: {title}\n")?;
    writeln!(
        md,
        "{} learner(s) · {} unit(s) · made {}\n",
        learners.len(),
        library.units.len(),
        generated_at.get(..10).unwrap_or(generated_at)
    )?;
    if learners.is_empty() || library.units.is_empty() {
        writeln!(md, "Nothing to report yet.")?;
        return Ok(());
    }

    // Learners × units.
    writeln!(md, "## Overview\n")?;
    write!(md, "| Learner |")?;
    for n in 1..=library.units.len() {
        write!(md, " {n} |")?;
    }
    writeln!(md)?;
    writeln!(md, "| :-- |{}", " :-: |".repeat(library.units.len()))?;
    for row in learners {
        write!(md, "| {} |", cell(&row.learner.display_name))?;
        for unit in &library.units {
            let mark = if row.waiting.get(&unit.id).copied().unwrap_or(0) > 0 {
                " ✎"
            } else {
                ""
            };
            write!(md, " {}{mark} |", short(row.progress.state(&unit.id)))?;
        }
        writeln!(md)?;
    }
    writeln!(md, "\nUnits:\n")?;
    for (n, unit) in library.units.iter().enumerate() {
        writeln!(md, "{}. `{}` — {}", n + 1, unit.id, cell(&unit.title))?;
    }
    writeln!(
        md,
        "\n`·` not started · `Practice` needs practice · `Review` review later · `✎` open answer waiting for review\n"
    )?;

    // Per unit.
    writeln!(md, "## By unit\n")?;
    writeln!(
        md,
        "| Unit | Understood | Needs practice | Learning | Review later | Not started |"
    )?;
    writeln!(md, "| :-- | --: | --: | --: | --: | --: |")?;
    for unit in &library.units {
        let count = |state: State| {
            learners
                .iter()
                .filter(|r| r.progress.state(&unit.id) == state)
                .count()
        };
        writeln!(
            md,
            "| `{}` | {} | {} | {} | {} | {} |",
            unit.id,
            count(State::Understood),
            count(State::NeedsPractice),
            count(State::Learning),
            count(State::ReviewLater),
            count(State::NotStarted)
        )?;
    }

    // Open answers.
    let waiting: Vec<(&str, usize)> = learners
        .iter()
        .map(|r| (r.learner.display_name.as_str(), r.waiting.values().sum()))
        .filter(|(_, n)| *n > 0)
        .collect();
    writeln!(md, "\n## Waiting for review\n")?;
    if waiting.is_empty() {
        writeln!(md, "No open answers are waiting.")?;
    } else {
        for (name, n) in waiting {
            writeln!(md, "- {}: {n} open answer(s)", cell(name))?;
        }
        writeln!(md, "\nRun `yaroo review` to read and judge them.")?;
    }

    // Teacher notes.
    let notes: Vec<String> = learners
        .iter()
        .flat_map(|r| {
            r.progress.units.iter().filter_map(move |(unit, p)| {
                let note = p.note.as_deref()?;
                (p.source == Source::Teacher).then(|| {
                    format!(
                        "- {} · `{unit}` → {}: {}",
                        cell(&r.learner.display_name),
                        p.state.label(),
                        cell(note)
                    )
                })
            })
        })
        .collect();
    if !notes.is_empty() {
        writeln!(md, "\n## Teacher notes\n")?;
        for note in notes {
            writeln!(md, "{note}")?;
        }
    }
    Ok(())
}

/// Keeps a value from breaking a Markdown table.
fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

fn csv(library: &Library, learners: &[LearnerReport], out: &mut String) -> std::fmt::Result {
    writeln!(
        out,
        "learner_id,learner_name,unit_id,unit_title,state,source,updated_at,sessions,waiting_for_review,note"
    )?;
    for row in learners {
        for unit in &library.units {
            let entry = row.progress.units.get(&unit.id);
            let source = entry.map_or("", |p| match p.source {
                Source::Session => "session",
                Source::Teacher => "teacher",
            });
            let fields = [
                row.learner.id.clone(),
                row.learner.display_name.clone(),
                unit.id.clone(),
                unit.title.clone(),
                row.progress.state(&unit.id).name().to_owned(),
                source.to_owned(),
                entry.map(|p| p.updated_at.clone()).unwrap_or_default(),
                entry.map_or(0, |p| p.sessions).to_string(),
                row.waiting.get(&unit.id).copied().unwrap_or(0).to_string(),
                entry.and_then(|p| p.note.clone()).unwrap_or_default(),
            ];
            let line: Vec<String> = fields.iter().map(|f| csv_field(f)).collect();
            writeln!(out, "{}", line.join(","))?;
        }
    }
    Ok(())
}

/// Quotes a CSV field when needed (RFC 4180).
fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_fields_are_quoted() {
        assert_eq!(csv_field("plain"), "plain");
        assert_eq!(csv_field("a, b"), "\"a, b\"");
        assert_eq!(csv_field("say \"hi\""), "\"say \"\"hi\"\"\"");
    }

    #[test]
    fn formats_parse() {
        assert_eq!(Format::parse("CSV"), Some(Format::Csv));
        assert_eq!(Format::parse("md"), Some(Format::Markdown));
        assert_eq!(Format::parse("pdf"), None);
        assert_eq!(Format::from_file_name("class.CSV"), Format::Csv);
        assert_eq!(Format::from_file_name("class.md"), Format::Markdown);
    }
}

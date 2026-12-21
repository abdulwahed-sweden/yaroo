//! Lesson packs: a Markdown prompt that lets any AI assistant teach one unit.
//!
//! The pack tells the assistant what to teach, how to teach it, and how to
//! report back. The report is the assistant's account of the lesson, not
//! evidence: progress still changes only through `yaroo learn` or a teacher.

use std::fmt::Write;

use crate::lesson::plain;
use crate::unit::{Item, StageKind, Unit};

/// Builds the lesson pack for one unit.
pub fn build(unit: &Unit) -> String {
    let mut md = String::new();
    // Writing to a String cannot fail.
    let _ = write_pack(unit, &mut md);
    md
}

fn write_pack(unit: &Unit, md: &mut String) -> std::fmt::Result {
    writeln!(md, "# Lesson pack: {}\n", unit.title)?;
    writeln!(
        md,
        "You are a patient, encouraging tutor. Teach ONE learner the lesson below.\n"
    )?;
    writeln!(md, "## How to teach\n")?;
    for rule in [
        format!("Speak in the language of the lesson (`{}`), simply and briefly.", unit.language),
        "Teach in the order of the stages. Ask one question at a time and wait for the answer.".to_owned(),
        "In practice, give hints before answers. Never give the answer to an assessment question before the learner has tried.".to_owned(),
        "Watch for the common misconceptions listed below and correct them gently.".to_owned(),
        "Stay inside this lesson. Do not invent new facts or new goals.".to_owned(),
        "Do not give grades, points or percentages.".to_owned(),
    ] {
        writeln!(md, "- {rule}")?;
    }

    writeln!(md, "\n## Lesson\n")?;
    writeln!(md, "- **Unit:** `{}`", unit.id)?;
    writeln!(md, "- **Subject:** {}", unit.subject)?;
    if let Some(level) = &unit.level {
        writeln!(md, "- **Level:** {level}")?;
    }
    if let Some(minutes) = unit.estimated_minutes {
        writeln!(md, "- **Time:** about {minutes} minutes")?;
    }
    writeln!(md, "- **Objective:** {}", plain(&unit.objective))?;
    writeln!(md, "\n**Success criteria** (what the learner must show):\n")?;
    for c in &unit.success_criteria {
        writeln!(md, "- `{}` {}", c.id, plain(&c.statement))?;
    }
    if !unit.curriculum_refs.is_empty() {
        writeln!(md, "\n**Curriculum:**\n")?;
        for r in &unit.curriculum_refs {
            writeln!(md, "- {} `{}`: \"{}\"", r.source, r.code, plain(&r.text))?;
        }
    }
    if !unit.misconceptions.is_empty() {
        writeln!(md, "\n**Common misconceptions:**\n")?;
        for m in &unit.misconceptions {
            writeln!(
                md,
                "- Belief: {} → Correction: {}",
                plain(&m.belief),
                plain(&m.correction)
            )?;
        }
    }

    for stage in &unit.stages {
        writeln!(md, "\n### {}\n", stage.kind.label())?;
        for item in &stage.items {
            match item {
                Item::Text { body } => writeln!(md, "{}\n", plain(body))?,
                Item::KeyPoint { body } => writeln!(md, "- {}", plain(body))?,
                Item::Figure { description, .. } => {
                    writeln!(md, "*Picture:* {}\n", plain(description))?
                }
                Item::Example {
                    problem,
                    steps,
                    answer,
                } => {
                    writeln!(md, "Worked example: {}", plain(problem))?;
                    for (n, step) in steps.iter().enumerate() {
                        writeln!(md, "{}. {}", n + 1, plain(step))?;
                    }
                    writeln!(md, "Answer: {}\n", plain(answer))?;
                }
                Item::Question(q) => {
                    let tag = if stage.kind == StageKind::Assessment {
                        "Assessment question"
                    } else {
                        "Practice question"
                    };
                    writeln!(md, "**{tag}:** {}", plain(&q.prompt))?;
                    if let crate::answer::AnswerKey::Choice { options, .. } = &q.answer {
                        for (n, option) in options.iter().enumerate() {
                            writeln!(md, "  {}. {}", n + 1, plain(option))?;
                        }
                    }
                    writeln!(
                        md,
                        "- *For the tutor only — expected answer:* {}",
                        q.answer.describe()
                    )?;
                    if !q.hints.is_empty() {
                        writeln!(
                            md,
                            "- *Hints:* {}",
                            q.hints
                                .iter()
                                .map(|h| plain(h))
                                .collect::<Vec<_>>()
                                .join(" | ")
                        )?;
                    }
                    if !q.criteria.is_empty() {
                        writeln!(md, "- *Checks:* {}", q.criteria.join(", "))?;
                    }
                    writeln!(md)?;
                }
            }
        }
    }

    writeln!(md, "\n## When the lesson ends\n")?;
    writeln!(
        md,
        "Write a short report in exactly this form, so the teacher can read it:\n"
    )?;
    writeln!(md, "```text")?;
    writeln!(md, "YAROO REPORT")?;
    writeln!(md, "unit: {}", unit.id)?;
    for c in &unit.success_criteria {
        writeln!(
            md,
            "{}: shown | partly shown | not shown — <one sentence of evidence>",
            c.id
        )?;
    }
    writeln!(md, "misconceptions seen: <ids or none>")?;
    writeln!(
        md,
        "suggested state: learning | needs_practice | understood"
    )?;
    writeln!(md, "summary: <two sentences>")?;
    writeln!(md, "```")?;
    writeln!(
        md,
        "\nThis report is a suggestion for the teacher. It does not change the learner's progress by itself."
    )?;
    Ok(())
}

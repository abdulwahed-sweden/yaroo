//! Offline export: one self-contained HTML file per unit.
//!
//! The file has no outside links: styles and the small answer checker are
//! inside it. It opens on any phone or computer without internet, and it can
//! be shared by message, USB stick or e-mail. Right-to-left languages get
//! `dir="rtl"` automatically.
//!
//! The page checks answers so the learner gets feedback, but it records
//! nothing: progress is kept only by `yaroo learn` or a teacher.
//!
//! Accessibility: every part has a "Read aloud" button that uses the
//! browser's own speech (offline on most devices; the button stays hidden
//! where there is none), every answer field is named by its question for
//! screen readers, feedback is announced, and keyboard focus is visible.

use std::fmt::Write;

use crate::answer::AnswerKey;
use crate::unit::{Item, Question, StageKind, Unit};

pub(crate) const STYLE: &str = include_str!("export/style.css");
const SCRIPT: &str = include_str!("export/script.js");

/// Builds the HTML page for one unit.
pub fn build(unit: &Unit) -> String {
    build_with_link(unit, None)
}

/// Builds the page with an optional link at the top, for example back to a
/// library index: `(href, label)`.
pub fn build_with_link(unit: &Unit, link: Option<(&str, &str)>) -> String {
    let mut html = String::new();
    // Writing to a String cannot fail.
    let _ = write_page(unit, link, &mut html);
    html
}

fn write_page(unit: &Unit, link: Option<(&str, &str)>, html: &mut String) -> std::fmt::Result {
    let dir = if unit.is_right_to_left() {
        "rtl"
    } else {
        "ltr"
    };
    writeln!(html, "<!DOCTYPE html>")?;
    writeln!(
        html,
        "<html lang=\"{}\" dir=\"{dir}\">",
        attr(&unit.language)
    )?;
    writeln!(html, "<head>\n<meta charset=\"utf-8\">")?;
    writeln!(
        html,
        "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">"
    )?;
    writeln!(
        html,
        "<meta name=\"generator\" content=\"Yaroo {}\">",
        env!("CARGO_PKG_VERSION")
    )?;
    writeln!(html, "<title>{}</title>", text(&unit.title))?;
    writeln!(html, "<style>{STYLE}</style>\n</head>\n<body>\n<main>")?;

    if let Some((href, label)) = link {
        writeln!(
            html,
            "<nav><a href=\"{}\">{}</a></nav>",
            attr(href),
            text(label)
        )?;
    }
    writeln!(html, "<header>")?;
    writeln!(
        html,
        "<p class=\"meta\">{}{}</p>",
        text(&unit.subject),
        unit.level
            .as_deref()
            .map(|l| format!(" · {}", text(l)))
            .unwrap_or_default()
    )?;
    writeln!(
        html,
        "<div class=\"part-head\"><h1>{}</h1>{SPEAK_BUTTON}</div>",
        text(&unit.title)
    )?;
    writeln!(
        html,
        "<p class=\"objective\"><strong>Goal:</strong> {}</p>",
        inline(&unit.objective)
    )?;
    writeln!(html, "<ul class=\"criteria\">")?;
    for c in &unit.success_criteria {
        writeln!(html, "<li>{}</li>", inline(&c.statement))?;
    }
    writeln!(html, "</ul>\n</header>")?;

    let mut number = 0;
    for stage in &unit.stages {
        writeln!(
            html,
            "<section class=\"stage {}\">",
            format!("{:?}", stage.kind).to_lowercase()
        )?;
        writeln!(
            html,
            "<div class=\"part-head\"><h2>{}</h2>{SPEAK_BUTTON}</div>",
            stage.kind.label()
        )?;
        for item in &stage.items {
            match item {
                Item::Text { body } => writeln!(html, "{}", paragraphs(body))?,
                Item::KeyPoint { body } => {
                    writeln!(html, "<p class=\"key-point\">{}</p>", inline(body))?
                }
                Item::Example {
                    problem,
                    steps,
                    answer,
                } => {
                    writeln!(
                        html,
                        "<div class=\"example\"><p><strong>Problem:</strong> {}</p><ol>",
                        inline(problem)
                    )?;
                    for step in steps {
                        writeln!(html, "<li>{}</li>", inline(step))?;
                    }
                    writeln!(
                        html,
                        "</ol><p><strong>Answer:</strong> {}</p></div>",
                        inline(answer)
                    )?;
                }
                Item::Question(q) => {
                    number += 1;
                    write_question(q, unit, stage.kind, number, html)?
                }
            }
        }
        writeln!(html, "</section>")?;
    }

    writeln!(
        html,
        "<footer>{}Made with Yaroo · works offline · nothing you type leaves this page</footer>",
        edition_line(unit)
    )?;
    writeln!(html, "</main>\n<script>{SCRIPT}</script>\n</body>\n</html>")?;
    Ok(())
}

/// Hidden until the script finds speech in the browser.
const SPEAK_BUTTON: &str =
    "<button type=\"button\" class=\"speak\" aria-pressed=\"false\" hidden>Read aloud</button>";

fn write_question(
    q: &Question,
    unit: &Unit,
    stage: StageKind,
    number: usize,
    html: &mut String,
) -> std::fmt::Result {
    let corrections: Vec<String> = q
        .misconceptions
        .iter()
        .filter_map(|id| unit.misconception(id))
        .map(|m| m.correction.replace("**", ""))
        .collect();
    let data = serde_json::json!({
        "answer": q.answer,
        "expected": q.answer.describe(),
        "hints": q.hints,
        "correct": q.feedback.correct,
        "incorrect": q.feedback.incorrect,
        "corrections": corrections,
        "assessment": stage == StageKind::Assessment,
    });
    writeln!(
        html,
        "<form class=\"question\" data-question=\"{}\">",
        attr(&data.to_string())
    )?;
    let id = format!("q{number}");
    writeln!(
        html,
        "<p class=\"prompt\" id=\"{id}\">{}</p>",
        inline(&q.prompt)
    )?;
    match &q.answer {
        AnswerKey::Choice { options, correct } => {
            let (kind, role) = if correct.len() > 1 {
                ("checkbox", "group")
            } else {
                ("radio", "radiogroup")
            };
            writeln!(html, "<div role=\"{role}\" aria-labelledby=\"{id}\">")?;
            for (n, option) in options.iter().enumerate() {
                writeln!(
                    html,
                    "<label class=\"option\"><input type=\"{kind}\" name=\"choice\" value=\"{}\"> {}</label>",
                    n + 1,
                    inline(option)
                )?;
            }
            writeln!(html, "</div>")?;
        }
        AnswerKey::Open { .. } => writeln!(
            html,
            "<textarea name=\"answer\" rows=\"4\" aria-labelledby=\"{id}\"></textarea>"
        )?,
        other => writeln!(
            html,
            "<input name=\"answer\" autocomplete=\"off\" aria-labelledby=\"{id}\" placeholder=\"{}\">",
            attr(other.how_to_answer())
        )?,
    }
    writeln!(
        html,
        "<div class=\"actions\"><button type=\"submit\">Check</button>"
    )?;
    if !q.hints.is_empty() && stage != StageKind::Assessment {
        writeln!(html, "<button type=\"button\" class=\"hint\">Hint</button>")?;
    }
    writeln!(
        html,
        "</div><div class=\"feedback\" aria-live=\"polite\"></div></form>"
    )
}

/// "Version 1.0 · fingerprint 1a2b3c4d5e6f · " for the footer.
fn edition_line(unit: &Unit) -> String {
    let fingerprint = unit.fingerprint();
    let short = fingerprint.get(..12).unwrap_or(&fingerprint);
    match &unit.version {
        Some(v) => format!("Version {} · fingerprint {short}<br>", text(v)),
        None => format!("Fingerprint {short}<br>"),
    }
}

/// Escapes text for HTML content.
pub(crate) fn text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Escapes text for an HTML attribute.
pub(crate) fn attr(value: &str) -> String {
    text(value).replace('"', "&quot;").replace('\'', "&#39;")
}

/// Escapes text and turns `**bold**` into `<strong>`.
pub(crate) fn inline(value: &str) -> String {
    let escaped = text(value);
    let mut out = String::with_capacity(escaped.len());
    for (n, part) in escaped.split("**").enumerate() {
        if n % 2 == 1 {
            out.push_str("<strong>");
            out.push_str(part);
            out.push_str("</strong>");
        } else {
            out.push_str(part);
        }
    }
    // An unmatched `**` would leave a <strong> open: fall back to plain text.
    if escaped.matches("**").count() % 2 == 1 {
        return escaped.replace("**", "");
    }
    out
}

/// Splits text into paragraphs at blank lines.
fn paragraphs(value: &str) -> String {
    value
        .split("\n\n")
        .filter(|p| !p.trim().is_empty())
        .map(|p| format!("<p>{}</p>", inline(p.trim()).replace('\n', "<br>")))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_and_formats() {
        assert_eq!(inline("a <b> **c**"), "a &lt;b&gt; <strong>c</strong>");
        assert_eq!(inline("**open"), "open");
        assert_eq!(attr("\"x\""), "&quot;x&quot;");
        assert_eq!(paragraphs("one\n\ntwo"), "<p>one</p>\n<p>two</p>");
    }
}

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
//! The words around the lesson ("Goal", "Check", "Read aloud", …) follow the
//! unit's language; see [`crate::phrases`].
//!
//! Accessibility: every part has a "Read aloud" button that uses the
//! browser's own speech (offline on most devices; the button stays hidden
//! where there is none), every answer field is named by its question for
//! screen readers, feedback is announced, and keyboard focus is visible.

use std::fmt::Write;

use crate::answer::AnswerKey;
use crate::phrases::{Phrases, fill};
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
    let say = Phrases::for_language(&unit.language);
    let speak = speak_button(say);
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
        text(&say.subject(&unit.subject)),
        unit.level
            .as_deref()
            .map(|l| format!(" · {}", text(l)))
            .unwrap_or_default()
    )?;
    writeln!(
        html,
        "<div class=\"part-head\"><h1>{}</h1>{speak}</div>",
        text(&unit.title)
    )?;
    writeln!(
        html,
        "<p class=\"objective\"><strong>{}:</strong> {}</p>",
        text(say.goal),
        inline(&unit.objective)
    )?;
    writeln!(html, "<ul class=\"criteria\">")?;
    for c in &unit.success_criteria {
        writeln!(html, "<li>{}</li>", inline(&c.statement))?;
    }
    writeln!(html, "</ul>\n</header>")?;
    write_ai_panel(unit, say, html)?;

    let mut number = 0;
    for stage in &unit.stages {
        writeln!(
            html,
            "<section class=\"stage {}\">",
            format!("{:?}", stage.kind).to_lowercase()
        )?;
        writeln!(
            html,
            "<div class=\"part-head\"><h2>{}</h2>{speak}</div>",
            text(say.stage(stage.kind))
        )?;
        for item in &stage.items {
            match item {
                Item::Text { body } => writeln!(html, "{}", paragraphs(body))?,
                Item::Figure {
                    description,
                    drawing,
                } => writeln!(
                    html,
                    "{}",
                    crate::figure::figure_html(description, drawing.as_ref(), &unit.language)
                )?,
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
                        "<div class=\"example\"><p><strong>{}:</strong> {}</p><ol>",
                        text(say.problem),
                        inline(problem)
                    )?;
                    for step in steps {
                        writeln!(html, "<li>{}</li>", inline(step))?;
                    }
                    writeln!(
                        html,
                        "</ol><p><strong>{}:</strong> {}</p></div>",
                        text(say.answer),
                        inline(answer)
                    )?;
                }
                Item::Question(q) => {
                    number += 1;
                    write_question(q, unit, say, stage.kind, number, html)?
                }
            }
        }
        writeln!(html, "</section>")?;
    }

    writeln!(
        html,
        "<footer>{}{}</footer>",
        edition_line(unit, say),
        text(say.page_footer)
    )?;
    writeln!(
        html,
        "</main>\n<script type=\"application/json\" id=\"yaroo-words\">{}</script>",
        words(say)
    )?;
    writeln!(html, "<script>{SCRIPT}</script>\n</body>\n</html>")?;
    Ok(())
}

/// "Learn with AI": the lesson pack, ready to copy into any AI chat. It is
/// plain text in the page, so it works offline and can always be selected
/// by hand; the copy button appears only where the script runs.
fn write_ai_panel(unit: &Unit, say: &Phrases, html: &mut String) -> std::fmt::Result {
    writeln!(
        html,
        "<details class=\"ai\"><summary>{}</summary>",
        text(say.learn_with_ai)
    )?;
    writeln!(html, "<p>{}</p>", text(say.ai_intro))?;
    writeln!(
        html,
        "<div class=\"actions\"><button type=\"button\" class=\"copy\" hidden>{}</button></div>",
        text(say.copy_lesson)
    )?;
    writeln!(
        html,
        "<p class=\"copy-status\" aria-live=\"polite\">{}</p>",
        text(say.copy_by_hand)
    )?;
    writeln!(
        html,
        "<textarea class=\"pack\" rows=\"6\" readonly aria-label=\"{}\">{}</textarea>",
        attr(say.learn_with_ai),
        text(&crate::pack::build(unit))
    )?;
    writeln!(
        html,
        "<p class=\"note\">{}</p></details>",
        text(say.ai_privacy)
    )
}

/// Hidden until the script finds speech in the browser.
fn speak_button(say: &Phrases) -> String {
    format!(
        "<button type=\"button\" class=\"speak\" aria-pressed=\"false\" hidden>{}</button>",
        text(say.read_aloud)
    )
}

/// The words the page's script shows, as JSON that is safe inside a
/// `<script>` element.
fn words(say: &Phrases) -> String {
    serde_json::json!({
        "readAloud": say.read_aloud,
        "stop": say.stop,
        "over": say.over,
        "minus": say.minus,
        "negative": say.negative,
        "hint": say.hint,
        "pleaseAnswer": say.please_answer,
        "compare": say.compare,
        "correct": say.correct,
        "notQuite": say.not_quite,
        "remember": say.remember,
        "theAnswerIs": say.the_answer_is,
        "copied": say.copied,
        "copyByHand": say.copy_by_hand,
    })
    .to_string()
    .replace('<', "\\u003c")
}

fn write_question(
    q: &Question,
    unit: &Unit,
    say: &Phrases,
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
        "expected": q.answer.describe_in(say),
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
            attr(other.how_to_answer_in(say))
        )?,
    }
    writeln!(
        html,
        "<div class=\"actions\"><button type=\"submit\">{}</button>",
        text(say.check)
    )?;
    if !q.hints.is_empty() && stage != StageKind::Assessment {
        writeln!(
            html,
            "<button type=\"button\" class=\"hint\">{}</button>",
            text(say.hint)
        )?;
    }
    writeln!(
        html,
        "</div><div class=\"feedback\" aria-live=\"polite\"></div></form>"
    )
}

/// "Version 1.0 · fingerprint 1a2b3c4d5e6f" and a line break, for the footer.
fn edition_line(unit: &Unit, say: &Phrases) -> String {
    let fingerprint = unit.fingerprint();
    let short = fingerprint.get(..12).unwrap_or(&fingerprint);
    let line = match &unit.version {
        Some(v) => fill(say.edition, &[&text(v), &short]),
        None => fill(say.fingerprint, &[&short]),
    };
    format!("{line}<br>")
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

    #[test]
    fn a_lesson_page_carries_its_pack_for_any_ai() {
        let unit: Unit =
            serde_json::from_str(include_str!("../units/math.fractions.compare.sv.json")).unwrap();
        let page = build(&unit);
        assert!(page.contains("<summary>Lär dig med AI</summary>"));
        let start = page.find("<textarea class=\"pack\"").unwrap();
        let pack = &page[start..page[start..].find("</textarea>").unwrap() + start];
        assert!(pack.contains("# Lesson pack: Jämföra bråk"));
        assert!(pack.contains("Judge honestly"));
        assert!(!pack.contains("<b"), "the pack is escaped text");
    }
}

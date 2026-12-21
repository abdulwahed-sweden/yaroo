//! Figures: small pictures inside a lesson, such as a number line, a fraction
//! bar, a chain of steps or an electric circuit.
//!
//! Every figure has a `description` in words. The terminal and the lesson
//! pack show the description; the offline page shows the drawing with the
//! description below it (and to screen readers). A figure without a drawing
//! is a description only, which is always allowed.
//!
//! Drawings are plain data, never pictures from elsewhere, so pages stay one
//! small file that works offline.

use std::fmt::Write;

use serde::{Deserialize, Serialize};

use crate::export::text;

/// A drawing Yaroo can make by itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Drawing {
    /// A number line from `min` to `max` with a tick every `step`. Every
    /// `label_every`-th tick gets its number (default: every tick). `marks`
    /// are dots on the line, with an optional label such as `A`.
    NumberLine {
        min: f64,
        max: f64,
        step: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        label_every: Option<u32>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        marks: Vec<Mark>,
    },
    /// A whole cut into `denominator` equal parts, `numerator` of them
    /// coloured, as a bar (default) or a circle.
    Fraction {
        numerator: u32,
        denominator: u32,
        #[serde(default, skip_serializing_if = "is_bar")]
        shape: Shape,
    },
    /// Steps one after the other; with `cycle`, the last leads back to the
    /// first.
    Steps {
        steps: Vec<String>,
        #[serde(default, skip_serializing_if = "is_false")]
        cycle: bool,
    },
    /// A battery and `lamps` lamps, all in one loop (`series`) or each on
    /// its own branch (`parallel`).
    Circuit { connection: Connection, lamps: u32 },
    /// A rectangle of `columns` × `rows` unit squares, for area.
    Grid { columns: u32, rows: u32 },
}

/// A dot on a number line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mark {
    pub value: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    #[default]
    Bar,
    Circle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Connection {
    Series,
    Parallel,
}

fn is_bar(shape: &Shape) -> bool {
    *shape == Shape::Bar
}

fn is_false(value: &bool) -> bool {
    !*value
}

/// The most ticks a number line may have, so labels stay readable.
const MAX_TICKS: f64 = 40.0;

impl Drawing {
    /// What is wrong with the drawing, if anything.
    pub fn problem(&self) -> Option<String> {
        match self {
            Self::NumberLine {
                min,
                max,
                step,
                label_every,
                marks,
            } => {
                if !(min.is_finite() && max.is_finite() && step.is_finite()) || min >= max {
                    return Some("number line: `min` must be smaller than `max`".to_owned());
                }
                if *step <= 0.0 || (max - min) / step > MAX_TICKS {
                    return Some(format!(
                        "number line: `step` must be positive and give at most {MAX_TICKS} ticks"
                    ));
                }
                if label_every == &Some(0) {
                    return Some("number line: `label_every` must be at least 1".to_owned());
                }
                if let Some(mark) = marks.iter().find(|m| m.value < *min || m.value > *max) {
                    return Some(format!(
                        "number line: the mark at {} is outside {min} to {max}",
                        mark.value
                    ));
                }
                None
            }
            Self::Fraction {
                numerator,
                denominator,
                ..
            } => (!(1..=24).contains(denominator) || numerator > denominator).then(|| {
                "fraction: `denominator` must be 1 to 24 and `numerator` at most the denominator"
                    .to_owned()
            }),
            Self::Steps { steps, .. } => (!(2..=8).contains(&steps.len())
                || steps.iter().any(|s| s.trim().is_empty()))
            .then(|| "steps: give 2 to 8 steps, none empty".to_owned()),
            Self::Circuit { lamps, .. } => {
                (!(1..=4).contains(lamps)).then(|| "circuit: give 1 to 4 lamps".to_owned())
            }
            Self::Grid { columns, rows } => (!(1..=12).contains(columns)
                || !(1..=12).contains(rows))
            .then(|| "grid: `columns` and `rows` must be 1 to 12".to_owned()),
        }
    }

    /// The drawing as HTML (inline SVG, or a list for steps). `language`
    /// decides the decimal sign of numbers.
    pub fn html(&self, language: &str) -> String {
        let mut out = String::new();
        // Writing to a String cannot fail.
        let _ = match self {
            Self::NumberLine {
                min,
                max,
                step,
                label_every,
                marks,
            } => number_line(
                &mut out,
                *min,
                *max,
                *step,
                label_every.unwrap_or(1),
                marks,
                language,
            ),
            Self::Fraction {
                numerator,
                denominator,
                shape,
            } => fraction(&mut out, *numerator, *denominator, *shape),
            Self::Steps { steps, cycle } => steps_list(&mut out, steps, *cycle),
            Self::Circuit { connection, lamps } => circuit(&mut out, *connection, *lamps),
            Self::Grid { columns, rows } => grid(&mut out, *columns, *rows),
        };
        out
    }
}

/// A number for people: no needless decimals, a real minus sign, and a
/// decimal comma in languages that use one.
pub fn format_number(value: f64, language: &str) -> String {
    let rounded = (value * 1e6).round() / 1e6;
    let mut text = format!("{rounded}");
    if text == "-0" {
        text = "0".to_owned();
    }
    let text = text.replace('-', "\u{2212}");
    let primary = language.split(['-', '_']).next().unwrap_or("");
    if matches!(
        primary,
        "sv" | "da" | "nb" | "nn" | "no" | "fi" | "de" | "fr"
    ) {
        text.replace('.', ",")
    } else {
        text
    }
}

fn number_line(
    out: &mut String,
    min: f64,
    max: f64,
    step: f64,
    label_every: u32,
    marks: &[Mark],
    language: &str,
) -> std::fmt::Result {
    let (left, right, y) = (30.0, 570.0, 50.0);
    let x = |v: f64| left + (v - min) / (max - min) * (right - left);
    writeln!(
        out,
        "<svg viewBox=\"0 0 600 95\" aria-hidden=\"true\" class=\"drawing\">"
    )?;
    writeln!(
        out,
        "<line x1=\"{}\" y1=\"{y}\" x2=\"{}\" y2=\"{y}\" class=\"ink\"/>",
        left - 18.0,
        right + 18.0
    )?;
    writeln!(
        out,
        "<path d=\"M{} {} l10 6 l-10 6\" class=\"ink\" fill=\"none\"/>",
        right + 10.0,
        y - 6.0
    )?;
    let ticks = ((max - min) / step + 1e-9).floor() as u32;
    for k in 0..=ticks {
        let v = min + f64::from(k) * step;
        let tx = x(v);
        let labelled = k % label_every == 0 || (v.abs() < step / 2.0);
        let height = if labelled { 9.0 } else { 5.0 };
        writeln!(
            out,
            "<line x1=\"{tx:.1}\" y1=\"{}\" x2=\"{tx:.1}\" y2=\"{}\" class=\"ink\"/>",
            y - height,
            y + height
        )?;
        if labelled {
            writeln!(
                out,
                "<text x=\"{tx:.1}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
                y + 30.0,
                text(&format_number(v, language))
            )?;
        }
    }
    for mark in marks {
        let mx = x(mark.value);
        writeln!(
            out,
            "<circle cx=\"{mx:.1}\" cy=\"{y}\" r=\"6\" class=\"accent\"/>"
        )?;
        let label = mark
            .label
            .clone()
            .unwrap_or_else(|| format_number(mark.value, language));
        writeln!(
            out,
            "<text x=\"{mx:.1}\" y=\"{}\" text-anchor=\"middle\" class=\"accent-text\">{}</text>",
            y - 16.0,
            text(&label)
        )?;
    }
    writeln!(out, "</svg>")
}

fn fraction(out: &mut String, numerator: u32, denominator: u32, shape: Shape) -> std::fmt::Result {
    match shape {
        Shape::Bar => {
            let width = 560.0 / f64::from(denominator);
            writeln!(
                out,
                "<svg viewBox=\"0 0 600 70\" aria-hidden=\"true\" class=\"drawing\">"
            )?;
            for part in 0..denominator {
                let class = if part < numerator {
                    "part filled"
                } else {
                    "part"
                };
                writeln!(
                    out,
                    "<rect x=\"{:.1}\" y=\"10\" width=\"{width:.1}\" height=\"50\" class=\"{class}\"/>",
                    20.0 + f64::from(part) * width
                )?;
            }
        }
        Shape::Circle => {
            writeln!(
                out,
                "<svg viewBox=\"0 0 200 200\" aria-hidden=\"true\" class=\"drawing small\">"
            )?;
            if denominator == 1 {
                let class = if numerator == 1 {
                    "part filled"
                } else {
                    "part"
                };
                writeln!(
                    out,
                    "<circle cx=\"100\" cy=\"100\" r=\"90\" class=\"{class}\"/>"
                )?;
                return writeln!(out, "</svg>");
            }
            for part in 0..denominator {
                let angle = |p: u32| {
                    std::f64::consts::TAU * f64::from(p) / f64::from(denominator)
                        - std::f64::consts::FRAC_PI_2
                };
                let (a, b) = (angle(part), angle(part + 1));
                let class = if part < numerator {
                    "part filled"
                } else {
                    "part"
                };
                writeln!(
                    out,
                    "<path d=\"M100 100 L{:.2} {:.2} A90 90 0 0 1 {:.2} {:.2} Z\" class=\"{class}\"/>",
                    100.0 + 90.0 * a.cos(),
                    100.0 + 90.0 * a.sin(),
                    100.0 + 90.0 * b.cos(),
                    100.0 + 90.0 * b.sin()
                )?;
            }
        }
    }
    writeln!(out, "</svg>")
}

fn steps_list(out: &mut String, steps: &[String], cycle: bool) -> std::fmt::Result {
    let class = if cycle { "steps cycle" } else { "steps" };
    writeln!(out, "<ol class=\"{class}\" aria-hidden=\"true\">")?;
    for step in steps {
        writeln!(out, "<li>{}</li>", text(step))?;
    }
    if cycle {
        if let Some(first) = steps.first() {
            writeln!(out, "<li class=\"again\">↻ {}</li>", text(first))?;
        }
    }
    writeln!(out, "</ol>")
}

/// A lamp: a circle with a cross, centred at (x, y).
fn lamp(out: &mut String, x: f64, y: f64) -> std::fmt::Result {
    writeln!(
        out,
        "<circle cx=\"{x}\" cy=\"{y}\" r=\"14\" class=\"lamp\"/><path d=\"M{} {} l20 20 M{} {} l-20 20\" class=\"ink\"/>",
        x - 10.0,
        y - 10.0,
        x + 10.0,
        y - 10.0
    )
}

/// A battery on the left wire, centred at (x, y): a long and a short line.
fn battery(out: &mut String, x: f64, y: f64) -> std::fmt::Result {
    writeln!(
        out,
        "<rect x=\"{}\" y=\"{}\" width=\"40\" height=\"16\" class=\"gap\"/>",
        x - 20.0,
        y - 8.0
    )?;
    writeln!(
        out,
        "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" class=\"ink thick\"/>",
        x - 18.0,
        y - 6.0,
        x + 18.0,
        y - 6.0
    )?;
    writeln!(
        out,
        "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" class=\"ink thick\"/>",
        x - 9.0,
        y + 6.0,
        x + 9.0,
        y + 6.0
    )
}

fn circuit(out: &mut String, connection: Connection, lamps: u32) -> std::fmt::Result {
    let (left, right, top, bottom) = (40.0, 360.0, 30.0, 190.0);
    writeln!(
        out,
        "<svg viewBox=\"0 0 400 220\" aria-hidden=\"true\" class=\"drawing\">"
    )?;
    match connection {
        Connection::Series => {
            writeln!(
                out,
                "<rect x=\"{left}\" y=\"{top}\" width=\"{}\" height=\"{}\" class=\"wire\"/>",
                right - left,
                bottom - top
            )?;
            for n in 0..lamps {
                let x = left + (right - left) * f64::from(n + 1) / f64::from(lamps + 1);
                writeln!(
                    out,
                    "<rect x=\"{}\" y=\"{}\" width=\"30\" height=\"8\" class=\"gap\"/>",
                    x - 15.0,
                    top - 4.0
                )?;
                lamp(out, x, top)?;
            }
        }
        Connection::Parallel => {
            let first = 140.0;
            let last = right;
            // The loop with the battery, then one branch per lamp.
            writeln!(
                out,
                "<path d=\"M{first} {top} H{left} V{bottom} H{first}\" class=\"wire\"/>"
            )?;
            writeln!(
                out,
                "<path d=\"M{first} {top} H{last} M{first} {bottom} H{last}\" class=\"wire\"/>"
            )?;
            for n in 0..lamps {
                let x = if lamps == 1 {
                    (first + last) / 2.0
                } else {
                    first + (last - first) * f64::from(n) / f64::from(lamps - 1)
                };
                writeln!(
                    out,
                    "<line x1=\"{x}\" y1=\"{top}\" x2=\"{x}\" y2=\"{bottom}\" class=\"wire\"/>"
                )?;
                writeln!(
                    out,
                    "<rect x=\"{}\" y=\"{}\" width=\"8\" height=\"30\" class=\"gap\"/>",
                    x - 4.0,
                    (top + bottom) / 2.0 - 15.0
                )?;
                lamp(out, x, (top + bottom) / 2.0)?;
            }
        }
    }
    battery(out, left, (top + bottom) / 2.0)?;
    writeln!(out, "</svg>")
}

/// A rectangle of unit squares with its side lengths written outside.
fn grid(out: &mut String, columns: u32, rows: u32) -> std::fmt::Result {
    let size = 30.0;
    let (width, height) = (f64::from(columns) * size, f64::from(rows) * size);
    writeln!(
        out,
        "<svg viewBox=\"0 0 {} {}\" aria-hidden=\"true\" class=\"drawing\" style=\"max-width:{:.1}rem\">",
        width + 50.0,
        height + 40.0,
        (width + 50.0) / 16.0
    )?;
    for row in 0..rows {
        for column in 0..columns {
            writeln!(
                out,
                "<rect x=\"{}\" y=\"{}\" width=\"{size}\" height=\"{size}\" class=\"square\"/>",
                10.0 + f64::from(column) * size,
                10.0 + f64::from(row) * size
            )?;
        }
    }
    writeln!(
        out,
        "<rect x=\"10\" y=\"10\" width=\"{width}\" height=\"{height}\" class=\"ink thick\"/>"
    )?;
    writeln!(
        out,
        "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\">{columns}</text>",
        10.0 + width / 2.0,
        height + 32.0
    )?;
    writeln!(
        out,
        "<text x=\"{}\" y=\"{}\" text-anchor=\"start\">{rows}</text>",
        width + 18.0,
        10.0 + height / 2.0 + 5.0
    )?;
    writeln!(out, "</svg>")
}

/// The figure as an HTML `<figure>`: the drawing, then the description.
pub fn figure_html(description: &str, drawing: Option<&Drawing>, language: &str) -> String {
    let mut out = String::from("<figure class=\"figure\">\n");
    if let Some(drawing) = drawing {
        out.push_str(&drawing.html(language));
    }
    out.push_str(&format!(
        "<figcaption>{}</figcaption>\n</figure>",
        crate::export::inline(description)
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_read_well() {
        assert_eq!(format_number(-1.5, "sv"), "\u{2212}1,5");
        assert_eq!(format_number(0.1 + 0.2, "en"), "0.3");
        assert_eq!(format_number(-0.0, "sv"), "0");
        assert_eq!(format_number(2.0, "ar"), "2");
    }

    #[test]
    fn checks_drawings() {
        let line = |min, max, step| Drawing::NumberLine {
            min,
            max,
            step,
            label_every: None,
            marks: vec![],
        };
        assert!(line(-2.0, 2.0, 0.5).problem().is_none());
        assert!(line(2.0, 2.0, 0.5).problem().is_some());
        assert!(line(0.0, 100.0, 1.0).problem().is_some());
        let fraction = |numerator, denominator| Drawing::Fraction {
            numerator,
            denominator,
            shape: Shape::Bar,
        };
        assert!(fraction(5, 8).problem().is_none());
        assert!(fraction(9, 8).problem().is_some());
        assert!(fraction(0, 0).problem().is_some());
        assert!(
            Drawing::Circuit {
                connection: Connection::Parallel,
                lamps: 5
            }
            .problem()
            .is_some()
        );
    }

    #[test]
    fn draws_without_markup_from_content() {
        let steps = Drawing::Steps {
            steps: vec!["<b>".into(), "två".into()],
            cycle: true,
        };
        let html = steps.html("sv");
        assert!(html.contains("&lt;b&gt;"));
        assert!(html.contains("↻ &lt;b&gt;"));
        let line = Drawing::NumberLine {
            min: -1.0,
            max: 1.0,
            step: 0.25,
            label_every: Some(4),
            marks: vec![Mark {
                value: -0.25,
                label: Some("A".into()),
            }],
        };
        let svg = line.html("sv");
        assert!(svg.contains(">\u{2212}1</text>"));
        assert!(svg.contains(">0</text>"));
        assert!(
            !svg.contains(">0,25</text>"),
            "only every 4th tick has a number"
        );
        assert!(svg.contains(">A</text>"));
        let grid = Drawing::Grid {
            columns: 5,
            rows: 3,
        };
        assert!(grid.problem().is_none());
        assert_eq!(grid.html("sv").matches("class=\"square\"").count(), 15);
        assert!(
            Drawing::Grid {
                columns: 0,
                rows: 3
            }
            .problem()
            .is_some()
        );
        for connection in [Connection::Series, Connection::Parallel] {
            let svg = Drawing::Circuit {
                connection,
                lamps: 3,
            }
            .html("en");
            assert_eq!(svg.matches("class=\"lamp\"").count(), 3);
        }
        let pie = Drawing::Fraction {
            numerator: 3,
            denominator: 4,
            shape: Shape::Circle,
        }
        .html("en");
        assert_eq!(pie.matches("part filled").count(), 3);
        assert_eq!(pie.matches("<path").count(), 4);
    }
}

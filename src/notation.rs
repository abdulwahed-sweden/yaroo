//! Math in a textbook's text: a small, fixed notation between `$` signs.
//!
//! A rebuilt book must show mathematics as the printed page does: a stacked
//! fraction, a power, a square root. Text between two `$` signs is math, in a
//! small subset of the notation most math tools and AI assistants know:
//!
//! | Write | Shows |
//! | :-- | :-- |
//! | `$\frac{19,2}{8}$` | 19,2 over 8, stacked |
//! | `$3^2$`, `$10^{6}$` | 3², 10⁶ |
//! | `$\sqrt{81}$` | √81 with a bar over 81 |
//! | `$2,5 \cdot 8$` | 2,5 · 8 |
//! | `$-8$` | −8 (a real minus sign) |
//! | `$65^\circ$`, `$\pi$`, `$\times$` | 65°, π, × |
//!
//! Everything else between the `$` signs is shown as it is. Text outside
//! them is plain text, where `**…**` marks bold words as printed. A `$` that
//! is meant as a dollar sign is written `\$`.

use crate::export::text;

/// One problem in the notation of a text, if there is one.
pub fn problem(source: &str) -> Option<String> {
    let mut inside = false;
    let mut math = String::new();
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if !inside && chars.peek() == Some(&'$') => {
                chars.next();
            }
            '$' => {
                if inside {
                    if let Some(p) = math_problem(&math) {
                        return Some(p);
                    }
                    math.clear();
                }
                inside = !inside;
            }
            _ if inside => math.push(c),
            _ => {}
        }
    }
    if inside {
        return Some("a `$` opens math that is never closed".to_owned());
    }
    let outside: String = pieces(source)
        .into_iter()
        .filter(|(math, _)| !math)
        .map(|(_, p)| p)
        .collect();
    (outside.matches("**").count() % 2 == 1)
        .then(|| "a `**` opens bold text that is never closed".to_owned())
}

fn math_problem(math: &str) -> Option<String> {
    let mut depth = 0i32;
    for c in math.chars() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth < 0 {
                    return Some(format!("`{math}`: a `}}` without its `{{`"));
                }
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Some(format!("`{math}`: a `{{` without its `}}`"));
    }
    let mut rest = math;
    while let Some(at) = rest.find('\\') {
        let name: String = rest[at + 1..]
            .chars()
            .take_while(char::is_ascii_alphabetic)
            .collect();
        if !COMMANDS.contains(&name.as_str()) {
            return Some(format!(
                "`{math}`: unknown `\\{name}` (known: {})",
                COMMANDS.join(", ")
            ));
        }
        rest = &rest[at + 1 + name.len()..];
    }
    None
}

const COMMANDS: [&str; 7] = ["frac", "sqrt", "cdot", "circ", "pi", "times", "approx"];

/// The text as HTML: plain parts escaped, math parts drawn.
pub fn html(source: &str) -> String {
    pieces(source)
        .into_iter()
        .map(|(math, part)| {
            if math {
                format!("<span class=\"math\">{}</span>", math_html(&part))
            } else {
                bold(&text(&part))
            }
        })
        .collect()
}

/// The text as plain words for searching, reading aloud and Markdown
/// readers that know no math: `19,2/8`, `3^2`, `√81`.
pub fn plain(source: &str) -> String {
    pieces(source)
        .into_iter()
        .map(|(math, part)| {
            if math {
                math_plain(&part)
            } else {
                part.replace("**", "")
            }
        })
        .collect()
}

/// `**word**` as `<strong>word</strong>`, when the marks come in pairs.
fn bold(escaped: &str) -> String {
    if escaped.matches("**").count() % 2 == 1 {
        return escaped.to_owned();
    }
    escaped
        .split("**")
        .enumerate()
        .map(|(n, part)| {
            if n % 2 == 1 {
                format!("<strong>{part}</strong>")
            } else {
                part.to_owned()
            }
        })
        .collect()
}

/// Splits a text into (is math, piece).
fn pieces(source: &str) -> Vec<(bool, String)> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut inside = false;
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' && !inside && chars.peek() == Some(&'$') {
            chars.next();
            current.push('$');
        } else if c == '$' {
            out.push((inside, std::mem::take(&mut current)));
            inside = !inside;
        } else {
            current.push(c);
        }
    }
    if inside {
        // Never closed: show it as it was written.
        current.insert(0, '$');
        inside = false;
    }
    out.push((inside, current));
    out.retain(|(_, p)| !p.is_empty());
    out
}

/// A `{…}` group or one character, and the rest.
fn argument(s: &str) -> (&str, &str) {
    let s = s.trim_start();
    if let Some(body) = s.strip_prefix('{') {
        let mut depth = 1;
        for (i, c) in body.char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return (&body[..i], &body[i + 1..]);
                    }
                }
                _ => {}
            }
        }
        (body, "")
    } else if let Some(after) = s.strip_prefix('\\') {
        // A command such as `\circ` is one argument.
        let (name, _) = command(after);
        let end = 1 + name.len();
        (&s[..end], &s[end..])
    } else {
        let end = s.chars().next().map_or(0, char::len_utf8);
        (&s[..end], &s[end..])
    }
}

fn command(s: &str) -> (&str, &str) {
    let len = s
        .chars()
        .take_while(char::is_ascii_alphabetic)
        .map(char::len_utf8)
        .sum();
    (&s[..len], &s[len..])
}

fn math_html(math: &str) -> String {
    let mut out = String::new();
    let mut rest = math;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        match c {
            '\\' => {
                let (name, after) = command(rest);
                rest = after;
                match name {
                    "frac" => {
                        let (top, after) = argument(rest);
                        let (bottom, after) = argument(after);
                        rest = after;
                        out.push_str(&format!(
                            "<span class=\"frac\"><span class=\"top\">{}</span><span class=\"bottom\">{}</span></span>",
                            math_html(top),
                            math_html(bottom)
                        ));
                    }
                    "sqrt" => {
                        let (body, after) = argument(rest);
                        rest = after;
                        out.push_str(&format!(
                            "<span class=\"root\">√<span class=\"radicand\">{}</span></span>",
                            math_html(body)
                        ));
                    }
                    other => out.push_str(symbol(other)),
                }
            }
            '^' => {
                let (power, after) = argument(rest);
                rest = after;
                if power == "\\circ" {
                    out.push('°');
                } else {
                    out.push_str(&format!("<sup>{}</sup>", math_html(power)));
                }
            }
            '-' => out.push('−'),
            '{' | '}' => {}
            c => out.push_str(&text(&c.to_string())),
        }
    }
    out
}

fn math_plain(math: &str) -> String {
    let mut out = String::new();
    let mut rest = math;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        match c {
            '\\' => {
                let (name, after) = command(rest);
                rest = after;
                match name {
                    "frac" => {
                        let (top, after) = argument(rest);
                        let (bottom, after) = argument(after);
                        rest = after;
                        out.push_str(&format!("{}/{}", math_plain(top), math_plain(bottom)));
                    }
                    "sqrt" => {
                        let (body, after) = argument(rest);
                        rest = after;
                        out.push_str(&format!("√{}", math_plain(body)));
                    }
                    other => out.push_str(symbol(other)),
                }
            }
            '^' => {
                let (power, after) = argument(rest);
                rest = after;
                if power == "\\circ" {
                    out.push('°');
                } else {
                    out.push('^');
                    out.push_str(&math_plain(power));
                }
            }
            '-' => out.push('−'),
            '{' | '}' => {}
            c => out.push(c),
        }
    }
    out
}

fn symbol(name: &str) -> &'static str {
    match name {
        "cdot" => "·",
        "circ" => "°",
        "pi" => "π",
        "times" => "×",
        "approx" => "≈",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_fractions_powers_and_roots() {
        assert_eq!(
            html("d) $\\frac{19,2}{8}$"),
            "d) <span class=\"math\"><span class=\"frac\"><span class=\"top\">19,2</span><span class=\"bottom\">8</span></span></span>"
        );
        assert_eq!(
            html("$5 \\cdot 10^3$"),
            "<span class=\"math\">5 · 10<sup>3</sup></span>"
        );
        assert_eq!(
            html("$\\sqrt{81}$"),
            "<span class=\"math\"><span class=\"root\">√<span class=\"radicand\">81</span></span></span>"
        );
        assert_eq!(html("$4 - (-5)$"), "<span class=\"math\">4 − (−5)</span>");
        assert_eq!(html("$65^\\circ$"), "<span class=\"math\">65°</span>");
        assert_eq!(
            html("$500 dm^2$"),
            "<span class=\"math\">500 dm<sup>2</sup></span>"
        );
    }

    #[test]
    fn plain_text_is_escaped_and_dollars_can_be_written() {
        assert_eq!(html("a < b, \\$5"), "a &lt; b, $5");
        assert_eq!(html("$a<b$"), "<span class=\"math\">a&lt;b</span>");
        assert_eq!(html("öppen $ utan slut"), "öppen $ utan slut");
        assert_eq!(
            html("Ingress med **begrepp**."),
            "Ingress med <strong>begrepp</strong>."
        );
        assert_eq!(plain("**Minitest**, små"), "Minitest, små");
        assert!(problem("**halv").unwrap().contains("bold"));
    }

    #[test]
    fn plain_words_for_search_and_speech() {
        assert_eq!(
            plain("$\\frac{200}{0,94}$ och $\\sqrt{81}$ och $10^{6}$"),
            "200/0,94 och √81 och 10^6"
        );
    }

    #[test]
    fn finds_mistakes_in_the_notation() {
        assert!(problem("$\\frac{1}{2}$ och $3^2$").is_none());
        assert!(problem("$\\frac{1}{2$").unwrap().contains("without its"));
        assert!(problem("$1 + 2").unwrap().contains("never closed"));
        assert!(problem("$\\fraq{1}{2}$").unwrap().contains("unknown"));
        assert!(problem("kostar \\$5").is_none());
    }
}

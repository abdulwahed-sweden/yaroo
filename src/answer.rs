//! Answer checking: compares what a learner typed with a question's
//! [`AnswerKey`] and returns a [`Verdict`].
//!
//! Fraction answers also get a diagnosis: when a fraction is wrong, Yaroo
//! names the most likely misconception behind it (for example adding the same
//! number to the top and the bottom).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::phrases::{EN, Phrases};

/// How a question is checked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum AnswerKey {
    /// Pick one or more options. `correct` holds option numbers starting at 1.
    Choice {
        options: Vec<String>,
        correct: Vec<usize>,
    },
    /// A number, with an optional tolerance and unit.
    Number {
        value: f64,
        #[serde(default, skip_serializing_if = "is_zero")]
        tolerance: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        unit: Option<String>,
    },
    /// A short text. Case, extra spaces and a final full stop are ignored.
    Text { accepted: Vec<String> },
    /// A fraction such as `3/4`. Any equivalent fraction is correct unless
    /// `simplest` is set, then only the simplest form is.
    Fraction {
        value: String,
        #[serde(default, skip_serializing_if = "is_false")]
        simplest: bool,
    },
    /// A free answer that a person reviews using the rubric.
    Open { rubric: Vec<String> },
}

fn is_zero(value: &f64) -> bool {
    *value == 0.0
}

fn is_false(value: &bool) -> bool {
    !*value
}

/// The result of checking one answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Correct,
    Incorrect,
    /// The answer could not be read in the expected form (for example
    /// letters where a number was expected). The learner may try again.
    Unreadable,
    /// An open answer, waiting for a person to review it.
    NeedsReview,
}

/// A verdict and, for some wrong answers, the id of the likely misconception.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    pub verdict: Verdict,
    pub diagnosis: Option<&'static str>,
}

impl Checked {
    fn plain(verdict: Verdict) -> Self {
        Self {
            verdict,
            diagnosis: None,
        }
    }
}

impl From<bool> for Verdict {
    fn from(correct: bool) -> Self {
        if correct {
            Self::Correct
        } else {
            Self::Incorrect
        }
    }
}

impl AnswerKey {
    /// Checks one answer.
    pub fn check(&self, answer: &str) -> Checked {
        let answer = western_digits(answer);
        let answer = answer.trim();
        if answer.is_empty() && !matches!(self, Self::Open { .. }) {
            return Checked::plain(Verdict::Unreadable);
        }
        match self {
            Self::Choice { options, correct } => {
                Checked::plain(match parse_choices(answer, options.len()) {
                    None => Verdict::Unreadable,
                    Some(mut given) => {
                        let mut expected = correct.clone();
                        expected.sort_unstable();
                        expected.dedup();
                        given.sort_unstable();
                        given.dedup();
                        (given == expected).into()
                    }
                })
            }
            Self::Number {
                value,
                tolerance,
                unit,
            } => Checked::plain(match parse_number(answer, unit.as_deref()) {
                None => Verdict::Unreadable,
                Some(given) => ((given - value).abs() <= tolerance.max(1e-9)).into(),
            }),
            Self::Text { accepted } => {
                let given = normalize_text(answer);
                Checked::plain(accepted.iter().any(|a| normalize_text(a) == given).into())
            }
            Self::Fraction { value, simplest } => {
                match (Fraction::parse(value), Fraction::parse(answer)) {
                    (Some(expected), Some(given)) => check_fraction(expected, given, *simplest),
                    _ => Checked::plain(Verdict::Unreadable),
                }
            }
            Self::Open { .. } => Checked::plain(Verdict::NeedsReview),
        }
    }

    /// The expected answer, written for a person, in English.
    pub fn describe(&self) -> String {
        self.describe_in(&EN)
    }

    /// The expected answer in the words of `phrases`.
    pub fn describe_in(&self, phrases: &Phrases) -> String {
        match self {
            Self::Choice { options, correct } => correct
                .iter()
                .filter_map(|&i| options.get(i.wrapping_sub(1)).map(|o| format!("{i}. {o}")))
                .collect::<Vec<_>>()
                .join(phrases.and),
            Self::Number {
                value,
                tolerance,
                unit,
            } => {
                let mut text = format_number(*value);
                if *tolerance > 0.0 {
                    text.push_str(&format!(" (± {})", format_number(*tolerance)));
                }
                if let Some(unit) = unit {
                    text.push(' ');
                    text.push_str(unit);
                }
                text
            }
            Self::Text { accepted } => accepted.join(" / "),
            Self::Fraction { value, simplest } => {
                if *simplest {
                    format!("{value} {}", phrases.in_simplest_form)
                } else {
                    format!("{value} {}", phrases.or_equivalent)
                }
            }
            Self::Open { rubric } => format!("{} {}", phrases.good_answer, rubric.join(" ")),
        }
    }

    /// A short instruction telling the learner how to type the answer, in
    /// English.
    pub fn how_to_answer(&self) -> &'static str {
        self.how_to_answer_in(&EN)
    }

    /// [`how_to_answer`](Self::how_to_answer) in the words of `phrases`.
    pub fn how_to_answer_in(&self, phrases: &Phrases) -> &'static str {
        match self {
            Self::Choice { correct, .. } if correct.len() > 1 => phrases.choose_many,
            Self::Choice { .. } => phrases.choose_one,
            Self::Number { .. } => phrases.type_number,
            Self::Text { .. } => phrases.type_short,
            Self::Fraction { .. } => phrases.type_fraction,
            Self::Open { .. } => phrases.write_own,
        }
    }
}

/// Reads `2`, `b`, `1,3` or `a c` as 1-based option numbers.
fn parse_choices(answer: &str, count: usize) -> Option<Vec<usize>> {
    let parts: Vec<&str> = answer
        .split(|c: char| c == ',' || c == '\u{060C}' || c.is_whitespace())
        .filter(|p| !p.is_empty())
        .collect();
    if parts.is_empty() {
        return None;
    }
    parts
        .iter()
        .map(|part| {
            let part = part.trim_end_matches(['.', ')']);
            let number = match part.parse::<usize>() {
                Ok(n) => n,
                Err(_) => {
                    let mut chars = part.chars();
                    let letter = chars.next()?.to_ascii_lowercase();
                    if chars.next().is_some() || !letter.is_ascii_lowercase() {
                        return None;
                    }
                    letter as usize - 'a' as usize + 1
                }
            };
            (1..=count).contains(&number).then_some(number)
        })
        .collect()
}

/// Reads `0.2`, `0,2`, `-3` or `12 cm` (when the unit is `cm`).
fn parse_number(answer: &str, unit: Option<&str>) -> Option<f64> {
    let mut text = answer.trim();
    if let Some(unit) = unit {
        text = text.strip_suffix(unit).unwrap_or(text).trim();
    }
    let text = text
        .replace(',', ".")
        .replace(['\u{2212}', '\u{2013}'], "-");
    // Thousands may be grouped with a space, as in Swedish: `1 000`.
    let groups: Vec<&str> = text.split([' ', '\u{00A0}', '\u{202F}']).collect();
    let grouped = groups.len() > 1
        && groups[1..].iter().enumerate().all(|(n, group)| {
            let digits = if n == groups.len() - 2 {
                group.split('.').next().unwrap_or(group)
            } else {
                group
            };
            digits.len() == 3 && digits.bytes().all(|b| b.is_ascii_digit())
        });
    let text = if grouped { groups.concat() } else { text };
    text.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Turns Arabic-Indic digits (`٠`–`٩`, `۰`–`۹`) into `0`–`9`, the Arabic
/// decimal separator `٫` into `.`, and the fraction slash `⁄` into `/`, so an
/// answer typed on an Arabic keyboard is read like any other.
pub fn western_digits(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\u{0660}'..='\u{0669}' => char::from(b'0' + (c as u32 - 0x0660) as u8),
            '\u{06F0}'..='\u{06F9}' => char::from(b'0' + (c as u32 - 0x06F0) as u8),
            '\u{066B}' => '.',
            '\u{2044}' => '/',
            other => other,
        })
        .collect()
}

/// Text for comparing words: single spaces, no final full stop, lower case.
/// Arabic is also compared without diacritics or tatweel, and with the common
/// spelling variants made equal (أ إ آ ٱ → ا, ة → ه, ى → ي).
fn normalize_text(text: &str) -> String {
    let text: String = text
        .chars()
        .filter(|c| !matches!(c, '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{0640}'))
        .map(|c| match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ة' => 'ه',
            'ى' => 'ي',
            other => other,
        })
        .collect();
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_end_matches(['.', '\u{06D4}'])
        .to_lowercase()
}

/// Writes `0.2` as `0.2` and `2.0` as `2`.
pub fn format_number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// Largest numerator or denominator accepted.
const MAX_TERM: i64 = 100_000;

/// A non-negative fraction with a positive denominator. It is never simplified
/// automatically, because how a learner writes it matters for diagnosis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fraction {
    pub numerator: i64,
    pub denominator: i64,
}

impl Fraction {
    pub const fn new(numerator: i64, denominator: i64) -> Self {
        Self {
            numerator,
            denominator,
        }
    }

    /// Parses `a/b` with optional spaces.
    pub fn parse(text: &str) -> Option<Self> {
        let (n, d) = text.trim().split_once('/')?;
        let term = |t: &str| {
            let t = t.trim();
            (!t.is_empty() && t.chars().all(|c| c.is_ascii_digit()))
                .then(|| t.parse::<i64>().ok())
                .flatten()
                .filter(|v| *v <= MAX_TERM)
        };
        let (numerator, denominator) = (term(n)?, term(d)?);
        (denominator > 0).then_some(Self::new(numerator, denominator))
    }

    pub fn is_equivalent(self, other: Self) -> bool {
        self.numerator * other.denominator == other.numerator * self.denominator
    }

    pub fn is_simplest(self) -> bool {
        gcd(self.numerator, self.denominator) == 1
    }
}

impl fmt::Display for Fraction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.numerator, self.denominator)
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Misconception ids the fraction checker can diagnose. A unit can define a
/// misconception with the same id to show its own correction text.
pub mod fraction_misconception {
    /// Added the same number to the top and the bottom.
    pub const ADDITIVE: &str = "additive";
    /// Changed only the top or only the bottom.
    pub const ONE_PART_ONLY: &str = "one-part-only";
    /// Multiplied top and bottom by different numbers.
    pub const DIFFERENT_FACTORS: &str = "different-factors";
    /// Simplified, but not all the way.
    pub const INCOMPLETE_SIMPLIFICATION: &str = "incomplete-simplification";
    /// Swapped top and bottom.
    pub const INVERTED: &str = "inverted";

    use crate::phrases::{EN, Phrases};

    /// A general explanation in English, used when the unit has no text of
    /// its own.
    pub fn explain(id: &str) -> Option<&'static str> {
        explain_in(id, &EN)
    }

    /// [`explain`] in the words of `phrases`.
    pub fn explain_in(id: &str, phrases: &Phrases) -> Option<&'static str> {
        Some(match id {
            ADDITIVE => phrases.additive,
            ONE_PART_ONLY => phrases.one_part_only,
            DIFFERENT_FACTORS => phrases.different_factors,
            INCOMPLETE_SIMPLIFICATION => phrases.incomplete_simplification,
            INVERTED => phrases.inverted,
            _ => return None,
        })
    }
}

fn check_fraction(expected: Fraction, given: Fraction, simplest: bool) -> Checked {
    use fraction_misconception::*;
    if given.is_equivalent(expected) {
        if simplest && !given.is_simplest() {
            return Checked {
                verdict: Verdict::Incorrect,
                diagnosis: Some(INCOMPLETE_SIMPLIFICATION),
            };
        }
        return Checked::plain(Verdict::Correct);
    }
    let (e, g) = (expected, given);
    let diagnosis = if g.numerator * e.numerator == g.denominator * e.denominator
        && e.numerator != e.denominator
    {
        Some(INVERTED)
    } else if g.numerator != e.numerator
        && g.numerator - e.numerator == g.denominator - e.denominator
    {
        Some(ADDITIVE)
    } else if (g.denominator == e.denominator) != (g.numerator == e.numerator) {
        Some(ONE_PART_ONLY)
    } else if scaled_unevenly(e, g) || scaled_unevenly(g, e) {
        Some(DIFFERENT_FACTORS)
    } else {
        None
    };
    Checked {
        verdict: Verdict::Incorrect,
        diagnosis,
    }
}

/// Whether `to` is `from` with top and bottom multiplied by two different
/// small whole numbers.
fn scaled_unevenly(from: Fraction, to: Fraction) -> bool {
    if from.numerator == 0
        || to.numerator % from.numerator != 0
        || to.denominator % from.denominator != 0
    {
        return false;
    }
    let (a, b) = (
        to.numerator / from.numerator,
        to.denominator / from.denominator,
    );
    a != b && (1..=12).contains(&a) && (1..=12).contains(&b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(correct: &[usize]) -> AnswerKey {
        AnswerKey::Choice {
            options: vec!["a".into(), "b".into(), "c".into()],
            correct: correct.to_vec(),
        }
    }

    #[test]
    fn choices_accept_numbers_and_letters() {
        assert_eq!(choice(&[2]).check("2").verdict, Verdict::Correct);
        assert_eq!(choice(&[2]).check(" B ").verdict, Verdict::Correct);
        assert_eq!(choice(&[2]).check("1").verdict, Verdict::Incorrect);
        assert_eq!(choice(&[2]).check("7").verdict, Verdict::Unreadable);
        assert_eq!(choice(&[1, 3]).check("3, 1").verdict, Verdict::Correct);
        assert_eq!(choice(&[1, 3]).check("1").verdict, Verdict::Incorrect);
    }

    #[test]
    fn numbers_accept_comma_and_unit() {
        let key = AnswerKey::Number {
            value: 0.2,
            tolerance: 0.0,
            unit: Some("A".into()),
        };
        assert_eq!(key.check("0.2").verdict, Verdict::Correct);
        assert_eq!(key.check("0,2 A").verdict, Verdict::Correct);
        assert_eq!(key.check("0.3").verdict, Verdict::Incorrect);
        assert_eq!(key.check("two").verdict, Verdict::Unreadable);
        assert_eq!(key.describe(), "0.2 A");
    }

    #[test]
    fn text_ignores_case_spaces_and_full_stop() {
        let key = AnswerKey::Text {
            accepted: vec!["Closed circuit".into()],
        };
        assert_eq!(key.check("  closed   CIRCUIT. ").verdict, Verdict::Correct);
        assert_eq!(key.check("open circuit").verdict, Verdict::Incorrect);
    }

    #[test]
    fn fractions_parse() {
        assert_eq!(Fraction::parse(" 3 / 4 "), Some(Fraction::new(3, 4)));
        assert_eq!(Fraction::parse("3/0"), None);
        assert_eq!(Fraction::parse("-3/4"), None);
        assert_eq!(Fraction::parse("3"), None);
        assert_eq!(Fraction::parse("999999/2"), None);
    }

    #[test]
    fn arabic_input_is_read() {
        let fraction = AnswerKey::Fraction {
            value: "6/8".into(),
            simplest: false,
        };
        assert_eq!(fraction.check("٦/٨").verdict, Verdict::Correct);
        assert_eq!(fraction.check("۳/۵").verdict, Verdict::Incorrect);
        let choice = AnswerKey::Choice {
            options: vec!["a".into(), "b".into(), "c".into()],
            correct: vec![1, 3],
        };
        assert_eq!(choice.check("١، ٣").verdict, Verdict::Correct);
        let number = AnswerKey::Number {
            value: 0.2,
            tolerance: 0.0,
            unit: Some("A".into()),
        };
        assert_eq!(number.check("٠٫٢").verdict, Verdict::Correct);
        assert_eq!(number.check("0,2 A").verdict, Verdict::Correct);
        let thousands = AnswerKey::Number {
            value: 12500.5,
            tolerance: 0.0,
            unit: Some("kr".into()),
        };
        assert_eq!(thousands.check("12 500,5 kr").verdict, Verdict::Correct);
        assert_eq!(thousands.check("12500,5").verdict, Verdict::Correct);
        assert_eq!(thousands.check("12 50").verdict, Verdict::Unreadable);
        let choice = AnswerKey::Choice {
            options: vec!["a".into(), "b".into()],
            correct: vec![2],
        };
        assert_eq!(choice.check("٢").verdict, Verdict::Correct);
        let text = AnswerKey::Text {
            accepted: vec!["دائرة مغلقة".into()],
        };
        for typed in ["دائرة مغلقة", "دائره مغلقه", "دَائِرَةٌ مُغْلَقَةٌ", "دائرة مغـلقة."]
        {
            assert_eq!(text.check(typed).verdict, Verdict::Correct, "{typed}");
        }
        assert_eq!(text.check("دائرة مفتوحة").verdict, Verdict::Incorrect);
    }

    #[test]
    fn fractions_are_diagnosed() {
        use fraction_misconception::*;
        let key = |value: &str, simplest| AnswerKey::Fraction {
            value: value.into(),
            simplest,
        };
        let check = |k: &AnswerKey, a: &str| {
            let c = k.check(a);
            (c.verdict, c.diagnosis)
        };
        let any_form = key("4/6", false);
        assert_eq!(check(&any_form, "2/3"), (Verdict::Correct, None));
        assert_eq!(check(&any_form, "8/12"), (Verdict::Correct, None));
        // 2/3 = ?/6 answered with 5/6: added 3 to both parts.
        assert_eq!(check(&key("4/6", false), "5/6").1, Some(ONE_PART_ONLY));
        assert_eq!(check(&key("2/3", false), "5/6").1, Some(ADDITIVE));
        assert_eq!(check(&key("2/3", false), "3/2").1, Some(INVERTED));
        assert_eq!(check(&key("2/3", false), "4/9").1, Some(DIFFERENT_FACTORS));
        let simplest = key("2/3", true);
        assert_eq!(check(&simplest, "2/3"), (Verdict::Correct, None));
        assert_eq!(
            check(&simplest, "4/6"),
            (Verdict::Incorrect, Some(INCOMPLETE_SIMPLIFICATION))
        );
        assert_eq!(check(&simplest, "two thirds").0, Verdict::Unreadable);
    }

    #[test]
    fn open_answers_need_review() {
        let key = AnswerKey::Open {
            rubric: vec!["Mentions energy.".into()],
        };
        assert_eq!(key.check("").verdict, Verdict::NeedsReview);
        assert_eq!(key.check("anything").verdict, Verdict::NeedsReview);
    }
}

//! Official curricula, kept as local files so they work offline.
//!
//! A [`Curriculum`] is one school subject from one publisher, split into
//! grade spans (official year groupings such as `4-6`), each split into
//! areas, each holding numbered [`Target`]s quoted word for word.
//!
//! Every target has a stable code: `<subject>/<span>/<area>/<n>`, for example
//! `GRGRMAT01/4-6/taluppfattning-och-tals-anvandning/1`. Units point at targets
//! with this code in their `curriculum_refs`.
//!
//! The first publisher is Sweden's Skolverket ([`skolverket`]). Importing
//! needs the internet once; everything after that is offline.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::unit::{Level, Library, Problem};

/// One subject's official content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Curriculum {
    /// Who publishes it, for example `skolverket`.
    pub source: String,
    /// The publisher's subject code, for example `GRGRMAT01`.
    pub subject_code: String,
    pub subject_name: String,
    /// Language of the official text, for example `sv`.
    pub language: String,
    /// Where and when it was fetched.
    pub url: String,
    pub fetched_at: String,
    pub spans: Vec<GradeSpan>,
}

/// An official year grouping, for example `4-6`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GradeSpan {
    pub span: String,
    pub areas: Vec<Area>,
}

/// A heading inside a grade span, for example "Algebra".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Area {
    pub slug: String,
    pub title: String,
    pub targets: Vec<Target>,
}

/// One item of official content, quoted word for word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    pub code: String,
    pub text: String,
}

impl Curriculum {
    /// The file name this curriculum is stored under.
    pub fn file_name(&self) -> String {
        format!("{}.{}.json", self.source, self.subject_code)
    }

    /// All targets with their span and area, in official order.
    pub fn targets(&self) -> impl Iterator<Item = (&GradeSpan, &Area, &Target)> {
        self.spans.iter().flat_map(|span| {
            span.areas
                .iter()
                .flat_map(move |area| area.targets.iter().map(move |t| (span, area, t)))
        })
    }
}

/// All curricula in a folder (default `curriculum/`).
#[derive(Debug, Clone, Default)]
pub struct CurriculumSet {
    pub curricula: Vec<Curriculum>,
}

impl CurriculumSet {
    /// Reads every `*.json` file in `dir`. A missing folder is an empty set:
    /// curricula are optional.
    pub fn load(dir: &Path) -> Result<Self> {
        if !dir.is_dir() {
            return Ok(Self::default());
        }
        let mut files: Vec<PathBuf> = fs::read_dir(dir)
            .with_context(|| format!("cannot read {}", dir.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .collect();
        files.sort();
        let mut curricula = Vec::new();
        for path in files {
            let text = fs::read_to_string(&path)
                .with_context(|| format!("cannot read {}", path.display()))?;
            let curriculum: Curriculum = serde_json::from_str(&text)
                .with_context(|| format!("{} is not a valid curriculum file", path.display()))?;
            curricula.push(curriculum);
        }
        Ok(Self { curricula })
    }

    /// Saves one curriculum into `dir`, replacing an older copy.
    pub fn save(dir: &Path, curriculum: &Curriculum) -> Result<PathBuf> {
        fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
        let path = dir.join(curriculum.file_name());
        let mut text = serde_json::to_string_pretty(curriculum)?;
        text.push('\n');
        fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))?;
        Ok(path)
    }

    /// Finds a curriculum by subject code (any letter case).
    pub fn find(&self, subject_code: &str) -> Result<&Curriculum> {
        self.curricula
            .iter()
            .find(|c| c.subject_code.eq_ignore_ascii_case(subject_code))
            .with_context(|| {
                format!(
                    "no curriculum for `{subject_code}` (import it with: yaroo curriculum import {subject_code})"
                )
            })
    }

    /// The curriculum a target code belongs to, by its subject prefix.
    fn for_code(&self, source: &str, code: &str) -> Option<&Curriculum> {
        let subject = code.split('/').next()?;
        self.curricula
            .iter()
            .find(|c| c.source == source && c.subject_code == subject)
    }

    /// A target by publisher and code.
    pub fn target(&self, source: &str, code: &str) -> Option<&Target> {
        self.for_code(source, code)?
            .targets()
            .map(|(_, _, t)| t)
            .find(|t| t.code == code)
    }
}

/// Checks every unit's `curriculum_refs` against the imported curricula. A
/// reference to a subject that is not imported is not checked.
pub fn check_refs(library: &Library, curricula: &CurriculumSet) -> Vec<Problem> {
    let mut problems = Vec::new();
    for unit in &library.units {
        for r in &unit.curriculum_refs {
            if curricula.for_code(&r.source, &r.code).is_none() {
                continue;
            }
            match curricula.target(&r.source, &r.code) {
                None => problems.push(Problem {
                    level: Level::Error,
                    unit: unit.id.clone(),
                    message: format!(
                        "curriculum code `{}` does not exist in the imported {} curriculum (see `yaroo curriculum show {}`)",
                        r.code,
                        r.source,
                        r.code.split('/').next().unwrap_or_default()
                    ),
                }),
                Some(target) if normalize(&target.text) != normalize(&r.text) => {
                    problems.push(Problem {
                        level: Level::Warning,
                        unit: unit.id.clone(),
                        message: format!(
                            "the quoted text for `{}` differs from the official text: \"{}\"",
                            r.code, target.text
                        ),
                    })
                }
                Some(_) => {}
            }
        }
    }
    problems
}

/// Compares texts ignoring spacing, soft hyphens and dash style.
fn normalize(text: &str) -> String {
    text.replace('\u{00ad}', "")
        .replace(['\u{2013}', '\u{2014}', '\u{2212}'], "-")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Which units point at which targets.
#[derive(Debug, Clone, Default)]
pub struct Coverage {
    /// Unit ids per target code.
    pub by_code: BTreeMap<String, BTreeSet<String>>,
}

impl Coverage {
    pub fn new(library: &Library) -> Self {
        let mut by_code: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for unit in &library.units {
            for r in &unit.curriculum_refs {
                by_code
                    .entry(r.code.clone())
                    .or_default()
                    .insert(unit.id.clone());
            }
        }
        Self { by_code }
    }

    pub fn units_for(&self, code: &str) -> Option<&BTreeSet<String>> {
        self.by_code.get(code).filter(|units| !units.is_empty())
    }
}

/// A coverage report in Markdown: for each imported subject, which official
/// targets the library's units teach, and which are still open.
pub fn coverage_report(library: &Library, curricula: &[&Curriculum], span: Option<&str>) -> String {
    use std::fmt::Write;
    let coverage = Coverage::new(library);
    let mut md = String::new();
    let _ = writeln!(md, "# Curriculum coverage\n");
    if curricula.is_empty() {
        let _ = writeln!(
            md,
            "No curriculum is imported yet. Import one with, for example: `yaroo curriculum import GRGRMAT01`"
        );
        return md;
    }
    for curriculum in curricula {
        let _ = writeln!(
            md,
            "## {} ({}, {})\n",
            curriculum.subject_name, curriculum.subject_code, curriculum.source
        );
        let spans: Vec<&GradeSpan> = curriculum
            .spans
            .iter()
            .filter(|s| span.is_none_or(|wanted| s.span == wanted))
            .collect();
        if spans.is_empty() {
            let _ = writeln!(
                md,
                "No grade span `{}` in this subject.\n",
                span.unwrap_or_default()
            );
            continue;
        }
        let _ = writeln!(md, "| Grade span | Covered targets |");
        let _ = writeln!(md, "| :-- | --: |");
        for s in &spans {
            let (covered, total) = count(s, &coverage);
            let _ = writeln!(md, "| {} | {covered} of {total} |", s.span);
        }
        for s in spans {
            let _ = writeln!(md, "\n### Grade span {}\n", s.span);
            for area in &s.areas {
                let _ = writeln!(md, "**{}**\n", area.title);
                for target in &area.targets {
                    let units = coverage.units_for(&target.code).map(|u| {
                        u.iter()
                            .map(|id| format!("`{id}`"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    });
                    let mark = if units.is_some() { "x" } else { " " };
                    let _ = writeln!(md, "- [{mark}] {}", target.text);
                    let _ = match units {
                        Some(units) => writeln!(md, "  - `{}` → {units}", target.code),
                        None => writeln!(md, "  - `{}` → no unit yet", target.code),
                    };
                }
                let _ = writeln!(md);
            }
        }
    }
    md
}

fn count(span: &GradeSpan, coverage: &Coverage) -> (usize, usize) {
    let codes: Vec<&str> = span
        .areas
        .iter()
        .flat_map(|a| a.targets.iter().map(|t| t.code.as_str()))
        .collect();
    let covered = codes
        .iter()
        .filter(|c| coverage.units_for(c).is_some())
        .count();
    (covered, codes.len())
}

/// Sweden's Skolverket and its open Syllabus API.
pub mod skolverket {
    use super::*;

    pub const SOURCE: &str = "skolverket";
    pub const API_BASE: &str = "https://api.skolverket.se/syllabus/v1";

    /// One subject in the API's subject list.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct SubjectSummary {
        pub code: String,
        pub name: String,
        pub school_types: Vec<String>,
    }

    #[derive(Deserialize)]
    struct SubjectsEnvelope {
        subjects: Option<Vec<RawSubject>>,
    }

    #[derive(Deserialize)]
    struct SubjectEnvelope {
        subject: Option<RawSubject>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct RawSubject {
        code: Option<String>,
        name: Option<String>,
        school_types: Option<Vec<String>>,
        central_contents: Option<Vec<RawCentralContent>>,
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct RawCentralContent {
        year: Option<String>,
        text: Option<String>,
        /// Set where a subject publishes more than one block per year, for
        /// example Moderna språk.
        type_of_central_content: Option<String>,
    }

    /// Downloads one subject's syllabus as JSON text.
    pub fn download_subject(subject_code: &str) -> Result<(String, String)> {
        let url = format!("{API_BASE}/subjects/{}", subject_code.trim());
        Ok((get(&url)?, url))
    }

    /// Downloads the list of all subjects as JSON text.
    pub fn download_subject_list() -> Result<String> {
        get(&format!("{API_BASE}/subjects"))
    }

    fn get(url: &str) -> Result<String> {
        let tls = ureq::tls::TlsConfig::builder()
            .root_certs(ureq::tls::RootCerts::PlatformVerifier)
            .build();
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .tls_config(tls)
            .timeout_global(Some(std::time::Duration::from_secs(60)))
            .http_status_as_error(false)
            .build()
            .into();
        let mut response = agent
            .get(url)
            .call()
            .with_context(|| format!("cannot reach {url}; check the internet connection"))?;
        let status = response.status();
        if status == 404 {
            bail!(
                "Skolverket has no subject at {url}; check the code with `yaroo curriculum subjects`"
            );
        }
        if !status.is_success() {
            bail!("Skolverket answered {status} for {url}; try again later");
        }
        response
            .body_mut()
            .with_config()
            .limit(20 * 1024 * 1024)
            .read_to_string()
            .with_context(|| format!("cannot read the answer from {url}"))
    }

    /// Reads the subject list.
    pub fn parse_subject_list(json: &str) -> Result<Vec<SubjectSummary>> {
        let envelope: SubjectsEnvelope =
            serde_json::from_str(json).context("the subject list is not in the expected form")?;
        let mut subjects: Vec<SubjectSummary> = envelope
            .subjects
            .unwrap_or_default()
            .into_iter()
            .filter_map(|s| {
                Some(SubjectSummary {
                    code: s.code?,
                    name: s.name?,
                    school_types: s.school_types.unwrap_or_default(),
                })
            })
            .collect();
        subjects.sort_by(|a, b| a.code.cmp(&b.code));
        Ok(subjects)
    }

    /// Turns one subject's syllabus (JSON text from the API) into a
    /// [`Curriculum`]. Only subjects with year groupings (compulsory school)
    /// are supported.
    pub fn parse_subject(json: &str, url: &str, fetched_at: &str) -> Result<Curriculum> {
        let envelope: SubjectEnvelope =
            serde_json::from_str(json).context("the syllabus is not in the expected form")?;
        let Some(raw) = envelope.subject else {
            bail!("the answer contains no subject");
        };
        let code = raw.code.context("the subject has no code")?;
        let name = raw.name.context("the subject has no name")?;
        let blocks = raw.central_contents.unwrap_or_default();
        if blocks.is_empty() {
            bail!(
                "{code} ({name}) has no content by year group. Only compulsory-school subjects (codes starting with GR) are supported for now."
            );
        }

        let mut seen_years: BTreeMap<String, usize> = BTreeMap::new();
        for block in &blocks {
            if let Some(year) = &block.year {
                *seen_years.entry(year.clone()).or_default() += 1;
            }
        }
        let mut spans = Vec::new();
        for block in blocks {
            let (Some(year), Some(text)) = (block.year, block.text) else {
                continue;
            };
            // A year with several blocks gets the block's kind added, so
            // codes stay unique and no block is silently dropped.
            let span = match (seen_years.get(&year), &block.type_of_central_content) {
                (Some(n), Some(kind)) if *n > 1 => format!("{year}-{}", slugify(kind)),
                _ => year.clone(),
            };
            let areas = parse_areas(&code, &span, &text);
            if !areas.is_empty() {
                spans.push(GradeSpan { span, areas });
            }
        }
        if spans.is_empty() {
            bail!("no content could be read from {code} ({name})");
        }
        Ok(Curriculum {
            source: SOURCE.to_owned(),
            subject_code: code,
            subject_name: name,
            language: "sv".to_owned(),
            url: url.to_owned(),
            fetched_at: fetched_at.to_owned(),
            spans,
        })
    }

    /// Splits a central-content block: each `<h4>` heading is an area, each
    /// `<li>` under it a target. A heading without items is an introduction
    /// and is left out.
    pub(crate) fn parse_areas(subject: &str, span: &str, html: &str) -> Vec<Area> {
        let headings = tag_blocks(html, "h4");
        let mut areas = Vec::new();
        for (i, heading) in headings.iter().enumerate() {
            let body_end = headings.get(i + 1).map_or(html.len(), |next| next.start);
            let body = &html[heading.end..body_end];
            let title = plain_text(&heading.inner);
            if title.is_empty() {
                continue;
            }
            let slug = slugify(&title);
            let targets: Vec<Target> = tag_blocks(body, "li")
                .iter()
                .map(|item| plain_text(&item.inner))
                .filter(|text| !text.is_empty())
                .enumerate()
                .map(|(n, text)| Target {
                    code: format!("{subject}/{span}/{slug}/{}", n + 1),
                    text,
                })
                .collect();
            if !targets.is_empty() {
                areas.push(Area {
                    slug,
                    title,
                    targets,
                });
            }
        }
        areas
    }

    struct TagBlock {
        start: usize,
        end: usize,
        inner: String,
    }

    /// Finds `<tag ...>inner</tag>` blocks, not nested.
    fn tag_blocks(html: &str, tag: &str) -> Vec<TagBlock> {
        let open = format!("<{tag}");
        let close = format!("</{tag}>");
        let mut blocks = Vec::new();
        let mut cursor = 0;
        while let Some(found) = html[cursor..].find(&open) {
            let start = cursor + found;
            // `<h4` must not match `<h40`, nor `<li` match `<link`.
            let next = html[start + open.len()..].chars().next();
            if !matches!(next, Some('>' | ' ' | '\t' | '\n' | '/')) {
                cursor = start + open.len();
                continue;
            }
            let Some(open_end) = html[start..].find('>') else {
                break;
            };
            let inner_start = start + open_end + 1;
            let Some(close_at) = html[inner_start..].find(&close) else {
                break;
            };
            let inner_end = inner_start + close_at;
            blocks.push(TagBlock {
                start,
                end: inner_end + close.len(),
                inner: html[inner_start..inner_end].to_owned(),
            });
            cursor = inner_end + close.len();
        }
        blocks
    }

    /// Strips tags, decodes common entities and collapses spaces.
    fn plain_text(html: &str) -> String {
        let mut out = String::with_capacity(html.len());
        let mut in_tag = false;
        for c in html.chars() {
            match c {
                '<' => in_tag = true,
                '>' => in_tag = false,
                '\u{00ad}' => {}
                _ if !in_tag => out.push(c),
                _ => {}
            }
        }
        out.replace("&shy;", "")
            .replace("&nbsp;", " ")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&#39;", "'")
            .replace("&amp;", "&")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// `Taluppfattning och tals användning` → `taluppfattning-och-tals-anvandning`.
    pub(crate) fn slugify(text: &str) -> String {
        let mut slug = String::new();
        for c in text.chars().flat_map(char::to_lowercase) {
            let c = match c {
                'å' | 'ä' | 'á' | 'à' => 'a',
                'ö' | 'ó' => 'o',
                'é' | 'è' => 'e',
                'ü' => 'u',
                c if c.is_ascii_alphanumeric() => c,
                _ => '-',
            };
            if c != '-' || !(slug.is_empty() || slug.ends_with('-')) {
                slug.push(c);
            }
        }
        slug.trim_end_matches('-').to_owned()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn slugs() {
            assert_eq!(
                slugify("Taluppfattning och tals användning"),
                "taluppfattning-och-tals-anvandning"
            );
            assert_eq!(
                slugify("Fysiken i naturen och samhället"),
                "fysiken-i-naturen-och-samhallet"
            );
            assert_eq!(slugify("  Kropp, hälsa & miljö "), "kropp-halsa-miljo");
            assert_eq!(slugify("WITHIN_LANGUAGE_CHOICE"), "within-language-choice");
        }

        #[test]
        fn areas_and_targets() {
            let html = "<h3>I årskurs 4–6</h3><h4>Intro</h4><p>no list</p>\
                <h4>Tal &amp; mönster</h4><ul><li>Rationella tal och deras an&shy;vänd\u{ad}ning.</li>\
                <li> <strong>Positions</strong>systemet. </li><li></li></ul>\
                <h4>Algebra</h4><ul class=\"x\"><li>Obekanta tal.</li></ul><link href=\"x\">";
            let areas = parse_areas("GRGRMAT01", "4-6", html);
            assert_eq!(areas.len(), 2);
            assert_eq!(areas[0].title, "Tal & mönster");
            assert_eq!(areas[0].targets[0].code, "GRGRMAT01/4-6/tal-monster/1");
            assert_eq!(
                areas[0].targets[0].text,
                "Rationella tal och deras användning."
            );
            assert_eq!(areas[0].targets[1].text, "Positionssystemet.");
            assert_eq!(areas[0].targets.len(), 2);
            assert_eq!(areas[1].targets[0].code, "GRGRMAT01/4-6/algebra/1");
        }

        #[test]
        fn subjects_with_repeated_years_keep_every_block() {
            let json = r#"{"subject":{"code":"GRGRMSP01","name":"Moderna språk","centralContents":[
                {"year":"4-6","typeOfCentralContent":"WITHIN_LANGUAGE_CHOICE","text":"<h4>A</h4><ul><li>One.</li></ul>"},
                {"year":"4-6","typeOfCentralContent":"WITHIN_SCHOOL_CHOICE","text":"<h4>A</h4><ul><li>Two.</li></ul>"},
                {"year":"7-9","text":"<h4>B</h4><ul><li>Three.</li></ul>"}]}}"#;
            let c = parse_subject(json, "url", "now").unwrap();
            let spans: Vec<&str> = c.spans.iter().map(|s| s.span.as_str()).collect();
            assert_eq!(
                spans,
                [
                    "4-6-within-language-choice",
                    "4-6-within-school-choice",
                    "7-9"
                ]
            );
            assert_eq!(c.targets().count(), 3);
        }

        #[test]
        fn course_subjects_are_refused_clearly() {
            let json = r#"{"subject":{"code":"SFIKUB","name":"SFI","centralContents":[]}}"#;
            let error = parse_subject(json, "url", "now").unwrap_err().to_string();
            assert!(error.contains("Only compulsory-school subjects"));
        }
    }
}

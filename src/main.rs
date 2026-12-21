//! The `yaroo` command.

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};

use yaroo::book::{self, Shelf};
use yaroo::curriculum::{self, Curriculum, CurriculumSet, skolverket};
use yaroo::edition::{Editions, Published};
use yaroo::phrases::{Phrases, fill};
use yaroo::progress::{Learner, Override, Session, State, state_from_evidence, suggest_next_in};
use yaroo::reconstruct::{self, About};
use yaroo::report::{Format, LearnerReport};
use yaroo::store::Store;
use yaroo::textbook::{self, Status};
use yaroo::tutor::{self, Endpoint, TutorNote};
use yaroo::unit::{Level, Library, Unit, validate};
use yaroo::voice::{self, Listen, Listener, Narrator, NoListening, Speaker};
use yaroo::{aibook, clock, export, lesson, pack, report, review, site};

/// Yaroo — write a lesson once, learn it anywhere, remember what was understood.
#[derive(Debug, Parser)]
#[command(name = "yaroo", version, about, long_about = None)]
struct Cli {
    /// Folder with unit files.
    #[arg(long, global = true, env = "YAROO_UNITS", default_value = "units")]
    units: PathBuf,
    /// Folder where learners and progress are kept.
    #[arg(long, global = true, env = "YAROO_DATA", default_value = "yaroo-data")]
    data: PathBuf,
    /// Folder where imported curricula are kept.
    #[arg(
        long,
        global = true,
        env = "YAROO_CURRICULUM",
        default_value = "curriculum"
    )]
    curriculum: PathBuf,
    /// Folder with book files.
    #[arg(long, global = true, env = "YAROO_BOOKS", default_value = "books")]
    books: PathBuf,
    /// Folder where published editions are kept.
    #[arg(
        long,
        global = true,
        env = "YAROO_EDITIONS",
        default_value = "editions"
    )]
    editions: PathBuf,
    /// Folder with rebuilt textbooks, one folder per book. Kept out of Git:
    /// textbooks can be protected content.
    #[arg(
        long,
        global = true,
        env = "YAROO_TEXTBOOKS",
        default_value = "textbooks"
    )]
    textbooks: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// List the units in the library.
    Units {
        /// Only units in this language, for example sv.
        #[arg(long)]
        language: Option<String>,
    },
    /// Show one unit as readable text.
    Show {
        /// Unit id, for example `math.fractions.equivalent`.
        unit: String,
    },
    /// Check unit files for mistakes.
    Validate,
    /// Add or list learners.
    #[command(subcommand)]
    Learner(LearnerCommand),
    /// Work through a unit in the terminal and record the result.
    Learn {
        unit: String,
        /// Learner id. Optional when there is only one learner.
        #[arg(long, short)]
        learner: Option<String>,
        #[command(flatten)]
        voice: VoiceArgs,
    },
    /// Suggest what a learner should learn next.
    Next {
        #[arg(long, short)]
        learner: Option<String>,
        /// Follow the order of this book.
        #[arg(long, short)]
        book: Option<String>,
    },
    /// List books or show one, optionally with a learner's progress.
    #[command(subcommand)]
    Book(BookCommand),
    /// Rebuild a textbook from its PDF, check it, and make its AI Book.
    #[command(subcommand)]
    Textbook(TextbookCommand),
    /// Publish a unit as a frozen version, or list published versions.
    #[command(subcommand)]
    Edition(EditionCommand),
    /// Build the whole library as an offline website (a folder of HTML files).
    Site {
        /// Folder to write into.
        #[arg(long, short, default_value = "site")]
        output: PathBuf,
        /// Title of the front page.
        #[arg(long, default_value = "Yaroo library")]
        title: String,
        /// Language of the front page's words, for example sv or ar. Every
        /// unit and book page uses its own language.
        #[arg(long, default_value = "en")]
        language: String,
        /// Only the books and units in this language, for example sv.
        #[arg(long)]
        only: Option<String>,
    },
    /// Talk with an optional AI tutor on your own computer (llama.cpp, Ollama, …).
    #[command(subcommand)]
    Tutor(TutorCommand),
    /// Check the speak and listen programs used by --speak and --listen.
    #[command(subcommand)]
    Voice(VoiceCommand),
    /// Show a learner's progress, or set a state by hand.
    Progress {
        #[arg(long, short, global = true)]
        learner: Option<String>,
        #[command(subcommand)]
        action: Option<ProgressCommand>,
    },
    /// Print a lesson pack: a prompt for any AI assistant to teach a unit.
    Pack {
        unit: String,
        /// Write to a file instead of the screen.
        #[arg(long, short)]
        output: Option<PathBuf>,
    },
    /// Export a unit as one offline HTML page.
    Export {
        unit: String,
        /// Output file. Default: `<unit id>.html`.
        #[arg(long, short)]
        output: Option<PathBuf>,
    },
    /// Read and judge open answers that wait for a teacher.
    Review {
        /// Only this learner's answers.
        #[arg(long, short, conflicts_with = "group")]
        learner: Option<String>,
        /// Only answers from learners in this group.
        #[arg(long, short)]
        group: Option<String>,
        /// Only list what is waiting; judge nothing.
        #[arg(long)]
        list: bool,
    },
    /// Import and read official curricula (needs the internet only to import).
    #[command(subcommand)]
    Curriculum(CurriculumCommand),
    /// Show which official curriculum targets the units cover.
    Coverage {
        /// Only this subject, for example GRGRMAT01.
        #[arg(long, short)]
        subject: Option<String>,
        /// Only this grade span, for example 4-6.
        #[arg(long)]
        span: Option<String>,
        /// Write to a file instead of the screen.
        #[arg(long, short)]
        output: Option<PathBuf>,
    },
    /// Create groups of learners (for example a class) and change who is in them.
    #[command(subcommand)]
    Group(GroupCommand),
    /// Make a progress report for one learner, a group, or everyone.
    Report {
        #[arg(long, short, conflicts_with = "group")]
        learner: Option<String>,
        #[arg(long, short)]
        group: Option<String>,
        /// `markdown` or `csv`. Default: from the output file name, else markdown.
        #[arg(long, short)]
        format: Option<String>,
        /// Write to a file instead of the screen.
        #[arg(long, short)]
        output: Option<PathBuf>,
    },
}

#[derive(Debug, Subcommand)]
enum BookCommand {
    /// List all books.
    List,
    /// Show a book's sections and units in order.
    Show {
        book: String,
        /// Also show this learner's state in each unit.
        #[arg(long, short)]
        learner: Option<String>,
    },
}

#[derive(Debug, Clone, Subcommand)]
enum TextbookCommand {
    /// List the rebuilt textbooks.
    List,
    /// Make a first draft of a textbook from a PDF: one page per PDF page.
    /// Needs Poppler (`pdftotext`). Never overwrites an existing textbook.
    Import {
        /// The book's PDF, or a folder of photos of its pages (one photo
        /// per page, in the order of the file names).
        source: PathBuf,
        /// Id for the book: lowercase letters, digits and `-`.
        #[arg(long)]
        id: String,
        /// Title. Default: the PDF's own title, or the id.
        #[arg(long)]
        title: Option<String>,
        /// Subject, as in units: math, physics, …
        #[arg(long)]
        subject: String,
        /// Language of the book, for example sv.
        #[arg(long)]
        language: String,
        /// Grade span, for example 4-6.
        #[arg(long)]
        level: Option<String>,
        /// Also save a picture of every PDF page (needs Poppler's
        /// `pdftoppm`), to compare each page with its original.
        #[arg(long)]
        page_images: bool,
    },
    /// Check a textbook: every source page there, in order, with valid
    /// content. With --source, also check that the PDF is the same file.
    Check {
        id: String,
        /// The source PDF, to compare its fingerprint.
        #[arg(long)]
        source: Option<PathBuf>,
    },
    /// Make the AI Book: the reader (index.html), book.md and book.json, and
    /// the pages of the units added to the book.
    Build {
        id: String,
        /// Folder to write into. Default: `<textbooks>/<id>/aibook`.
        #[arg(long, short)]
        output: Option<PathBuf>,
        /// Also make `book.pdf` from the light reader, with a Chrome,
        /// Chromium or Edge browser on this computer (or the one named by
        /// YAROO_BROWSER).
        #[arg(long)]
        pdf: bool,
    },
}

#[derive(Debug, Subcommand)]
enum TutorCommand {
    /// Learn a unit by chatting with the AI tutor. Its report is kept as a
    /// note for the teacher and never changes progress.
    Start {
        unit: String,
        #[arg(long, short)]
        learner: Option<String>,
        #[command(flatten)]
        server: ServerArgs,
        #[command(flatten)]
        voice: VoiceArgs,
    },
    /// Check that the AI server answers, and list its models.
    Check {
        #[command(flatten)]
        server: ServerArgs,
    },
    /// Read the tutor's notes: suggestions for the teacher, not evidence.
    Notes {
        #[arg(long, short, conflicts_with = "group")]
        learner: Option<String>,
        #[arg(long, short)]
        group: Option<String>,
        /// Also print each conversation.
        #[arg(long)]
        conversation: bool,
    },
}

#[derive(Debug, Subcommand)]
enum VoiceCommand {
    /// Say a test sentence, then (if a listen program is set) listen once.
    Check {
        /// Language to speak and listen in, for example `en`, `sv` or `ar`.
        #[arg(long, default_value = "en")]
        language: String,
        #[command(flatten)]
        voice: VoiceArgs,
    },
}

/// Optional voice. Yaroo runs speech programs installed on this computer.
#[derive(Debug, clap::Args)]
struct VoiceArgs {
    /// Read everything aloud with the speak program.
    #[arg(long)]
    speak: bool,
    /// Let the learner answer by speaking: press Enter without typing.
    #[arg(long)]
    listen: bool,
    /// Program that reads text from standard input aloud. Default: espeak-ng,
    /// espeak, say (macOS) or Windows' own voice, if found.
    #[arg(long, env = "YAROO_SPEAK_COMMAND", value_name = "COMMAND")]
    speak_command: Option<String>,
    /// Program that records one answer and prints the words (for example
    /// whisper.cpp in a small script).
    #[arg(long, env = "YAROO_LISTEN_COMMAND", value_name = "COMMAND")]
    listen_command: Option<String>,
}

impl VoiceArgs {
    fn speak_command(&self) -> Option<String> {
        self.speak_command
            .clone()
            .filter(|c| !c.trim().is_empty())
            .or_else(voice::detect_speak_command)
    }

    fn speaker(&self, language: &str) -> Result<Option<Speaker>> {
        if !self.speak {
            return Ok(None);
        }
        match self.speak_command() {
            Some(command) => Ok(Some(Speaker::new(command, language))),
            None => bail!(
                "--speak needs a speech program. Install espeak-ng (Linux), or set YAROO_SPEAK_COMMAND (see the user guide, \"Voice\")"
            ),
        }
    }

    fn listener(&self, language: &str) -> Result<Option<Listener>> {
        if !self.listen {
            return Ok(None);
        }
        match self
            .listen_command
            .as_deref()
            .filter(|c| !c.trim().is_empty())
        {
            Some(command) => Ok(Some(Listener::new(command, language))),
            None => bail!(
                "--listen needs a listening program: set YAROO_LISTEN_COMMAND (see the user guide, \"Voice\")"
            ),
        }
    }
}

/// Where the AI server is. The key, if one is needed, is read only from the
/// environment variable `YAROO_TUTOR_KEY` and never stored.
#[derive(Debug, clap::Args)]
struct ServerArgs {
    /// Base address of an OpenAI-compatible server. Ollama: http://localhost:11434/v1
    #[arg(long, env = "YAROO_TUTOR_URL", default_value = tutor::DEFAULT_URL)]
    url: String,
    /// Model name. Default: the server's first model.
    #[arg(long, env = "YAROO_TUTOR_MODEL")]
    model: Option<String>,
    /// Allow a server that is not on this computer. The learner's messages
    /// are then sent over the network.
    #[arg(long)]
    allow_remote: bool,
    /// Seconds to wait for one answer.
    #[arg(long, default_value_t = 300)]
    timeout: u64,
}

impl ServerArgs {
    fn endpoint(self) -> Result<Endpoint> {
        let endpoint = Endpoint::new(&self.url)?
            .with_model(self.model)
            .with_key(std::env::var("YAROO_TUTOR_KEY").ok())
            .with_timeout(Duration::from_secs(self.timeout.max(1)));
        if !endpoint.is_local() && !self.allow_remote {
            bail!(
                "{} is not on this computer, so the learner's messages would leave it. If that is intended (for example a school server), add --allow-remote",
                endpoint.url()
            );
        }
        Ok(endpoint)
    }
}

#[derive(Debug, Subcommand)]
enum EditionCommand {
    /// Freeze the unit as it is now, under its version.
    Publish { unit: String },
    /// List published versions of one unit, or of every unit.
    List { unit: Option<String> },
}

#[derive(Debug, Subcommand)]
enum CurriculumCommand {
    /// Find subject codes at Skolverket (needs the internet).
    Subjects {
        /// Only subjects whose name or code contains this text.
        search: Option<String>,
        /// Show every school type, not only compulsory school (GR).
        #[arg(long)]
        all: bool,
    },
    /// Download one subject from Skolverket and keep it for offline use.
    Import {
        /// Subject code, for example GRGRMAT01 (mathematics).
        subject: String,
        /// Read a saved API answer instead of downloading.
        #[arg(long)]
        from_file: Option<PathBuf>,
    },
    /// List imported curricula.
    List,
    /// Show the targets of an imported subject, with their codes.
    Show {
        subject: String,
        /// Only this grade span, for example 4-6.
        #[arg(long)]
        span: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
enum GroupCommand {
    /// Create an empty group.
    Create {
        /// The group's name, as it should be shown, for example "Class 5A".
        name: String,
        /// Choose the id yourself (a-z, 0-9 and `-`).
        #[arg(long)]
        id: Option<String>,
    },
    /// Add learners to a group.
    Add {
        group: String,
        /// One or more learner ids.
        #[arg(required = true)]
        learners: Vec<String>,
    },
    /// Remove learners from a group. Their data is kept.
    Remove {
        group: String,
        #[arg(required = true)]
        learners: Vec<String>,
    },
    /// List groups and their members.
    List,
}

#[derive(Debug, Subcommand)]
enum LearnerCommand {
    /// Add a learner.
    Add {
        /// The learner's name, as it should be shown.
        name: String,
        /// Choose the id yourself (a-z, 0-9 and `-`).
        #[arg(long)]
        id: Option<String>,
        /// The language the learner learns in, for example sv. Suggestions
        /// then come only from lessons in this language.
        #[arg(long)]
        language: Option<String>,
        /// The grade span the learner learns at, for example 4-6 or 7-9.
        /// Suggestions then come only from lessons at this level.
        #[arg(long)]
        level: Option<String>,
    },
    /// List all learners.
    List,
    /// Set the language a learner learns in (`any` for every language).
    Language {
        /// Learner id.
        learner: String,
        /// A language such as sv, ar or en, or `any`.
        language: String,
    },
    /// Set the grade span a learner learns at (`any` for every level).
    Level {
        /// Learner id.
        learner: String,
        /// A grade span such as 4-6 or 7-9, or `any`.
        level: String,
    },
}

#[derive(Debug, Subcommand)]
enum ProgressCommand {
    /// Set a learner's state in a unit (for teachers).
    Set {
        unit: String,
        /// not_started, learning, needs_practice, understood or review_later.
        state: String,
        /// Why the state was set, for example what you observed.
        #[arg(long, default_value = "")]
        note: String,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("yaroo: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    let store = Store::new(&cli.data);
    match cli.command {
        Command::Units { language } => {
            let library = Library::load(&cli.units)?;
            let units: Vec<&Unit> = match &language {
                Some(language) => library.in_language(language),
                None => library.units.iter().collect(),
            };
            if units.is_empty() {
                println!("No units in {}.", cli.units.display());
            }
            for unit in units {
                let level = unit
                    .level
                    .as_deref()
                    .map(|l| format!(" [{l}]"))
                    .unwrap_or_default();
                let version = unit
                    .version
                    .as_deref()
                    .map_or("-".to_owned(), |v| format!("v{v}"));
                println!("{:<36} {version:<7} {}{level}", unit.id, unit.title);
            }
        }
        Command::Show { unit } => {
            let library = Library::load(&cli.units)?;
            let unit = library.find(&unit)?;
            print!("{}", lesson::outline(unit));
        }
        Command::Validate => return validate_library(&cli),
        Command::Curriculum(CurriculumCommand::Subjects { search, all }) => {
            let subjects = skolverket::parse_subject_list(&skolverket::download_subject_list()?)?;
            let search = search.map(|s| s.to_lowercase());
            let mut shown = 0;
            for subject in subjects.iter().filter(|s| {
                (all || s.school_types.iter().any(|t| t == "GR"))
                    && search.as_deref().is_none_or(|q| {
                        s.name.to_lowercase().contains(q) || s.code.to_lowercase().contains(q)
                    })
            }) {
                println!("{:<12} {}", subject.code, subject.name);
                shown += 1;
            }
            if shown == 0 {
                println!("No subject matches. Try a shorter word, or --all for every school type.");
            } else {
                println!("\nImport one with: yaroo curriculum import <code>");
            }
        }
        Command::Curriculum(CurriculumCommand::Import { subject, from_file }) => {
            let (json, url) = match from_file {
                Some(path) => (
                    std::fs::read_to_string(&path)
                        .with_context(|| format!("cannot read {}", path.display()))?,
                    format!("file:{}", path.display()),
                ),
                None => skolverket::download_subject(&subject)?,
            };
            let curriculum = skolverket::parse_subject(&json, &url, &clock::now())?;
            if !curriculum.subject_code.eq_ignore_ascii_case(subject.trim()) {
                bail!(
                    "asked for `{subject}` but the answer is for `{}`",
                    curriculum.subject_code
                );
            }
            let path = CurriculumSet::save(&cli.curriculum, &curriculum)?;
            println!(
                "Imported {} ({}): {} grade span(s), {} target(s).",
                curriculum.subject_name,
                curriculum.subject_code,
                curriculum.spans.len(),
                curriculum.targets().count()
            );
            println!("Saved in {}. It now works offline.", path.display());
            println!("Next: yaroo curriculum show {}", curriculum.subject_code);
        }
        Command::Curriculum(CurriculumCommand::List) => {
            let set = CurriculumSet::load(&cli.curriculum)?;
            if set.curricula.is_empty() {
                println!("No curriculum imported yet. Example: yaroo curriculum import GRGRMAT01");
            }
            for c in &set.curricula {
                let spans: Vec<&str> = c.spans.iter().map(|s| s.span.as_str()).collect();
                println!(
                    "{:<12} {:<28} {:>4} targets  spans {}  (fetched {})",
                    c.subject_code,
                    c.subject_name,
                    c.targets().count(),
                    spans.join(", "),
                    c.fetched_at.get(..10).unwrap_or(&c.fetched_at)
                );
            }
        }
        Command::Curriculum(CurriculumCommand::Show { subject, span }) => {
            let set = CurriculumSet::load(&cli.curriculum)?;
            let c = set.find(&subject)?;
            println!("{} ({}) — {}", c.subject_name, c.subject_code, c.source);
            let mut found = false;
            for s in c
                .spans
                .iter()
                .filter(|s| span.as_deref().is_none_or(|w| s.span == w))
            {
                found = true;
                println!("\nGrade span {}", s.span);
                for area in &s.areas {
                    println!("\n  {}", area.title);
                    for t in &area.targets {
                        println!("    {}\n      {}", t.code, t.text);
                    }
                }
            }
            if !found {
                let spans: Vec<&str> = c.spans.iter().map(|s| s.span.as_str()).collect();
                bail!(
                    "no grade span `{}`; available: {}",
                    span.unwrap_or_default(),
                    spans.join(", ")
                );
            }
        }
        Command::Coverage {
            subject,
            span,
            output,
        } => {
            let library = Library::load(&cli.units)?;
            let set = CurriculumSet::load(&cli.curriculum)?;
            let chosen: Vec<&Curriculum> = match &subject {
                Some(code) => vec![set.find(code)?],
                None => set.curricula.iter().collect(),
            };
            let text = curriculum::coverage_report(&library, &chosen, span.as_deref());
            match output {
                Some(path) => {
                    write_file(&path, &text)?;
                    println!("Wrote {}.", path.display());
                }
                None => print!("{text}"),
            }
        }
        Command::Learner(LearnerCommand::Add {
            name,
            id,
            language,
            level,
        }) => {
            let mut learner = match id {
                Some(id) => store.add_learner_with_id(&name, &id)?,
                None => store.add_learner(&name)?,
            };
            if let Some(language) = &language {
                learner = store.set_learner_language(&learner.id, Some(language))?;
            }
            println!("Added {} (id: {}).", learner.display_name, learner.id);
            if let Some(level) = &level {
                learner = store.set_learner_level(&learner.id, Some(level))?;
            }
            if let Some(language) = &learner.language {
                println!("Lessons in: {language}");
            }
            if let Some(level) = &learner.level {
                println!("Level: {level}");
            }
            println!("Next: yaroo next --learner {}", learner.id);
        }
        Command::Learner(LearnerCommand::List) => {
            let learners = store.learners()?;
            if learners.is_empty() {
                println!("No learners yet. Add one with: yaroo learner add \"Name\"");
            }
            for learner in learners {
                println!(
                    "{:<20} {:<6} {:<6} {}",
                    learner.id,
                    learner.language.as_deref().unwrap_or("any"),
                    learner.level.as_deref().unwrap_or("any"),
                    learner.display_name
                );
            }
        }
        Command::Learner(LearnerCommand::Language { learner, language }) => {
            let language = language.trim();
            let choice = (!language.eq_ignore_ascii_case("any")).then_some(language);
            let learner = store.set_learner_language(&learner, choice)?;
            match &learner.language {
                Some(l) => println!("{} now learns in `{l}`.", learner.display_name),
                None => println!("{} now learns in any language.", learner.display_name),
            }
        }
        Command::Learner(LearnerCommand::Level { learner, level }) => {
            let level = level.trim();
            let choice = (!level.eq_ignore_ascii_case("any")).then_some(level);
            let learner = store.set_learner_level(&learner, choice)?;
            match &learner.level {
                Some(l) => println!("{} now learns at level {l}.", learner.display_name),
                None => println!("{} now learns at any level.", learner.display_name),
            }
        }
        Command::Learn {
            unit,
            learner,
            voice,
        } => {
            let library = Library::load(&cli.units)?;
            let unit = library.find(&unit)?;
            let learner = store.learner(&pick_learner(&store, learner)?)?;
            let progress = store.progress(&learner.id)?;
            let say = Phrases::for_language(&unit.language);
            let mut out = Narrator::new(io::stdout(), voice.speaker(&unit.language)?);
            let mut listener = voice.listener(&unit.language)?;
            let mut no_listening = NoListening;
            let listen: &mut dyn Listen = match &mut listener {
                Some(listener) => listener,
                None => &mut no_listening,
            };
            for missing in unit
                .prerequisites
                .iter()
                .filter(|p| progress.state(p) != State::Understood)
            {
                let name = library.get(missing).map_or(missing.as_str(), |u| &u.title);
                writeln!(out, "{}", fill(say.builds_on, &[&name]))?;
            }
            writeln!(out, "{}", fill(say.hello, &[&learner.display_name]))?;
            let started_at = clock::now();
            let stdin = io::stdin();
            let evidence = lesson::run_with_listener(unit, &mut stdin.lock(), &mut out, listen)?;
            let session = Session {
                learner: learner.id.clone(),
                unit: unit.id.clone(),
                started_at,
                finished_at: clock::now(),
                state: state_from_evidence(&evidence),
                evidence,
                unit_version: unit.version.clone(),
                unit_fingerprint: Some(unit.fingerprint()),
            };
            store.record_session(&session)?;
            writeln!(out, "{}", fill(say.state_now, &[&say.state(session.state)]))?;
            // Suggest a unit in the same language first.
            // Suggest only in the learner's language (or this lesson's), at
            // the learner's level.
            let progress = store.progress(&learner.id)?;
            let mut chooser = learner.clone();
            chooser
                .language
                .get_or_insert_with(|| unit.language.clone());
            if let Some(next) = suggest_next_in(&chooser.suitable(&library), &progress) {
                let what = format!("{} [{}]", next.unit.title, next.unit.id);
                writeln!(out, "{}", fill(say.next, &[&what, &next.why.text(say)]))?;
            }
            out.flush()?;
        }
        Command::Next { learner, book } => {
            let library = Library::load(&cli.units)?;
            let learner = store.learner(&pick_learner(&store, learner)?)?;
            let progress = store.progress(&learner.id)?;
            let shelf = Shelf::load(&cli.books)?;
            let suggestion = match &book {
                Some(id) => suggest_next_in(&shelf.find(id)?.units(&library), &progress),
                None => suggest_next_in(&learner.suitable(&library), &progress),
            };
            match suggestion {
                Some(next) => {
                    println!(
                        "Next for {}: {} — {}",
                        learner.display_name, next.unit.id, next.unit.title
                    );
                    println!("Why: {}.", next.reason());
                    println!(
                        "Start with: yaroo learn {} --learner {}",
                        next.unit.id, learner.id
                    );
                }
                None => println!(
                    "{} understands every unit that is available{}. Well done!",
                    learner.display_name,
                    if book.is_some() { " in this book" } else { "" }
                ),
            }
        }
        Command::Textbook(ref command) => return textbook_command(&cli, command.clone()),
        Command::Book(BookCommand::List) => {
            let library = Library::load(&cli.units)?;
            let shelf = Shelf::load(&cli.books)?;
            if shelf.books.is_empty() {
                println!(
                    "No books in {}. See docs/UNIT_FORMAT.md, section Books.",
                    cli.books.display()
                );
            }
            for book in &shelf.books {
                println!(
                    "{:<28} {} ({} units)",
                    book.id,
                    book.title,
                    book.units(&library).len()
                );
            }
        }
        Command::Book(BookCommand::Show { book, learner }) => {
            let library = Library::load(&cli.units)?;
            let shelf = Shelf::load(&cli.books)?;
            let book = shelf.find(&book)?;
            let progress = match &learner {
                Some(id) => Some(store.progress(&store.learner(id)?.id)?),
                None => None,
            };
            println!("{} ({})", book.title, book.id);
            if let Some(description) = &book.description {
                println!("{}", lesson::plain(description));
            }
            let mut n = 0;
            for section in &book.sections {
                println!("\n{}", section.title);
                for id in &section.units {
                    n += 1;
                    let title = library
                        .get(id)
                        .map_or("(not in the library)", |u| u.title.as_str());
                    match &progress {
                        Some(p) => {
                            println!("  {n:>2}. {:<16} {id:<34} {title}", p.state(id).label())
                        }
                        None => println!("  {n:>2}. {id:<34} {title}"),
                    }
                }
            }
            if let Some(id) = learner {
                println!(
                    "\nNext in this book: yaroo next --book {} --learner {id}",
                    book.id
                );
            }
        }
        Command::Edition(EditionCommand::Publish { unit }) => {
            let library = Library::load(&cli.units)?;
            let unit = library.find(&unit)?;
            let errors: Vec<String> = validate(&library)
                .into_iter()
                .filter(|p| p.level == Level::Error && p.unit == unit.id)
                .map(|p| p.to_string())
                .collect();
            if !errors.is_empty() {
                bail!("fix these errors before publishing:\n{}", errors.join("\n"));
            }
            match Editions::new(&cli.editions).publish(unit)? {
                Published::New(path) => println!(
                    "Published {} version {} (fingerprint {}).\nSaved in {}.",
                    unit.id,
                    unit.version.as_deref().unwrap_or_default(),
                    &unit.fingerprint()[..12],
                    path.display()
                ),
                Published::AlreadyPublished => println!(
                    "Version {} of {} is already published with exactly this content. Nothing to do.",
                    unit.version.as_deref().unwrap_or_default(),
                    unit.id
                ),
            }
        }
        Command::Edition(EditionCommand::List { unit }) => {
            let library = Library::load(&cli.units)?;
            let editions = Editions::new(&cli.editions);
            let ids: Vec<String> = match unit {
                Some(id) => vec![library.find(&id).map_or(id, |u| u.id.clone())],
                None => library.units.iter().map(|u| u.id.clone()).collect(),
            };
            let mut any = false;
            for id in ids {
                let current = library.get(&id).map(|u| u.fingerprint());
                for edition in editions.list(&id)? {
                    any = true;
                    let same = if current.as_deref() == Some(edition.fingerprint.as_str()) {
                        "  (= current file)"
                    } else {
                        ""
                    };
                    println!(
                        "{:<34} v{:<7} {}  published {}{same}",
                        id,
                        edition.version,
                        &edition.fingerprint[..12],
                        edition.published_at.get(..10).unwrap_or_default()
                    );
                }
            }
            if !any {
                println!(
                    "Nothing published yet. Add \"version\": \"1.0\" to a unit, then: yaroo edition publish <unit>"
                );
            }
        }
        Command::Site {
            output,
            title,
            language,
            only,
        } => {
            let library = Library::load(&cli.units)?;
            let shelf = Shelf::load(&cli.books)?;
            let files = match &only {
                Some(only) => site::build_only(only, &title, &library, &shelf),
                None => site::build_in(&language, &title, &library, &shelf),
            };
            let index = site::write(&output, &files)?;
            println!(
                "Wrote {} page(s) to {}. Open {} in any browser; the folder works offline and can be copied or zipped.",
                files.len(),
                output.display(),
                index.display()
            );
        }
        Command::Voice(VoiceCommand::Check { language, voice }) => {
            match voice.speak_command() {
                Some(command) => {
                    println!("Speaking with: {command}");
                    Speaker::new(command, &language).speak("Hello! This is how Yaroo sounds.")?;
                    println!(
                        "Did you hear \"Hello! This is how Yaroo sounds.\"? Then --speak works."
                    );
                }
                None => println!(
                    "No speech program found. Install espeak-ng (Linux), or set YAROO_SPEAK_COMMAND."
                ),
            }
            match voice
                .listen_command
                .as_deref()
                .filter(|c| !c.trim().is_empty())
            {
                Some(command) => {
                    println!("\nListening with: {command}\nSay a few words now.");
                    let heard = Listener::new(command, &language).listen()?;
                    if heard.is_empty() {
                        println!("I heard nothing. Check the microphone and the listen program.");
                    } else {
                        println!("I heard: {heard}\nIf that is right, --listen works.");
                    }
                }
                None => println!(
                    "\nNo listen program set. To answer by speaking, set YAROO_LISTEN_COMMAND."
                ),
            }
        }
        Command::Tutor(TutorCommand::Check { server }) => {
            let endpoint = server.endpoint()?;
            let models = endpoint.models()?;
            println!("The AI server at {} answers.", endpoint.url());
            if models.is_empty() {
                println!("It offers no model yet; load one first.");
            }
            for model in &models {
                println!("  model: {model}");
            }
            if !endpoint.is_local() {
                println!("Note: this server is not on this computer.");
            }
        }
        Command::Tutor(TutorCommand::Start {
            unit,
            learner,
            server,
            voice,
        }) => {
            let library = Library::load(&cli.units)?;
            let unit = library.find(&unit)?;
            let learner = store.learner(&pick_learner(&store, learner)?)?;
            let mut endpoint = server.endpoint()?;
            let say = Phrases::for_language(&unit.language);
            let mut out = Narrator::new(io::stdout(), voice.speaker(&unit.language)?);
            let mut listener = voice.listener(&unit.language)?;
            let mut no_listening = NoListening;
            let listen: &mut dyn Listen = match &mut listener {
                Some(listener) => listener,
                None => &mut no_listening,
            };
            let model = endpoint.choose_model()?;
            writeln!(
                out,
                "{}",
                fill(say.tutor_today, &[&learner.display_name, &model])
            )?;
            writeln!(out, "{}", say.tutor_can_be_wrong)?;
            writeln!(out, "{}", fill(say.tutor_done, &[&tutor::END_COMMAND]))?;
            if listen.available() {
                writeln!(out, "{}", say.tutor_speak)?;
            }
            if !endpoint.is_local() {
                writeln!(out, "{}", fill(say.sent_to, &[&endpoint.url()]))?;
            }
            let started_at = clock::now();
            let stdin = io::stdin();
            let conversation =
                tutor::run_with_listener(unit, &mut endpoint, &mut stdin.lock(), &mut out, listen)?;
            if conversation.learner_messages() == 0 {
                writeln!(out, "{}", say.nothing_said)?;
                out.flush()?;
                return Ok(ExitCode::SUCCESS);
            }
            let note = TutorNote {
                learner: learner.id.clone(),
                unit: unit.id.clone(),
                unit_version: unit.version.clone(),
                unit_fingerprint: unit.fingerprint(),
                model,
                started_at,
                finished_at: clock::now(),
                suggested_state: conversation
                    .report
                    .as_deref()
                    .and_then(tutor::suggested_state),
                messages: conversation.messages,
                report: conversation.report,
            };
            store.record_tutor_note(&note)?;
            let command = format!("`yaroo learn {}`", unit.id);
            writeln!(out, "{}", fill(say.note_saved, &[&command]))?;
            out.flush()?;
        }
        Command::Tutor(TutorCommand::Notes {
            learner,
            group,
            conversation,
        }) => {
            let (_, learners) = select_learners(&store, learner, group)?;
            let mut shown = 0;
            for learner in &learners {
                for note in store.tutor_notes(&learner.id)? {
                    shown += 1;
                    print_tutor_note(learner, &note, conversation);
                }
            }
            if shown == 0 {
                println!("No tutor notes yet. A learner makes one with: yaroo tutor start <unit>");
            } else {
                println!(
                    "Tutor notes are suggestions, not evidence. If you agree, record a state with: yaroo progress set <unit> <state> -l <learner> --note \"...\""
                );
            }
        }
        Command::Progress {
            learner,
            action: None,
        } => {
            let library = Library::load(&cli.units)?;
            let learner = store.learner(&pick_learner(&store, learner)?)?;
            let progress = store.progress(&learner.id)?;
            println!("Progress for {}\n", learner.display_name);
            for unit in &library.units {
                let entry = progress.units.get(&unit.id);
                let state = progress.state(&unit.id);
                let detail = match entry {
                    Some(p) => {
                        let by = match p.source {
                            yaroo::progress::Source::Session => "session",
                            yaroo::progress::Source::Teacher => "teacher",
                        };
                        let note = p
                            .note
                            .as_deref()
                            .map(|n| format!(" — {n}"))
                            .unwrap_or_default();
                        format!(
                            "{} by {by}{note}",
                            p.updated_at.get(..10).unwrap_or(&p.updated_at)
                        )
                    }
                    None => String::new(),
                };
                println!("{:<16} {:<36} {detail}", state.label(), unit.id);
            }
            let waiting = store.pending_reviews(&learner.id)?.len();
            if waiting > 0 {
                println!(
                    "\n{waiting} open answer(s) are waiting for review. Run: yaroo review --learner {}",
                    learner.id
                );
            }
            let notes = store.tutor_notes(&learner.id)?.len();
            if notes > 0 {
                println!(
                    "\n{notes} tutor note(s), not counted as evidence. Read them with: yaroo tutor notes --learner {}",
                    learner.id
                );
            }
        }
        Command::Progress {
            learner,
            action: Some(ProgressCommand::Set { unit, state, note }),
        } => {
            let library = Library::load(&cli.units)?;
            let unit = library.find(&unit)?;
            let Some(state) = State::parse(&state) else {
                bail!(
                    "unknown state `{state}`; use one of: {}",
                    State::ALL.map(State::name).join(", ")
                );
            };
            let learner = pick_learner(&store, learner)?;
            store.set_state(&learner, &unit.id, Override { state, note })?;
            println!("{learner} is now \"{}\" in {}.", state.label(), unit.id);
        }
        Command::Pack { unit, output } => {
            let library = Library::load(&cli.units)?;
            let text = pack::build(library.find(&unit)?);
            match output {
                Some(path) => {
                    write_file(&path, &text)?;
                    println!(
                        "Wrote {}. Paste it into any AI assistant to start the lesson.",
                        path.display()
                    );
                }
                None => print!("{text}"),
            }
        }
        Command::Export { unit, output } => {
            let library = Library::load(&cli.units)?;
            let unit = library.find(&unit)?;
            let path = output.unwrap_or_else(|| PathBuf::from(format!("{}.html", unit.id)));
            write_file(&path, &export::build(unit))?;
            println!(
                "Wrote {}. Open it in any browser; it works without internet.",
                path.display()
            );
        }
        Command::Review {
            learner,
            group,
            list,
        } => {
            let library = Library::load(&cli.units)?;
            let (_, learners) = select_learners(&store, learner, group)?;
            let mut items = Vec::new();
            for learner in &learners {
                items.extend(store.pending_reviews(&learner.id)?);
            }
            if items.is_empty() {
                println!("No open answers are waiting for review.");
            } else if list {
                for item in &items {
                    let answer = item.answer();
                    println!(
                        "{:<14} {:<34} {}",
                        item.session.learner,
                        item.session.unit,
                        lesson::plain(&answer.prompt)
                    );
                }
                println!(
                    "\n{} open answer(s) waiting. Run `yaroo review` to judge them.",
                    items.len()
                );
            } else {
                println!(
                    "{} open answer(s) to review. Type q to stop at any time.",
                    items.len()
                );
                let stdin = io::stdin();
                let summary = review::run(
                    &store,
                    &library,
                    &items,
                    &mut stdin.lock(),
                    &mut io::stdout(),
                )?;
                let left = items.len() - summary.reviewed;
                println!(
                    "\nReviewed {}, skipped {}. {left} still waiting.",
                    summary.reviewed, summary.skipped
                );
            }
        }
        Command::Group(GroupCommand::Create { name, id }) => {
            let group = store.create_group(&name, id.as_deref())?;
            println!("Created {} (id: {}).", group.display_name, group.id);
            println!("Next: yaroo group add {} <learner id> ...", group.id);
        }
        Command::Group(GroupCommand::Add { group, learners }) => {
            let group = store.add_to_group(&group, &learners)?;
            println!(
                "{} now has {} learner(s): {}",
                group.display_name,
                group.members.len(),
                group.members.join(", ")
            );
        }
        Command::Group(GroupCommand::Remove { group, learners }) => {
            let group = store.remove_from_group(&group, &learners)?;
            println!(
                "{} now has {} learner(s).",
                group.display_name,
                group.members.len()
            );
        }
        Command::Group(GroupCommand::List) => {
            let groups = store.groups()?;
            if groups.is_empty() {
                println!("No groups yet. Create one with: yaroo group create \"Class 5A\"");
            }
            for group in groups {
                println!(
                    "{:<16} {:<24} {}",
                    group.id,
                    group.display_name,
                    group.members.join(", ")
                );
            }
        }
        Command::Report {
            learner,
            group,
            format,
            output,
        } => {
            let library = Library::load(&cli.units)?;
            let format = match (&format, &output) {
                (Some(text), _) => Format::parse(text)
                    .with_context(|| format!("unknown format `{text}`; use markdown or csv"))?,
                (None, Some(path)) => Format::from_file_name(&path.to_string_lossy()),
                (None, None) => Format::Markdown,
            };
            let (title, learners) = select_learners(&store, learner, group)?;
            let mut rows = Vec::new();
            for learner in learners {
                let mut waiting = BTreeMap::new();
                for item in store.pending_reviews(&learner.id)? {
                    *waiting.entry(item.session.unit.clone()).or_insert(0) += 1;
                }
                rows.push(LearnerReport {
                    progress: store.progress(&learner.id)?,
                    learner,
                    waiting,
                });
            }
            let text = report::build(&title, &clock::now(), &library, &rows, format);
            match output {
                Some(path) => {
                    write_file(&path, &text)?;
                    println!("Wrote {}.", path.display());
                }
                None => print!("{text}"),
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// The learners a command is about: one learner, the members of a group, or
/// everyone. Also returns a title for reports.
fn select_learners(
    store: &Store,
    learner: Option<String>,
    group: Option<String>,
) -> Result<(String, Vec<Learner>)> {
    if let Some(id) = learner {
        let learner = store.learner(&id)?;
        return Ok((learner.display_name.clone(), vec![learner]));
    }
    if let Some(id) = group {
        let group = store.group(&id)?;
        let learners = group
            .members
            .iter()
            .map(|m| store.learner(m))
            .collect::<Result<Vec<_>>>()?;
        return Ok((group.display_name, learners));
    }
    Ok(("All learners".to_owned(), store.learners()?))
}

fn print_tutor_note(learner: &Learner, note: &TutorNote, conversation: bool) {
    let version = note
        .unit_version
        .as_deref()
        .map(|v| format!(" v{v}"))
        .unwrap_or_default();
    println!(
        "## {} · {}{version} · {} · {}",
        learner.display_name,
        note.unit,
        note.finished_at.get(..10).unwrap_or(&note.finished_at),
        note.model
    );
    if let Some(state) = note.suggested_state {
        println!("Suggested state: {} (not applied)", state.name());
    }
    match &note.report {
        Some(report) => println!("{}\n", report.trim()),
        None => println!("(no report)\n"),
    }
    if conversation {
        for message in &note.messages {
            let who = match message.role {
                tutor::Role::Assistant => "Tutor",
                tutor::Role::User if message.content.starts_with("[Yaroo]") => continue,
                tutor::Role::User => "Learner",
                tutor::Role::System => continue,
            };
            println!("{who}: {}", message.content.trim());
        }
        println!();
    }
}

/// Uses the given learner, or the only learner if there is exactly one.
fn pick_learner(store: &Store, given: Option<String>) -> Result<String> {
    if let Some(id) = given {
        return Ok(id);
    }
    let learners = store.learners()?;
    match learners.as_slice() {
        [only] => Ok(only.id.clone()),
        [] => bail!("there are no learners yet; add one with: yaroo learner add \"Name\""),
        _ => bail!(
            "there are several learners; choose one with --learner ({})",
            learners
                .iter()
                .map(|l| l.id.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn validate_library(cli: &Cli) -> Result<ExitCode> {
    let library = Library::load(&cli.units)?;
    let curricula = CurriculumSet::load(&cli.curriculum)?;
    let shelf = Shelf::load(&cli.books)?;
    let mut problems = validate(&library);
    problems.extend(curriculum::check_refs(&library, &curricula));
    problems.extend(book::validate(&shelf, &library));
    problems.extend(Editions::new(&cli.editions).check_changes(&library)?);
    let errors = problems.iter().filter(|p| p.level == Level::Error).count();
    for problem in &problems {
        eprintln!("{problem}");
    }
    let warnings = problems.len() - errors;
    let summary = format!(
        "{} unit(s) and {} book(s) checked: {errors} error(s), {warnings} warning(s).",
        library.units.len(),
        shelf.books.len()
    );
    if errors > 0 {
        eprintln!("{summary}");
        return Ok(ExitCode::FAILURE);
    }
    println!("{summary}");
    Ok(ExitCode::SUCCESS)
}

fn textbook_command(cli: &Cli, command: TextbookCommand) -> Result<ExitCode> {
    match command {
        TextbookCommand::List => {
            let books = textbook::load_all(&cli.textbooks)?;
            if books.is_empty() {
                println!(
                    "No textbooks in {}. Make one with `yaroo textbook import <file.pdf> --id … --subject … --language …`.",
                    cli.textbooks.display()
                );
            }
            for (_, book) in &books {
                let (checked, total) = book.checked();
                println!(
                    "{:<24} {:<9} {checked:>4}/{total:<4} pages checked  {}",
                    book.id,
                    status_word(book.status),
                    book.title
                );
            }
        }
        TextbookCommand::Import {
            source,
            id,
            title,
            subject,
            language,
            level,
            page_images,
        } => {
            let folder = cli.textbooks.join(&id);
            let path = folder.join(textbook::FILE);
            if path.exists() {
                bail!(
                    "{} already exists. Yaroo never overwrites a textbook, so reviewed work is not lost. \
                     Choose another --id, or move the old folder away first.",
                    path.display()
                );
            }
            let about = About {
                id,
                title,
                subject,
                language,
                level,
            };
            let photos = source.is_dir();
            let book = if photos {
                reconstruct::from_photos(&source, &about, &folder)?
            } else {
                let mut book = reconstruct::from_pdf(&source, &about)?;
                if page_images {
                    reconstruct::add_page_images(&mut book, &source, &folder)?;
                }
                book
            };
            book.save(&path)?;
            let empty = book.pages.iter().filter(|p| p.blocks.is_empty()).count();
            println!(
                "Draft saved: {} ({} pages, {} without text).",
                path.display(),
                book.pages.len(),
                empty
            );
            if photos {
                println!(
                    "Next: write each page's text from its photo (the photo is the reference), \
                     note what you cannot read in \"to_check\", set \"checked\": true, \
                     then run `yaroo textbook check {}`.",
                    book.id
                );
            } else {
                println!(
                    "Next: compare each page with the PDF, mark headings, exercises and figures, \
                     set \"checked\": true, then run `yaroo textbook check {}`.",
                    book.id
                );
            }
        }
        TextbookCommand::Check { id, source } => {
            let (path, book) = textbook::find(&cli.textbooks, &id)?;
            let library = Library::load(&cli.units)?;
            let mut problems = book.check(Some(&library));
            for image in book.missing_images(path.parent().unwrap_or(Path::new("."))) {
                problems.push(textbook::Problem {
                    error: true,
                    message: format!("picture `{image}` is not in the book's folder"),
                });
            }
            let to_check: usize = book.pages.iter().map(|p| p.to_check.len()).sum();
            if to_check > 0 {
                problems.push(textbook::Problem {
                    error: false,
                    message: format!(
                        "{to_check} place(s) still marked to check against the original"
                    ),
                });
            }
            if let Some(source) = source {
                let sha = reconstruct::file_sha256(&source)?;
                match &book.source.sha256 {
                    Some(expected) if *expected != sha => problems.push(textbook::Problem {
                        error: true,
                        message: format!(
                            "{} is not the source this book was rebuilt from (fingerprint differs)",
                            source.display()
                        ),
                    }),
                    Some(_) => println!("Source file: same fingerprint."),
                    None => problems.push(textbook::Problem {
                        error: false,
                        message: "the book has no source fingerprint to compare".into(),
                    }),
                }
            }
            let errors = problems.iter().filter(|p| p.error).count();
            for problem in &problems {
                let kind = if problem.error { "error" } else { "warning" };
                eprintln!("{kind}: {}", problem.message);
            }
            let (checked, total) = book.checked();
            let summary = format!(
                "{}: {} pages, {checked} checked, status {}: {errors} error(s), {} warning(s).",
                book.id,
                total,
                status_word(book.status),
                problems.len() - errors
            );
            if errors > 0 {
                eprintln!("{summary}");
                return Ok(ExitCode::FAILURE);
            }
            println!("{summary}");
        }
        TextbookCommand::Build { id, output, pdf } => {
            let (path, book) = textbook::find(&cli.textbooks, &id)?;
            let library = Library::load(&cli.units)?;
            let errors: Vec<_> = book
                .check(Some(&library))
                .into_iter()
                .filter(|p| p.error)
                .collect();
            if !errors.is_empty() {
                for problem in &errors {
                    eprintln!("error: {}", problem.message);
                }
                bail!("fix the errors first (`yaroo textbook check {id}`)");
            }
            let folder = output.unwrap_or_else(|| {
                path.parent()
                    .map_or_else(|| PathBuf::from("aibook"), |p| p.join("aibook"))
            });
            let book_folder = path.parent().unwrap_or(Path::new("."));
            let written = aibook::write(&book, &library, book_folder, &folder)?;
            println!(
                "Wrote {written} file(s) to {}. Open {} in any browser; it works offline.",
                folder.display(),
                folder.join("index.html").display()
            );
            if folder.join("review.html").exists() {
                println!(
                    "To check the book against its original pages, open {}.",
                    folder.join("review.html").display()
                );
            }
            if pdf {
                let out = folder.join("book.pdf");
                aibook::pdf(&folder.join("index.html"), &out)?;
                let size = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
                println!("Wrote {} ({} kB).", out.display(), size.div_ceil(1000));
            } else {
                println!("Add --pdf for a PDF, or print the reader and choose \"Save as PDF\".");
            }
            if book.status == Status::Draft {
                println!("The book is still a draft: the reader says so on its cover.");
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn status_word(status: Status) -> &'static str {
    match status {
        Status::Draft => "draft",
        Status::Reviewed => "reviewed",
    }
}

fn write_file(path: &Path, text: &str) -> Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("cannot create {}", parent.display()))?;
    }
    std::fs::write(path, text).with_context(|| format!("cannot write {}", path.display()))
}

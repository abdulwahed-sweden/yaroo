//! The `yaroo` command.

use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};

use yaroo::progress::{Override, Session, State, state_from_evidence, suggest_next};
use yaroo::store::Store;
use yaroo::unit::{Level, Library, validate};
use yaroo::{clock, export, lesson, pack};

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
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// List the units in the library.
    Units,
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
    },
    /// Suggest what a learner should learn next.
    Next {
        #[arg(long, short)]
        learner: Option<String>,
    },
    /// Show a learner's progress, or set a state by hand.
    Progress {
        #[arg(long, short)]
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
    },
    /// List all learners.
    List,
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
        Command::Units => {
            let library = Library::load(&cli.units)?;
            if library.units.is_empty() {
                println!("No units in {}.", cli.units.display());
            }
            for unit in &library.units {
                let level = unit
                    .level
                    .as_deref()
                    .map(|l| format!(" [{l}]"))
                    .unwrap_or_default();
                println!("{:<36} {}{level}", unit.id, unit.title);
            }
        }
        Command::Show { unit } => {
            let library = Library::load(&cli.units)?;
            let unit = library.find(&unit)?;
            print!("{}", lesson::outline(unit));
        }
        Command::Validate => return validate_library(&cli.units),
        Command::Learner(LearnerCommand::Add { name, id }) => {
            let learner = match id {
                Some(id) => store.add_learner_with_id(&name, &id)?,
                None => store.add_learner(&name)?,
            };
            println!("Added {} (id: {}).", learner.display_name, learner.id);
            println!("Next: yaroo next --learner {}", learner.id);
        }
        Command::Learner(LearnerCommand::List) => {
            let learners = store.learners()?;
            if learners.is_empty() {
                println!("No learners yet. Add one with: yaroo learner add \"Name\"");
            }
            for learner in learners {
                println!("{:<20} {}", learner.id, learner.display_name);
            }
        }
        Command::Learn { unit, learner } => {
            let library = Library::load(&cli.units)?;
            let unit = library.find(&unit)?;
            let learner = store.learner(&pick_learner(&store, learner)?)?;
            let progress = store.progress(&learner.id)?;
            for missing in unit
                .prerequisites
                .iter()
                .filter(|p| progress.state(p) != State::Understood)
            {
                println!(
                    "Note: this unit builds on `{missing}`, which is not marked as understood yet."
                );
            }
            println!("Hello {}!", learner.display_name);
            let started_at = clock::now();
            let stdin = io::stdin();
            let evidence = lesson::run(unit, &mut stdin.lock(), &mut io::stdout())?;
            let session = Session {
                learner: learner.id.clone(),
                unit: unit.id.clone(),
                started_at,
                finished_at: clock::now(),
                state: state_from_evidence(&evidence),
                evidence,
            };
            store.record_session(&session)?;
            println!("Your state in this unit is now: {}.", session.state);
            if let Some(next) = suggest_next(&library, &store.progress(&learner.id)?) {
                println!("Next suggestion: {} ({}).", next.unit.id, next.reason);
            }
        }
        Command::Next { learner } => {
            let library = Library::load(&cli.units)?;
            let learner = store.learner(&pick_learner(&store, learner)?)?;
            match suggest_next(&library, &store.progress(&learner.id)?) {
                Some(next) => {
                    println!(
                        "Next for {}: {} — {}",
                        learner.display_name, next.unit.id, next.unit.title
                    );
                    println!("Why: {}.", next.reason);
                    println!(
                        "Start with: yaroo learn {} --learner {}",
                        next.unit.id, learner.id
                    );
                }
                None => println!(
                    "{} understands every unit that is available. Well done!",
                    learner.display_name
                ),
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
            let review = store
                .sessions(&learner.id)?
                .iter()
                .flat_map(|s| s.evidence.iter())
                .filter(|a| a.verdict == yaroo::answer::Verdict::NeedsReview)
                .count();
            if review > 0 {
                println!(
                    "\n{review} open answer(s) are saved in {} for a teacher to read.",
                    store.root().join("sessions").join(&learner.id).display()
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
    }
    Ok(ExitCode::SUCCESS)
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

fn validate_library(dir: &Path) -> Result<ExitCode> {
    let library = Library::load(dir)?;
    let problems = validate(&library);
    let errors = problems.iter().filter(|p| p.level == Level::Error).count();
    for problem in &problems {
        eprintln!("{problem}");
    }
    let warnings = problems.len() - errors;
    let summary = format!(
        "{} unit(s) checked: {errors} error(s), {warnings} warning(s).",
        library.units.len()
    );
    if errors > 0 {
        eprintln!("{summary}");
        return Ok(ExitCode::FAILURE);
    }
    println!("{summary}");
    Ok(ExitCode::SUCCESS)
}

fn write_file(path: &Path, text: &str) -> Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("cannot create {}", parent.display()))?;
    }
    std::fs::write(path, text).with_context(|| format!("cannot write {}", path.display()))
}

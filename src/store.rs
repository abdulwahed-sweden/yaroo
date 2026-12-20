//! The data folder: plain JSON files that a person can open and read.
//!
//! ```text
//! yaroo-data/
//!   learners/<learner>.json          who the learner is
//!   progress/<learner>.json          the learner's state in each unit
//!   sessions/<learner>/<time>-<unit>.json   one file per recorded session
//! ```

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::clock;
use crate::progress::{Learner, Override, Progress, Session, learner_id_from_name};

/// The data folder.
#[derive(Debug, Clone)]
pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn learner_path(&self, id: &str) -> PathBuf {
        self.root.join("learners").join(format!("{id}.json"))
    }

    fn progress_path(&self, id: &str) -> PathBuf {
        self.root.join("progress").join(format!("{id}.json"))
    }

    fn sessions_dir(&self, id: &str) -> PathBuf {
        self.root.join("sessions").join(id)
    }

    /// Adds a learner. The id is made from the display name.
    pub fn add_learner(&self, display_name: &str) -> Result<Learner> {
        let display_name = display_name.trim();
        let Some(id) = learner_id_from_name(display_name) else {
            bail!(
                "cannot make an id from `{display_name}`; give a name with at least one Latin letter or digit, for example `--id sara`"
            );
        };
        self.add_learner_with_id(display_name, &id)
    }

    /// Adds a learner with a chosen id.
    pub fn add_learner_with_id(&self, display_name: &str, id: &str) -> Result<Learner> {
        if learner_id_from_name(id).as_deref() != Some(id) {
            bail!("a learner id may contain only a-z, 0-9 and `-`, for example `sara` or `ali-2`");
        }
        if display_name.trim().is_empty() {
            bail!("the learner's name must not be empty");
        }
        if self.learner_path(id).exists() {
            bail!("a learner with id `{id}` already exists; choose another with --id");
        }
        let learner = Learner {
            id: id.to_owned(),
            display_name: display_name.trim().to_owned(),
            created_at: clock::now(),
        };
        write_json(&self.learner_path(id), &learner)?;
        Ok(learner)
    }

    pub fn learner(&self, id: &str) -> Result<Learner> {
        let path = self.learner_path(id);
        if !path.exists() {
            bail!("no learner with id `{id}` (run `yaroo learner list` to see them)");
        }
        read_json(&path)
    }

    /// All learners, sorted by id.
    pub fn learners(&self) -> Result<Vec<Learner>> {
        let dir = self.root.join("learners");
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut learners = Vec::new();
        for entry in fs::read_dir(&dir).with_context(|| format!("cannot read {}", dir.display()))? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "json") {
                learners.push(read_json::<Learner>(&path)?);
            }
        }
        learners.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(learners)
    }

    pub fn progress(&self, learner: &str) -> Result<Progress> {
        let path = self.progress_path(learner);
        if path.exists() {
            read_json(&path)
        } else {
            Ok(Progress::default())
        }
    }

    /// Saves a session and updates the learner's progress.
    pub fn record_session(&self, session: &Session) -> Result<PathBuf> {
        self.learner(&session.learner)?;
        let stamp = session.finished_at.replace([':', '-'], "");
        let path = self
            .sessions_dir(&session.learner)
            .join(format!("{stamp}-{}.json", session.unit));
        write_json(&path, session)?;
        let mut progress = self.progress(&session.learner)?;
        progress.apply_session(session);
        write_json(&self.progress_path(&session.learner), &progress)?;
        Ok(path)
    }

    /// Sets a learner's state in a unit by hand.
    pub fn set_state(&self, learner: &str, unit: &str, change: Override) -> Result<()> {
        self.learner(learner)?;
        let mut progress = self.progress(learner)?;
        progress.apply_override(unit, change, clock::now());
        write_json(&self.progress_path(learner), &progress)
    }

    /// All sessions of a learner, oldest first.
    pub fn sessions(&self, learner: &str) -> Result<Vec<Session>> {
        let dir = self.sessions_dir(learner);
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut paths: Vec<PathBuf> = fs::read_dir(&dir)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .collect();
        paths.sort();
        paths.iter().map(|p| read_json(p)).collect()
    }
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let text =
        fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
    serde_json::from_str(&text)
        .with_context(|| format!("{} is damaged or not Yaroo data", path.display()))
}

/// Writes through a temporary file so a crash never leaves half a file.
fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("cannot create {}", parent.display()))?;
    }
    let mut text = serde_json::to_string_pretty(value)?;
    text.push('\n');
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, text).with_context(|| format!("cannot write {}", temporary.display()))?;
    fs::rename(&temporary, path).with_context(|| format!("cannot write {}", path.display()))
}

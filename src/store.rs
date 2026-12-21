//! The data folder: plain JSON files that a person can open and read.
//!
//! ```text
//! yaroo-data/
//!   learners/<learner>.json          who the learner is
//!   progress/<learner>.json          the learner's state in each unit
//!   sessions/<learner>/<time>-<unit>.json   one file per recorded session
//!   groups/<group>.json              a named list of learner ids
//!   tutor/<learner>/<time>-<unit>.json      one AI tutor note (never evidence)
//! ```

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::answer::Verdict;
use crate::clock;
use crate::progress::{
    AnswerRecord, Group, Learner, Override, Progress, Review, Session, Source, State,
    learner_id_from_name, state_from_evidence,
};
use crate::tutor::TutorNote;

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
            language: None,
            level: None,
        };
        write_json(&self.learner_path(id), &learner)?;
        Ok(learner)
    }

    /// Sets the language a learner learns in (`None` for any language).
    pub fn set_learner_language(&self, id: &str, language: Option<&str>) -> Result<Learner> {
        let mut learner = self.learner(id)?;
        learner.language = language.map(|l| l.trim().to_lowercase());
        write_json(&self.learner_path(id), &learner)?;
        Ok(learner)
    }

    /// Sets the grade span a learner learns at (`None` for any level).
    pub fn set_learner_level(&self, id: &str, level: Option<&str>) -> Result<Learner> {
        let mut learner = self.learner(id)?;
        learner.level = level.map(|l| l.trim().replace(['–', '—'], "-"));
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
        Ok(self
            .sessions_with_paths(learner)?
            .into_iter()
            .map(|(_, session)| session)
            .collect())
    }

    /// All sessions of a learner with the file each was read from, oldest
    /// first.
    pub fn sessions_with_paths(&self, learner: &str) -> Result<Vec<(PathBuf, Session)>> {
        let dir = self.sessions_dir(learner);
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut paths: Vec<PathBuf> = fs::read_dir(&dir)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .collect();
        paths.sort();
        paths
            .into_iter()
            .map(|path| read_json(&path).map(|session| (path, session)))
            .collect()
    }

    fn tutor_dir(&self, id: &str) -> PathBuf {
        self.root.join("tutor").join(id)
    }

    /// Saves a tutor note. Progress is not touched: a note is never evidence.
    pub fn record_tutor_note(&self, note: &TutorNote) -> Result<PathBuf> {
        self.learner(&note.learner)?;
        let stamp = note.finished_at.replace([':', '-'], "");
        let path = self
            .tutor_dir(&note.learner)
            .join(format!("{stamp}-{}.json", note.unit));
        write_json(&path, note)?;
        Ok(path)
    }

    /// All tutor notes of a learner, oldest first.
    pub fn tutor_notes(&self, learner: &str) -> Result<Vec<TutorNote>> {
        let dir = self.tutor_dir(learner);
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut paths: Vec<PathBuf> = fs::read_dir(&dir)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .collect();
        paths.sort();
        paths.iter().map(|path| read_json(path)).collect()
    }

    /// Open answers of a learner that no teacher has judged yet, oldest first.
    pub fn pending_reviews(&self, learner: &str) -> Result<Vec<PendingReview>> {
        let mut pending = Vec::new();
        for (path, session) in self.sessions_with_paths(learner)? {
            for (index, answer) in session.evidence.iter().enumerate() {
                if answer.awaits_review() {
                    pending.push(PendingReview {
                        path: path.clone(),
                        index,
                        session: session.clone(),
                    });
                }
            }
        }
        Ok(pending)
    }

    /// Records a teacher's judgement of one open answer. The session's state
    /// is computed again; if that session is the latest word on the unit, the
    /// learner's progress follows. A teacher override is never replaced.
    pub fn apply_review(
        &self,
        item: &PendingReview,
        verdict: Verdict,
        note: &str,
    ) -> Result<ReviewOutcome> {
        if !matches!(verdict, Verdict::Correct | Verdict::Incorrect) {
            bail!("a review must be `correct` or `incorrect`");
        }
        let mut session: Session = read_json(&item.path)?;
        let Some(answer) = session.evidence.get_mut(item.index) else {
            bail!(
                "{} has no answer number {}",
                item.path.display(),
                item.index + 1
            );
        };
        if !answer.awaits_review() {
            bail!("this answer has already been reviewed");
        }
        answer.review = Some(Review {
            verdict,
            note: (!note.trim().is_empty()).then(|| note.trim().to_owned()),
            reviewed_at: clock::now(),
        });
        session.state = state_from_evidence(&session.evidence);
        write_json(&item.path, &session)?;

        let mut progress = self.progress(&session.learner)?;
        let progress_updated = match progress.units.get_mut(&session.unit) {
            Some(entry)
                if entry.source == Source::Session && entry.updated_at == session.finished_at =>
            {
                entry.state = session.state;
                true
            }
            _ => false,
        };
        if progress_updated {
            write_json(&self.progress_path(&session.learner), &progress)?;
        }
        Ok(ReviewOutcome {
            session_state: session.state,
            progress_updated,
        })
    }

    fn group_path(&self, id: &str) -> PathBuf {
        self.root.join("groups").join(format!("{id}.json"))
    }

    /// Creates an empty group. The id is made from the name unless given.
    pub fn create_group(&self, display_name: &str, id: Option<&str>) -> Result<Group> {
        let display_name = display_name.trim();
        if display_name.is_empty() {
            bail!("the group's name must not be empty");
        }
        let id = match id {
            Some(id) => id.to_owned(),
            None => learner_id_from_name(display_name).with_context(|| {
                format!("cannot make an id from `{display_name}`; add one with --id, for example `--id class-5a`")
            })?,
        };
        if learner_id_from_name(&id).as_deref() != Some(id.as_str()) {
            bail!("a group id may contain only a-z, 0-9 and `-`, for example `class-5a`");
        }
        if self.group_path(&id).exists() {
            bail!("a group with id `{id}` already exists; choose another with --id");
        }
        let group = Group {
            id: id.clone(),
            display_name: display_name.to_owned(),
            members: Vec::new(),
            created_at: clock::now(),
        };
        write_json(&self.group_path(&id), &group)?;
        Ok(group)
    }

    pub fn group(&self, id: &str) -> Result<Group> {
        let path = self.group_path(id);
        if !path.exists() {
            bail!("no group with id `{id}` (run `yaroo group list` to see them)");
        }
        read_json(&path)
    }

    /// All groups, sorted by id.
    pub fn groups(&self) -> Result<Vec<Group>> {
        let dir = self.root.join("groups");
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut groups = Vec::new();
        for entry in fs::read_dir(&dir)? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "json") {
                groups.push(read_json::<Group>(&path)?);
            }
        }
        groups.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(groups)
    }

    /// Adds learners to a group. Learners already in it are left as they are.
    pub fn add_to_group(&self, group: &str, learners: &[String]) -> Result<Group> {
        let mut group = self.group(group)?;
        for learner in learners {
            self.learner(learner)?;
            if !group.members.contains(learner) {
                group.members.push(learner.clone());
            }
        }
        group.members.sort();
        write_json(&self.group_path(&group.id), &group)?;
        Ok(group)
    }

    /// Removes learners from a group. Their data is kept.
    pub fn remove_from_group(&self, group: &str, learners: &[String]) -> Result<Group> {
        let mut group = self.group(group)?;
        for learner in learners {
            if !group.members.contains(learner) {
                bail!("`{learner}` is not in the group `{}`", group.id);
            }
        }
        group.members.retain(|m| !learners.contains(m));
        write_json(&self.group_path(&group.id), &group)?;
        Ok(group)
    }
}

/// An open answer waiting for a teacher, and where it is stored.
#[derive(Debug, Clone, PartialEq)]
pub struct PendingReview {
    pub path: PathBuf,
    /// Position of the answer in the session's evidence.
    pub index: usize,
    pub session: Session,
}

impl PendingReview {
    pub fn answer(&self) -> &AnswerRecord {
        &self.session.evidence[self.index]
    }
}

/// What a review changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReviewOutcome {
    /// The session's state after the review.
    pub session_state: State,
    /// Whether the learner's current state in the unit changed with it.
    pub progress_updated: bool,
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

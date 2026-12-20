//! Editions: frozen, published versions of a unit.
//!
//! Publishing copies the unit, as it is now, into the `editions/` folder
//! together with its version and fingerprint:
//!
//! ```text
//! editions/math.fractions.equivalent/1.0.json
//! ```
//!
//! An edition never changes. Publishing the same version again with other
//! content is refused: the author raises the version instead. Sessions record
//! the version and fingerprint they were made with, so a teacher can always
//! tell which content a learner saw.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::clock;
use crate::unit::{Level, Library, Problem, Unit, compare_versions};

/// One published version of a unit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edition {
    pub unit_id: String,
    pub version: String,
    /// SHA-256 of the unit's content ([`Unit::fingerprint`]).
    pub fingerprint: String,
    pub published_at: String,
    /// The unit exactly as it was published.
    pub unit: Unit,
}

/// What publishing did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Published {
    /// A new edition was written to this file.
    New(PathBuf),
    /// This version was already published with the same content.
    AlreadyPublished,
}

/// The editions folder (default `editions/`).
#[derive(Debug, Clone)]
pub struct Editions {
    root: PathBuf,
}

impl Editions {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn path(&self, unit: &str, version: &str) -> PathBuf {
        self.root.join(unit).join(format!("{version}.json"))
    }

    /// Publishes a unit as it is now. The unit must have a `version`.
    pub fn publish(&self, unit: &Unit) -> Result<Published> {
        let Some(version) = &unit.version else {
            bail!(
                "`{}` has no version. Add a line like \"version\": \"1.0\" to the unit file, then publish again",
                unit.id
            );
        };
        let fingerprint = unit.fingerprint();
        let path = self.path(&unit.id, version);
        if path.exists() {
            let existing = read(&path)?;
            if existing.fingerprint == fingerprint {
                return Ok(Published::AlreadyPublished);
            }
            bail!(
                "version {version} of `{}` is already published with other content. Raise the version in the unit file (for example to {}), then publish again",
                unit.id,
                next_version(version)
            );
        }
        if let Some(latest) = self.list(&unit.id)?.last() {
            if compare_versions(version, &latest.version).is_lt() {
                bail!(
                    "version {version} is older than the latest published version {}; use a higher version",
                    latest.version
                );
            }
        }
        let edition = Edition {
            unit_id: unit.id.clone(),
            version: version.clone(),
            fingerprint,
            published_at: clock::now(),
            unit: unit.clone(),
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("cannot create {}", parent.display()))?;
        }
        let mut text = serde_json::to_string_pretty(&edition)?;
        text.push('\n');
        fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))?;
        Ok(Published::New(path))
    }

    /// The published editions of one unit, oldest version first.
    pub fn list(&self, unit: &str) -> Result<Vec<Edition>> {
        let dir = self.root.join(unit);
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut editions = Vec::new();
        for entry in fs::read_dir(&dir).with_context(|| format!("cannot read {}", dir.display()))? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "json") {
                editions.push(read(&path)?);
            }
        }
        editions.sort_by(|a, b| compare_versions(&a.version, &b.version));
        Ok(editions)
    }

    /// One published edition.
    pub fn get(&self, unit: &str, version: &str) -> Result<Edition> {
        let path = self.path(unit, version);
        if !path.exists() {
            bail!("`{unit}` has no published version {version} (run `yaroo edition list {unit}`)");
        }
        read(&path)
    }

    /// Warns about units whose content changed after their current version
    /// was published.
    pub fn check_changes(&self, library: &Library) -> Result<Vec<Problem>> {
        let mut problems = Vec::new();
        for unit in &library.units {
            let Some(version) = &unit.version else {
                continue;
            };
            let path = self.path(&unit.id, version);
            if !path.exists() {
                continue;
            }
            if read(&path)?.fingerprint != unit.fingerprint() {
                problems.push(Problem {
                    level: Level::Warning,
                    unit: unit.id.clone(),
                    message: format!(
                        "the content changed after version {version} was published; raise the version before publishing again"
                    ),
                });
            }
        }
        Ok(problems)
    }
}

fn read(path: &Path) -> Result<Edition> {
    let text =
        fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
    serde_json::from_str(&text)
        .with_context(|| format!("{} is not a valid edition", path.display()))
}

/// Suggests the next version by raising the last number: `1.0` → `1.1`.
pub fn next_version(version: &str) -> String {
    let mut parts: Vec<u64> = version.split('.').map(|p| p.parse().unwrap_or(0)).collect();
    if let Some(last) = parts.last_mut() {
        *last += 1;
    }
    parts
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(".")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_versions() {
        assert_eq!(next_version("1.0"), "1.1");
        assert_eq!(next_version("2"), "3");
        assert_eq!(next_version("1.2.9"), "1.2.10");
    }
}

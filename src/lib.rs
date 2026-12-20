//! # Yaroo
//!
//! A simple, offline-first learning tool: write a lesson once, learn it
//! anywhere, remember what was understood.
//!
//! | Module | What it holds |
//! | :-- | :-- |
//! | [`unit`] | The lesson format, the library and validation |
//! | [`answer`] | Answer keys, checking and fraction diagnosis |
//! | [`progress`] | Learners, states, sessions and next-step suggestions |
//! | [`store`] | The data folder of plain JSON files |
//! | [`lesson`] | The interactive terminal lesson |
//! | [`pack`] | Lesson packs for any AI assistant |
//! | [`export`] | Offline single-file HTML pages |
//! | [`clock`] | Timestamps |
//!
//! The design is described in `docs/ARCHITECTURE.md`.

pub mod answer;
pub mod clock;
pub mod export;
pub mod lesson;
pub mod pack;
pub mod progress;
pub mod store;
pub mod unit;

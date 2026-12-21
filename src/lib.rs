//! # Yaroo
//!
//! A simple, offline-first learning tool: write a lesson once, learn it
//! anywhere, remember what was understood.
//!
//! | Module | What it holds |
//! | :-- | :-- |
//! | [`unit`] | The lesson format, the library, validation and fingerprints |
//! | [`book`] | Books: ordered collections of units |
//! | [`edition`] | Published, frozen versions of units |
//! | [`answer`] | Answer keys, checking and fraction diagnosis |
//! | [`progress`] | Learners, groups, states, sessions and next-step suggestions |
//! | [`store`] | The data folder of plain JSON files |
//! | [`phrases`] | The words of the learner's interface in each language |
//! | [`lesson`] | The interactive terminal lesson |
//! | [`review`] | The teacher's review of open answers |
//! | [`report`] | Progress reports as Markdown or CSV |
//! | [`pack`] | Lesson packs for any AI assistant |
//! | [`figure`] | Figures in lessons: number lines, fraction bars, steps, circuits |
//! | [`export`] | Offline single-file HTML pages |
//! | [`site`] | The whole library as an offline HTML site |
//! | [`notation`] | Math in a textbook's text: fractions, powers, roots |
//! | [`textbook`] | Textbooks rebuilt from their source, page by page, and their checks |
//! | [`reconstruct`] | A first draft of a textbook from its PDF |
//! | [`aibook`] | The AI Book: the reader, Markdown and JSON of a rebuilt textbook |
//! | [`curriculum`] | Official curricula (Skolverket), reference checks and coverage |
//! | [`tutor`] | The optional AI tutor on a local server, and its notes |
//! | [`voice`] | Optional speaking and listening through programs on this computer |
//! | [`clock`] | Timestamps |
//!
//! The design is described in `docs/ARCHITECTURE.md`.

pub mod aibook;
pub mod answer;
pub mod book;
pub mod clock;
pub mod curriculum;
pub mod edition;
pub mod export;
pub mod figure;
pub mod lesson;
pub mod notation;
pub mod pack;
pub mod phrases;
pub mod progress;
pub mod reconstruct;
pub mod report;
pub mod review;
pub mod site;
pub mod store;
pub mod textbook;
pub mod tutor;
pub mod unit;
pub mod voice;

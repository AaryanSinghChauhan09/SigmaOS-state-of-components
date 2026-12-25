//! SigmaOS-state-of-components — fleet health & parity-gap dashboard.
//!
//! Reads a `COMPONENTS.toml` registry plus a published-repo list and
//! produces a truthful fleet report: status histogram, publish backlog
//! (implemented but not on GitHub), registry drift (published but still
//! marked planned), actionable planned components, archived entries,
//! and dangling consolidations.
//!
//! Offline-first: no network or `gh` calls — supply the published list
//! as a file (e.g. `gh repo list --limit 10000 --json name -q '.[].name'`).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod model;
pub mod report;

pub use model::{load_published, load_registry, ComponentRecord, LoadError, Registry};
pub use report::{build, render_json, render_text, FleetReport};

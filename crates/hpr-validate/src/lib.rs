//! The validation harness: case files, oracle references, metrics and reports.
//!
//! [Accuracy][guide-accuracy] gives every validation result. [Checking a claim][guide-claim]
//! traces a number to its source, its test and its validation.
//!
//! [guide-accuracy]: https://hpr.fusionspace.co/accuracy.html
//! [guide-claim]: https://hpr.fusionspace.co/checking-a-claim.html
//! [lessons]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/loft-lessons.md
//! [validation]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/VALIDATION.md
//! [adr-015]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-015-the-validation-harness-cases-references-tolerances-and-reports-2026-09-17
//!
//! A case ([`Case`]) is a TOML file under `validation/cases/`. It says what to fly, how, and which
//! metrics to compare against which reference, each with its own tolerance. A reference
//! ([`Reference`]) is a JSON file under `validation/fixtures/`, written by a generator script
//! under `validation/oracles/`. It carries the oracle's name, the command that produced it and a
//! source for every value. Running a case gives a [`Comparison`] per metric, and the run gives a
//! [`Report`] in Markdown and JSON.
//!
//! Five [lessons from Loft][lessons], mistakes found in the project that came before hpr-sim,
//! shape the rules:
//!
//! - An oracle's inputs come from the case file, never from hpr's own output.
//! - A reference is never regenerated to make a comparison pass. It moves only when its generator
//!   runs, which is a separate, deliberate step.
//! - Every reference value carries provenance, so no number is a hand-written "stored result".
//! - The cases that must run are locked, so a suite that silently skips one fails instead of
//!   reporting green.
//! - Every metric a case reports has a tolerance; nothing is "ungated".
//!
//! The method is in [the validation plan][validation], and the design in [the decision record on
//! the validation harness][adr-015].

#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the validation harness reads case and reference files; it is not part of the pure core"
)]

pub mod asymmetry;
pub mod case;
pub mod census;
pub mod committed;
pub mod flight_metrics;
pub mod flutter;
pub mod metrics;
pub mod report;
pub mod rocketpy;
pub mod run;
pub mod summary;
pub mod tip_off;

pub use case::{Case, CaseLock, DragMode, Metric, Tolerance, committed_cases};
pub use metrics::{Measured, Reference, ReferenceValue};
pub use report::{Comparison, Gap, NotReproduced, Report, Source, Verdict};
pub use run::{CaseRun, ValidateError, run_case, run_lock};

pub mod apogee_ranges;
pub mod benchmark;
pub mod correction;
pub mod data_uncertainty;
pub mod descent_wind;
pub mod input_uncertainty;
pub mod known_issues;
pub mod large_angles;
pub mod mapleaf;
pub mod openrocket;
pub mod predicted_first;
pub mod public_predictions;
pub mod real_flight;
#[cfg(test)]
mod tests;
pub mod validation_uncertainty;

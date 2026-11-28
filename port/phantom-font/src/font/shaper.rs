// SPDX-License-Identifier: MIT
// Upstream: src/font/shape.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Shaper implementations and the shared run iterator.

pub mod feature;
pub mod noop;
pub mod run;
pub mod cache;
pub mod harfbuzz;
pub mod coretext;
pub mod web_canvas;

pub use cache::Cache;
pub use feature::{Feature, FeatureList};
pub use harfbuzz::Shaper;
pub use run::{RunIterator, TextRun};

pub const default_features: [Feature; 1] = feature::default_features;


//! Complete integration-test target preserving each existing source as a module.
//!
//! The literal module roster retains all existing assertions and source paths.
//! Qualified test names bind each case to its original integration root.

#![forbid(unsafe_code)]

/// Existing `adaptive_history` integration cases with unchanged source and assertions.
#[path = "adaptive_history.rs"]
mod adaptive_history;

/// Existing `automatic_correction` integration cases with unchanged source and assertions.
#[path = "automatic_correction.rs"]
mod automatic_correction;

/// Existing `chart` integration cases with unchanged source and assertions.
#[path = "chart.rs"]
mod chart;

/// Existing `chart_combination_edges` integration cases with unchanged source and assertions.
#[path = "chart_combination_edges.rs"]
mod chart_combination_edges;

/// Existing `chart_combination_lifecycle` integration cases with unchanged source and assertions.
#[path = "chart_combination_lifecycle.rs"]
mod chart_combination_lifecycle;

/// Existing `combination_lifecycle` integration cases with unchanged source and assertions.
#[path = "combination_lifecycle.rs"]
mod combination_lifecycle;

/// Existing `conditioned_fit` integration cases with unchanged source and assertions.
#[path = "conditioned_fit.rs"]
mod conditioned_fit;

/// Existing `conditioned_window` integration cases with unchanged source and assertions.
#[path = "conditioned_window.rs"]
mod conditioned_window;

/// Existing `frequency_prior` integration cases with unchanged source and assertions.
#[path = "frequency_prior.rs"]
mod frequency_prior;

/// Existing `history` integration cases with unchanged source and assertions.
#[path = "history.rs"]
mod history;

/// Existing `normalization` integration cases with unchanged source and assertions.
#[path = "normalization.rs"]
mod normalization;

/// Existing `phase_plan` integration cases with unchanged source and assertions.
#[path = "phase_plan.rs"]
mod phase_plan;

/// Existing `principal` integration cases with unchanged source and assertions.
#[path = "principal.rs"]
mod principal;

/// Existing `projected_batch` integration cases with unchanged source and assertions.
#[path = "projected_batch.rs"]
mod projected_batch;

/// Existing `projection` integration cases with unchanged source and assertions.
#[path = "projection.rs"]
mod projection;

/// Existing `projection_enclosure` integration cases with unchanged source and assertions.
#[path = "projection_enclosure.rs"]
mod projection_enclosure;

/// Existing `rate_delivery` integration cases with unchanged source and assertions.
#[path = "rate_delivery.rs"]
mod rate_delivery;

/// Existing `regression` integration cases with unchanged source and assertions.
#[path = "regression.rs"]
mod regression;

/// Existing `residuals` integration cases with unchanged source and assertions.
#[path = "residuals.rs"]
mod residuals;

/// Existing `retained_runs` integration cases with unchanged source and assertions.
#[path = "retained_runs.rs"]
mod retained_runs;

/// Existing `runs` integration cases with unchanged source and assertions.
#[path = "runs.rs"]
mod runs;

/// Existing `selection` integration cases with unchanged source and assertions.
#[path = "selection.rs"]
mod selection;

/// Existing `window_variance` integration cases with unchanged source and assertions.
#[path = "window_variance.rs"]
mod window_variance;

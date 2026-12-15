// SPDX-License-Identifier: GPL-2.0-only
//! Check storage hidden by the public decision and fitted slices.

use std::num::NonZeroU64;

use super::{ConditionedHistory, DeclaredObservationContext, ExactObservationRow, Population};

/// Compare every checked row field without reconstructing the stored value.
/// # Panics
/// Fail if an incoming, retained or discarded observation occupies the wrong slot.
fn assert_row(actual: &ExactObservationRow, expected: &ExactObservationRow) {
    assert_eq!(actual.context(), expected.context());
    assert_eq!(actual.observation_key(), expected.observation_key());
    assert_eq!(actual.reference_whole_ns(), expected.reference_whole_ns());
    assert_eq!(actual.reference_half(), expected.reference_half());
    assert_eq!(
        actual.corrected_phase_numerator(),
        expected.corrected_phase_numerator()
    );
    assert_eq!(
        actual.peer_distance_seconds().to_bits(),
        expected.peer_distance_seconds().to_bits()
    );
}

/// On C27's twelve-row trajectory a minimum of three leaves four current
/// rows and four decision-only rows. A floor of 64 retains all twelve.
/// # Errors
/// Propagate checked row, history or append refusal and missing storage.
/// # Panics
/// Require all twelve original contributors before commit. After commit every
/// inactive slot must contain the newest row and the retained rows must stay put.
#[test]
fn commit_overwrites_only_discarded_slots() -> Result<(), Box<dyn std::error::Error>> {
    let context: DeclaredObservationContext = DeclaredObservationContext::new(
        NonZeroU64::MIN,
        NonZeroU64::MIN,
        NonZeroU64::MIN,
        NonZeroU64::MIN,
        NonZeroU64::MIN,
        NonZeroU64::MIN,
    );
    let phases: [i128; 12] = [0, 0, 35, 49, 42, 43, 25, 16, 9, 4, 1, 0];
    let mut input: Vec<ExactObservationRow> = Vec::with_capacity(phases.len());
    for (index, value) in phases.into_iter().enumerate() {
        let second: u64 = u64::try_from(index)?;
        input.push(ExactObservationRow::new(
            context,
            NonZeroU64::new(second + 1).ok_or("nonzero key")?,
            second * 1_000_000_000,
            false,
            value * (8_589_934_592_000_000_000_i128 / 1024),
            1.0,
        )?);
    }
    let (incoming, prior): (&ExactObservationRow, &[ExactObservationRow]) =
        input.split_last().ok_or("missing final observation")?;
    for (floor, prefix, discarded, fitted) in [(3, 4, 4, 8), (64, 0, 0, 0)] {
        let mut history: ConditionedHistory = ConditionedHistory::new(context, floor)?;
        for &row in prior {
            history.prepare_append(row, 0.25)?.commit();
        }
        let pending: super::PreparedConditionedAppend<'_> =
            history.prepare_append(*incoming, 0.25)?;
        assert_eq!(pending.input_prefix(), prefix);
        assert_eq!(pending.input_rows().len(), input.len());
        for (actual, original) in pending.input_rows().iter().zip(&input) {
            assert_row(actual, original);
        }
        pending.commit();

        let committed: &Population = history.population.as_ref().ok_or("missing population")?;
        assert_eq!(committed.end, input.len());
        assert_eq!(committed.first(), discarded);
        assert_eq!(committed.current(), fitted);
        for (index, actual) in committed.rows.iter().enumerate() {
            let expected: &ExactObservationRow = if (discarded..input.len()).contains(&index) {
                &input[index]
            } else {
                incoming
            };
            assert_row(actual, expected);
        }
    }
    Ok(())
}

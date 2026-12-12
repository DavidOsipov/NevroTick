// SPDX-License-Identifier: GPL-2.0-only
//! Literal OD-23 policy table and source-loss controls for the static kernel.
//!
//! These prescribed counts are not manufactured current NTS evidence. They
//! neither select real groups nor grant a vote or a clock operation.

use super::{ConfiguredQuorum, QuorumError, QuorumThreshold};

/// Check the default and independently stated quorum/majority examples.
///
/// # Errors
/// Fails if the implementation refuses any literal valid case.
/// # Panics
/// Panics if a computed threshold differs from the independent table.
#[test]
fn configured_quorum_uses_strict_working_and_majority_table() -> Result<(), QuorumError> {
    let default: ConfiguredQuorum = ConfiguredQuorum::default();
    assert_eq!(default.value(), 3);
    // Three required witnesses leaves two agreeing groups insufficient at W=3.
    assert_eq!(default.threshold_for_count(Some(3))?.required(), 3);

    let cases: [(u8, u8, u8); 12] = [
        (2, 2, 2),
        (3, 3, 3),
        (15, 15, 15),
        (3, 4, 3),
        (3, 5, 3),
        (3, 6, 4),
        (3, 8, 5),
        (1, 2, 2),
        (1, 3, 2),
        (1, 4, 3),
        (15, 16, 15),
        (4, 5, 4),
    ];
    for (configured, working, expected_required) in cases {
        let policy: ConfiguredQuorum = ConfiguredQuorum::new(configured)?;
        let actual: QuorumThreshold = policy.threshold_for_count(Some(working))?;
        assert_eq!(actual.configured(), configured);
        assert_eq!(actual.working(), working);
        assert_eq!(actual.required(), expected_required);
        assert_eq!(policy.value(), configured);
    }
    Ok(())
}

/// Reject both configured-domain boundaries and unavailable populations.
///
/// # Errors
/// Fails if the minimum valid setting cannot be constructed.
/// # Panics
/// Panics if a forbidden value is accepted or reports the wrong typed cause.
#[test]
fn invalid_settings_and_populations_have_distinct_causes() -> Result<(), QuorumError> {
    assert_eq!(
        ConfiguredQuorum::new(0),
        Err(QuorumError::ConfiguredOutOfRange)
    );
    assert_eq!(
        ConfiguredQuorum::new(16),
        Err(QuorumError::ConfiguredOutOfRange)
    );

    let policy: ConfiguredQuorum = ConfiguredQuorum::default();
    assert_eq!(
        policy.threshold_for_count(None),
        Err(QuorumError::PopulationUnknown)
    );
    assert_eq!(
        policy.threshold_for_count(Some(0)),
        Err(QuorumError::InsufficientWorkingGroups)
    );
    assert_eq!(
        policy.threshold_for_count(Some(1)),
        Err(QuorumError::InsufficientWorkingGroups)
    );
    assert_eq!(
        policy.threshold_for_count(Some(2)),
        Err(QuorumError::InsufficientWorkingGroups)
    );
    assert_eq!(
        policy.threshold_for_count(Some(17)),
        Err(QuorumError::PopulationOutOfRange)
    );

    let minimum: ConfiguredQuorum = ConfiguredQuorum::new(1)?;
    assert_eq!(
        minimum.threshold_for_count(Some(0)),
        Err(QuorumError::InsufficientWorkingGroups)
    );
    assert_eq!(
        minimum.threshold_for_count(Some(1)),
        Err(QuorumError::InsufficientWorkingGroups)
    );
    assert_eq!(minimum.value(), 1);

    let unknown: String = QuorumError::PopulationUnknown.to_string();
    let out_of_range: String = QuorumError::PopulationOutOfRange.to_string();
    assert!(!unknown.is_empty() && !out_of_range.is_empty());
    assert_ne!(unknown, out_of_range);
    assert!(unknown.len() <= 64 && out_of_range.len() <= 64);
    assert_eq!(policy.value(), 3);
    Ok(())
}

/// Source loss cannot clamp or overwrite the saved setting.
///
/// # Errors
/// Fails if a three- or four-group healthy decision is refused.
/// # Panics
/// Panics if availability loss changes the saved setting or restored threshold.
#[test]
fn source_loss_preserves_saved_quorum_and_recovery_uses_same_value() -> Result<(), QuorumError> {
    let saved: ConfiguredQuorum = ConfiguredQuorum::default();
    let before: QuorumThreshold = saved.threshold_for_count(Some(4))?;
    assert_eq!(before.required(), 3);
    let at_quorum: QuorumThreshold = saved.threshold_for_count(Some(3))?;
    assert_eq!(at_quorum.configured(), 3);
    assert_eq!(at_quorum.working(), 3);
    assert_eq!(at_quorum.required(), 3);
    assert_eq!(saved.value(), 3);
    assert_eq!(
        saved.threshold_for_count(Some(2)),
        Err(QuorumError::InsufficientWorkingGroups)
    );
    assert_eq!(saved.value(), 3);
    assert_eq!(
        saved.threshold_for_count(None),
        Err(QuorumError::PopulationUnknown)
    );
    assert_eq!(saved.value(), 3);
    let after: QuorumThreshold = saved.threshold_for_count(Some(4))?;
    assert_eq!(after, before);
    Ok(())
}

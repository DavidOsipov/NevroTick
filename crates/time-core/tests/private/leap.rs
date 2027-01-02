// SPDX-License-Identifier: GPL-2.0-only
//! Independent calendar fixtures for the original protection and claim decisions.

use time_domain::{
    LeapContinuousFrom, LeapDataIdentity, LeapHistoryBefore, LeapOffsetKnowledge,
    bundled_leap_knowledge,
};

use super::{
    EraWindow, LeapAssessment, LeapAtDayEnd, LeapClaim, LeapContext, LeapDateScope, LeapError,
    LeapEventKnowledge, LeapKnowledge, LeapRefusal, LeapWarning,
};

/// Q32 midnight on 1 January 2017 in the NTP epoch.
const JANUARY: i128 = 3_692_217_600_i128 << 32;
/// Exact Q32 ticks per ordinary UTC day.
const DAY: i128 = 86_400_i128 << 32;
/// First possible uncovered boundary in March, outside June and December.
const MARCH: i128 = 3_697_315_200_i128 << 32;

/// Keep independently chosen inclusive endpoints throughout the checks.
/// # Errors
/// Preserve any invalid date declaration.
fn window(first: i128, last: i128) -> Result<EraWindow, LeapError> {
    EraWindow::new(first, last).map_err(|_| LeapError::UnsupportedDates)
}

/// Issue only the explicit records and coverage used by a negative or unknown case.
/// # Errors
/// Preserve any invalid synthetic ledger, rule or revision.
fn ledger(
    records: &[(u64, i32)],
    before: u64,
    continuous: Option<u64>,
) -> Result<LeapKnowledge<'_>, LeapError> {
    LeapKnowledge::new(
        records,
        LeapHistoryBefore::new(before)?,
        None,
        continuous.map(LeapContinuousFrom::new).transpose()?,
        LeapDataIdentity::new(1, [1; 32], [2; 32])?,
    )
}

/// Check both guard endpoints, the crossing distinction and both containment rules.
/// # Errors
/// Preserve invalid declarations.
/// # Panics
/// Fail on a changed interval, incorrect overlap, crossing or containment decision.
#[test]
fn bundled_edges_and_unsupported_extents() -> Result<(), LeapError> {
    let data: LeapKnowledge<'_> = bundled_leap_knowledge()?;
    for (start, end, left, right, expected) in [
        (1, 2, 0, 3, Err(LeapRefusal::Guard)),
        (1, 2, 1, 3, Ok(())),
        (-2, -1, -3, 0, Err(LeapRefusal::Guard)),
        (-2, -1, -3, -1, Ok(())),
        (0, 0, 0, 0, Err(LeapRefusal::Guard)),
        (-1, 0, -1, 0, Err(LeapRefusal::Crossing)),
    ] {
        let dates: EraWindow = window(JANUARY + start, JANUARY + end)?;
        let protection: LeapDateScope =
            LeapDateScope::new(window(JANUARY + left, JANUARY + right)?)?;
        let context: LeapContext<'_> = LeapContext::new(data, dates, protection)?;
        assert_eq!(context.protection(), protection);
        assert_eq!(context.check_segment(), expected);
        let claim: LeapClaim<'_> = context.claim(dates)?;
        if let Err(reason) = expected {
            for li in 0..=2 {
                assert_eq!(claim.assess(li), Err(reason));
            }
        }
    }
    let dates: EraWindow = window(JANUARY + 2, JANUARY + 4)?;
    let outer: LeapDateScope = LeapDateScope::new(window(JANUARY + 1, JANUARY + 5)?)?;
    let context: LeapContext<'_> = LeapContext::new(data, dates, outer)?;
    let event: EraWindow = window(JANUARY, JANUARY)?;
    let scope: LeapDateScope = LeapDateScope::new(window(JANUARY - 1, JANUARY + 5)?)?;
    let guard: LeapContext<'_> = LeapContext::new(data, event, scope)?;
    assert_eq!(
        guard.check_reacquisition(event.earliest(), &context),
        Ok(())
    );
    // Same records, dates and coverage. Only the admitted ledger identity differs.
    let changed: LeapKnowledge<'_> = LeapKnowledge::new(
        data.records(),
        data.history_before(),
        data.expiry(),
        data.continuous_from(),
        LeapDataIdentity::new(2, [3; 32], [4; 32])?,
    )?;
    let foreign: LeapContext<'_> = LeapContext::new(changed, dates, outer)?;
    assert_eq!(foreign.check_segment(), Ok(()));
    assert_eq!(
        guard.check_reacquisition(event.earliest(), &foreign),
        Err(LeapError::UnsupportedDates)
    );
    for invalid in [scope.dates().earliest(), outer.dates().earliest()] {
        assert_eq!(
            guard.check_reacquisition(invalid, &context),
            Err(LeapError::UnsupportedDates)
        );
    }
    assert_eq!(
        guard.check_reacquisition(event.earliest(), &guard),
        Err(LeapError::UnsupportedDates)
    );
    for outside in [
        window(JANUARY + 1, JANUARY + 3)?,
        window(JANUARY + 3, JANUARY + 5)?,
    ] {
        assert!(matches!(
            context.claim(outside),
            Err(LeapError::UnsupportedDates)
        ));
        assert!(matches!(
            LeapContext::new(data, dates, LeapDateScope::new(outside)?),
            Err(LeapError::UnsupportedDates)
        ));
    }
    Ok(())
}

/// Both signs warn about the following midnight. Silence never supplies a sign.
/// # Errors
/// Preserve unsupported claim dates and invalid ledger declarations.
/// # Panics
/// Fail on a shifted claim or incorrect sign, ambiguity or indicator decision.
#[test]
fn signed_claims_and_uncertain_days() -> Result<(), LeapError> {
    let deletion: LeapKnowledge<'_> = ledger(
        &[(2_272_060_800, 10), (3_692_217_600, 9)],
        3_692_304_000,
        None,
    )?;
    let dates: EraWindow = window(JANUARY - DAY - 1, JANUARY - 1)?;
    let noon: EraWindow = window(JANUARY - DAY / 2, JANUARY - DAY / 2)?;
    for (data, day, matching, wrong) in [
        (bundled_leap_knowledge()?, LeapAtDayEnd::Positive, 1, 2),
        (deletion, LeapAtDayEnd::Negative, 2, 1),
    ] {
        let context: LeapContext<'_> = LeapContext::new(data, dates, LeapDateScope::new(dates)?)?;
        let claim: LeapClaim<'_> = context.claim(noon)?;
        assert_eq!(claim.dates(), noon);
        assert_eq!(claim.context().exchange().dates(), dates);
        for (li, warning) in [
            (matching, LeapWarning::Corroborated),
            (0, LeapWarning::Silent),
        ] {
            assert_eq!(
                claim.assess(li).map(
                    |a: LeapAssessment| -> (LeapWarning, LeapAtDayEnd, LeapEventKnowledge) {
                        (a.warning(), a.day_end(), a.exchange())
                    }
                ),
                Ok((warning, day, LeapEventKnowledge::NoEvents))
            );
        }
        assert_eq!(claim.assess(wrong), Err(LeapRefusal::Conflict));
        for invalid in 3..=u8::MAX {
            assert_eq!(claim.assess(invalid), Err(LeapRefusal::InvalidIndicator));
        }
        let ambiguous: LeapClaim<'_> = context.claim(dates)?;
        assert_eq!(ambiguous.assess(matching), Err(LeapRefusal::AmbiguousDay));
        assert_eq!(
            ambiguous.assess(0).map(LeapAssessment::day_end),
            Ok(LeapAtDayEnd::AmbiguousDay)
        );
    }
    Ok(())
}

/// The uncovered interval can stop at a continuous rule with the offset still unknown.
/// # Errors
/// Preserve invalid metadata or dates.
/// # Panics
/// Fail if a possible month is skipped or continuity supplies a missing offset.
#[test]
fn possible_months_and_continuous_utc() -> Result<(), LeapError> {
    let data: LeapKnowledge<'_> =
        ledger(&[(2_272_060_800, 10)], 3_697_315_200, Some(3_702_585_600))?;
    let before: EraWindow = window(MARCH - DAY, MARCH - 1)?;
    let context: LeapContext<'_> = LeapContext::new(data, before, LeapDateScope::new(before)?)?;
    let claim: LeapClaim<'_> = context.claim(before)?;
    for li in [1, 2] {
        assert_eq!(
            claim.assess(li).map(LeapAssessment::warning),
            Ok(LeapWarning::Uncovered)
        );
    }
    // March and April remain possible, May and June are continuous.
    let horizon: LeapDateScope = LeapDateScope::new(window(MARCH, MARCH + 93 * DAY)?)?;
    let guard: LeapContext<'_> = LeapContext::new(data, window(MARCH, MARCH)?, horizon)?;
    for (days, possible) in [(0, true), (31, true), (61, false), (92, false)] {
        let at: i128 = MARCH + days * DAY;
        let dates: EraWindow = window(at - 2, at - 1)?;
        let scope: LeapDateScope = LeapDateScope::new(window(at - 3, at)?)?;
        let event: LeapContext<'_> = LeapContext::new(data, dates, scope)?;
        assert_eq!(
            event.check_segment(),
            if possible {
                Err(LeapRefusal::Guard)
            } else {
                Ok(())
            }
        );
        let after: EraWindow = window(at + 1, at + DAY)?;
        let healthy: LeapContext<'_> = LeapContext::new(data, after, LeapDateScope::new(after)?)?;
        assert_eq!(healthy.check_segment(), Ok(()));
        assert_eq!(
            guard.check_reacquisition(horizon.dates().earliest(), &healthy),
            if days == 0 {
                Ok(())
            } else {
                Err(LeapError::UnsupportedDates)
            }
        );
        assert_eq!(
            guard.check_reacquisition(scope.dates().latest(), &healthy),
            if possible {
                Ok(())
            } else {
                Err(LeapError::UnsupportedDates)
            }
        );
        assert_eq!(healthy.exchange().offset(), LeapOffsetKnowledge::Unknown);
        assert_eq!(
            healthy.exchange().events(),
            if possible {
                LeapEventKnowledge::Unknown
            } else {
                LeapEventKnowledge::NoEvents
            }
        );
        let start: LeapClaim<'_> = healthy.claim(window(at + 1, at + 1)?)?;
        assert_eq!(start.assess(1), Err(LeapRefusal::Conflict));
    }
    Ok(())
}

/// Incomplete coverage cannot obscure a known negative event at the opening tick.
/// # Errors
/// Preserve invalid metadata or unsupported date inputs.
/// # Panics
/// Fail if incomplete coverage permits the known deletion or fabricates a crossing.
#[test]
fn covered_deletion_inside_mixed_knowledge() -> Result<(), LeapError> {
    let data: LeapKnowledge<'_> = ledger(
        &[(2_272_060_800, 10), (3_697_315_200, 9)],
        3_697_315_201,
        None,
    )?;
    let dates: EraWindow = window(MARCH, MARCH + DAY)?;
    let context: LeapContext<'_> = LeapContext::new(data, dates, LeapDateScope::new(dates)?)?;
    assert_eq!(context.exchange().events(), LeapEventKnowledge::Unknown);
    assert!(!context.exchange().crosses_leap_boundary());
    assert_eq!(context.exchange().first_uncovered_month_boundary(), None);
    assert_eq!(context.claim(dates)?.assess(0), Err(LeapRefusal::Guard));
    Ok(())
}

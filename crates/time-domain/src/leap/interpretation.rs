//! Bounded whole-interval knowledge, without date guesses or clock authority.

use super::{
    EraWindow, LeapAtDayEnd, LeapDateScope, LeapError, LeapEventKnowledge, LeapInterpretation,
    LeapKnowledge, LeapOffsetKnowledge, UtcCoordinateQ32, coordinate_ticks, second_ticks,
    validation::is_month_start,
};

/// Interpret only a wholly scoped interval, scanning each event record once.
///
/// Checked construction owns record and metadata invariants. This operation
/// performs no allocation, mutation, ambient reads or effects. Inclusive event
/// membership and changes after the first tick deliberately differ.
///
/// # Errors
/// Rejects the complete candidate interval if either endpoint is outside scope.
pub(super) fn interpret(
    knowledge: &LeapKnowledge<'_>,
    dates: EraWindow,
    scope: LeapDateScope,
) -> Result<LeapInterpretation, LeapError> {
    require_scope(dates, scope)?;
    let earliest: i128 = coordinate_ticks(dates.earliest());
    let latest: i128 = coordinate_ticks(dates.latest());
    let (known_before, continuous_from): (i128, Option<i128>) = coverage_bounds(knowledge);
    let bridged = continuous_from.is_some_and(|start| start <= known_before);
    let offsets_complete = latest < known_before || bridged;
    let events_complete = offsets_complete
        || continuous_from.is_some_and(|continuous_start| earliest >= continuous_start);

    let mut initial_offset = 10;
    let mut known_transition_count = 0;
    let mut offset_varies = false;
    for &(seconds, offset) in knowledge.records.iter().skip(1) {
        let instant = second_ticks(seconds);
        if instant <= earliest {
            initial_offset = offset;
        }
        if earliest <= instant && instant <= latest {
            known_transition_count += 1;
            if earliest < instant {
                offset_varies = true;
            }
        }
    }
    let offset = if !offsets_complete {
        LeapOffsetKnowledge::Unknown
    } else if offset_varies {
        LeapOffsetKnowledge::Varying
    } else {
        LeapOffsetKnowledge::Known(initial_offset)
    };
    let events = if !events_complete {
        LeapEventKnowledge::Unknown
    } else if known_transition_count == 0 {
        LeapEventKnowledge::NoEvents
    } else {
        LeapEventKnowledge::KnownEvents
    };
    let (first_uncovered_month_boundary, crosses_uncovered): (Option<UtcCoordinateQ32>, bool) =
        uncovered_month_boundaries(earliest, latest, known_before, continuous_from)?;
    Ok(LeapInterpretation {
        dates,
        identity: knowledge.identity,
        offset,
        events,
        known_transition_count,
        first_uncovered_month_boundary,
        crosses_leap_boundary: offset_varies || crosses_uncovered,
    })
}

/// Query the first midnight strictly after the single supported peer day.
///
/// Both endpoints must belong to the same UTC day to make a signed decision.
/// Checked records are adjacent one-second changes at UTC month starts.
///
/// # Errors
/// Rejects a hypothesis outside scope or an unrepresentable derived midnight.
pub(super) fn event_at_day_end(
    knowledge: &LeapKnowledge<'_>,
    possible_date: EraWindow,
    scope: LeapDateScope,
) -> Result<LeapAtDayEnd, LeapError> {
    require_scope(possible_date, scope)?;
    let day_ticks: i128 = second_ticks(86_400);
    let first_day: i128 = coordinate_ticks(possible_date.earliest()).div_euclid(day_ticks);
    let last_day: i128 = coordinate_ticks(possible_date.latest()).div_euclid(day_ticks);
    if first_day != last_day {
        return Ok(LeapAtDayEnd::AmbiguousDay);
    }

    // Checked UTC coordinates leave room for one more day in i128.
    let midnight: i128 = coordinate_ticks(
        UtcCoordinateQ32::new((first_day + 1) * day_ticks)
            .map_err(|_| LeapError::UnsupportedDates)?,
    );
    let seconds: u64 =
        u64::try_from(midnight / second_ticks(1)).map_err(|_| LeapError::UnsupportedDates)?;
    if !is_month_start(seconds) {
        return Ok(LeapAtDayEnd::NoEvent);
    }
    for pair in knowledge.records.array_windows::<2>() {
        let &[(_, before), (second, after)]: &[(u64, i32); 2] = pair;
        if second == seconds {
            return Ok(if after > before {
                LeapAtDayEnd::Positive
            } else {
                LeapAtDayEnd::Negative
            });
        }
    }
    let (known_before, continuous_from): (i128, Option<i128>) = coverage_bounds(knowledge);
    Ok(
        if midnight < known_before || continuous_from.is_some_and(|start| midnight >= start) {
            LeapAtDayEnd::NoEvent
        } else {
            LeapAtDayEnd::Unknown
        },
    )
}

/// Return the exclusive finite end and optional inclusive continuous start in Q32.
fn coverage_bounds(knowledge: &LeapKnowledge<'_>) -> (i128, Option<i128>) {
    let historical_before: u64 = knowledge.history_before.ntp_seconds();
    let known_before: i128 = second_ticks(knowledge.expiry.map_or(historical_before, |expiry| {
        historical_before.max(expiry.ntp_seconds())
    }));
    let continuous_from: Option<i128> = knowledge
        .continuous
        .map(|rule| second_ticks(rule.ntp_seconds()));
    (known_before, continuous_from)
}

/// Require the complete inclusive hypothesis to fit the caller's date scope.
///
/// # Errors
/// Refuse if either endpoint is outside the scope.
fn require_scope(dates: EraWindow, scope: LeapDateScope) -> Result<(), LeapError> {
    if dates.earliest() < scope.dates.earliest() || dates.latest() > scope.dates.latest() {
        return Err(LeapError::UnsupportedDates);
    }
    Ok(())
}

/// Find the first uncovered month start in the closed interval and whether
/// any such boundary falls strictly after its first tick. The finite coverage
/// end is exclusive and the continuous rule covers its own first tick.
/// All arguments are admitted Q32 ticks. The search has no external effects.
///
/// # Errors
/// Returns `UnsupportedDates` if a candidate fails checked coordinate conversion.
fn uncovered_month_boundaries(
    earliest: i128,
    latest: i128,
    known_before: i128,
    continuous_from: Option<i128>,
) -> Result<(Option<UtcCoordinateQ32>, bool), LeapError> {
    let mut first: Option<UtcCoordinateQ32> = None;
    let lower: i128 = earliest.max(known_before);
    let day: i128 = second_ticks(86_400);
    // The scoped coordinates leave room in i128 to round up, even when the
    // next midnight exceeds the latest representable date.
    let mut midnight: i128 = lower + (-lower).rem_euclid(day);
    // Every Gregorian month has at most 31 days. From any UTC midnight the
    // next eligible month start is at most 30 further day steps away.
    for _ in 0..31 {
        if midnight > latest || continuous_from.is_some_and(|start| midnight >= start) {
            break;
        }
        let seconds: u64 =
            u64::try_from(midnight / second_ticks(1)).map_err(|_| LeapError::UnsupportedDates)?;
        if is_month_start(seconds) {
            let boundary: UtcCoordinateQ32 =
                UtcCoordinateQ32::new(midnight).map_err(|_| LeapError::UnsupportedDates)?;
            if midnight > earliest {
                return Ok((first.or(Some(boundary)), true));
            }
            // The first probe landed on the original lower endpoint. Preserve
            // it for inclusive membership and check days 28 through 31 for
            // the next month start, still within the same 31-probe budget.
            first = Some(boundary);
            midnight += 28 * day;
        } else {
            midnight += day;
        }
    }
    Ok((first, false))
}

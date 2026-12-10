// SPDX-License-Identifier: GPL-2.0-only
//! Keep process dynamic-code prohibition and inherited audit policy in force.

use std::fmt;

/// `ProhibitDynamicCode` blocks the creation or modification of executable code.
const PROHIBIT: u32 = 0x0000_0001;
/// `AllowThreadOptOut` and `AllowRemoteDowngrade` weaken process prohibition.
const WEAKENING: u32 = 0x0000_0006;
/// The inherited `AuditProhibitDynamicCode` bit stays enabled when set.
const AUDIT: u32 = 0x0000_0008;
/// The documented fields of `PROCESS_MITIGATION_DYNAMIC_CODE_POLICY`.
const KNOWN: u32 = PROHIBIT | WEAKENING | AUDIT;

/// The original stage and cause of a dynamic-code policy refusal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use = "a dynamic-code refusal prevents normal startup admission"]
pub enum DynamicCodePolicyError {
    /// The first query failed with this Win32 error code.
    ReadInitial(u32),
    /// The first query returned this flag word containing reserved bits.
    UnknownInitialFlags(u32),
    /// The setter failed with this Win32 error code.
    Apply(u32),
    /// The query after setting the policy failed with this Win32 error code.
    ReadEffective(u32),
    /// Readback returned this flag word containing reserved bits.
    UnknownEffectiveFlags(u32),
    /// Readback lacks required enforcement or inherited audit, or enables weakening.
    NotEffective {
        /// Complete flag word requested of the setter.
        requested: u32,
        /// Complete flag word returned by the effective query.
        observed: u32,
    },
}

impl fmt::Display for DynamicCodePolicyError {
    /// Render the fixed stage and bounded native code or flag word.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::ReadInitial(code) => {
                write!(
                    formatter,
                    "Dynamic-code policy query failed (Win32 {code})."
                )
            }
            Self::UnknownInitialFlags(flags) => write!(
                formatter,
                "Unrecognized initial dynamic-code policy flags ({flags:#010x})."
            ),
            Self::Apply(code) => {
                write!(
                    formatter,
                    "Dynamic-code policy setter failed (Win32 {code})."
                )
            }
            Self::ReadEffective(code) => write!(
                formatter,
                "Effective dynamic-code policy query failed (Win32 {code})."
            ),
            Self::UnknownEffectiveFlags(flags) => write!(
                formatter,
                "Unrecognized effective dynamic-code policy flags ({flags:#010x})."
            ),
            Self::NotEffective {
                requested,
                observed,
            } => write!(
                formatter,
                "Dynamic-code policy enforcement is incomplete ({observed:#010x}, requested {requested:#010x})."
            ),
        }
    }
}

impl std::error::Error for DynamicCodePolicyError {}

/// Require dynamic-code prohibition in the calling process.
///
/// The startup owner serializes this check before admitting service work.
/// Thread opt-out and remote downgrade must be disabled. An already enforcing
/// policy needs no setter, and tightening preserves inherited audit.
///
/// # Errors
/// Preserve the first query, setter or effective-readback refusal. A failed
/// check neither retries with weaker flags nor undoes changes already applied.
#[cfg(windows)]
pub fn enforce_current_dynamic_code_policy() -> Result<(), DynamicCodePolicyError> {
    check(
        super::native::read_dynamic_code_policy,
        super::native::set_dynamic_code_policy,
    )
}

/// Check an initial observation or apply one fixed tightening and read it back.
///
/// # Errors
/// Preserve the first native failure. Refuse unknown flags, incomplete
/// enforcement, weakening, or lost inherited audit.
fn check(
    mut read: impl FnMut() -> Result<u32, u32>,
    set: impl FnOnce(u32) -> Result<(), u32>,
) -> Result<(), DynamicCodePolicyError> {
    let initial: u32 = read().map_err(DynamicCodePolicyError::ReadInitial)?;
    if initial & !KNOWN != 0 {
        return Err(DynamicCodePolicyError::UnknownInitialFlags(initial));
    }
    let requested: u32 = PROHIBIT | (initial & AUDIT);
    if initial == requested {
        return Ok(());
    }

    set(requested).map_err(DynamicCodePolicyError::Apply)?;
    let observed: u32 = read().map_err(DynamicCodePolicyError::ReadEffective)?;
    if observed & !KNOWN != 0 {
        return Err(DynamicCodePolicyError::UnknownEffectiveFlags(observed));
    }
    if observed & requested != requested || observed & WEAKENING != 0 {
        return Err(DynamicCodePolicyError::NotEffective {
            requested,
            observed,
        });
    }
    Ok(())
}

/// Ordered native transcripts for process dynamic-code enforcement.
#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::{DynamicCodePolicyError, check};

    /// One independently specified native operation and its result.
    #[derive(Debug)]
    enum Step {
        /// Read the initial or effective flags.
        Read(Result<u32, u32>),
        /// Set the exact expected flag word.
        Set(u32, Result<(), u32>),
    }

    /// Run the production decision against a fixed, ordered native transcript.
    ///
    /// # Panics
    /// Panics on an extra, missing or reordered operation, or a wrong result.
    #[expect(
        clippy::panic,
        reason = "unexpected native operations fail the test transcript"
    )]
    fn require_steps<const N: usize>(
        steps: [Step; N],
        expected: Result<(), DynamicCodePolicyError>,
    ) {
        let remaining: RefCell<std::array::IntoIter<Step, N>> = RefCell::new(steps.into_iter());
        let outcome: Result<(), DynamicCodePolicyError> = check(
            || match remaining.borrow_mut().next() {
                Some(Step::Read(result)) => result,
                step => panic!("unexpected dynamic-code query before {step:?}"),
            },
            |flags: u32| match remaining.borrow_mut().next() {
                Some(Step::Set(expected, result)) => {
                    assert_eq!(flags, expected);
                    result
                }
                step => panic!("unexpected dynamic-code setter before {step:?}"),
            },
        );
        assert_eq!(outcome, expected);
        assert!(remaining.into_inner().next().is_none());
    }

    /// Accept both enforcing initial words without setting or querying again.
    #[test]
    fn preserves_already_enforced_policy_and_audit_without_setting() {
        for initial in [1_u32, 9] {
            require_steps([Step::Read(Ok(initial))], Ok(()));
        }
    }

    /// Tighten known incomplete words and admit only valid effective readback.
    #[test]
    fn tightens_every_incomplete_word_and_retains_inherited_audit() {
        for initial in [0_u32, 2, 3, 4, 5, 6, 7] {
            for observed in [1_u32, 9] {
                require_steps(
                    [
                        Step::Read(Ok(initial)),
                        Step::Set(1, Ok(())),
                        Step::Read(Ok(observed)),
                    ],
                    Ok(()),
                );
            }
        }
        for initial in [8_u32, 10, 11, 12, 13, 14, 15] {
            require_steps(
                [
                    Step::Read(Ok(initial)),
                    Step::Set(9, Ok(())),
                    Step::Read(Ok(9)),
                ],
                Ok(()),
            );
        }
    }

    /// Reject known words missing enforcement, clearing audit or enabling weakening.
    #[test]
    fn refuses_every_incomplete_effective_word_without_retrying() {
        for (initial, requested) in [(0_u32, 1_u32), (8, 9)] {
            for observed in [0_u32, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15] {
                require_steps(
                    [
                        Step::Read(Ok(initial)),
                        Step::Set(requested, Ok(())),
                        Step::Read(Ok(observed)),
                    ],
                    Err(DynamicCodePolicyError::NotEffective {
                        requested,
                        observed,
                    }),
                );
            }
        }
        require_steps(
            [Step::Read(Ok(8)), Step::Set(9, Ok(())), Step::Read(Ok(1))],
            Err(DynamicCodePolicyError::NotEffective {
                requested: 9,
                observed: 1,
            }),
        );
    }

    /// Refuse each reserved bit even when all requested fields are present.
    #[test]
    fn refuses_reserved_bits_in_initial_and_effective_words() {
        for bit in 4_u32..u32::BITS {
            let flags: u32 = (1_u32 << bit) | 9;
            require_steps(
                [Step::Read(Ok(flags))],
                Err(DynamicCodePolicyError::UnknownInitialFlags(flags)),
            );
            require_steps(
                [
                    Step::Read(Ok(8)),
                    Step::Set(9, Ok(())),
                    Step::Read(Ok(flags)),
                ],
                Err(DynamicCodePolicyError::UnknownEffectiveFlags(flags)),
            );
        }
    }

    /// Stop at the first failing call and preserve its original native error.
    #[test]
    fn preserves_first_native_failure_at_each_stage() {
        require_steps(
            [Step::Read(Err(5))],
            Err(DynamicCodePolicyError::ReadInitial(5)),
        );
        require_steps(
            [Step::Read(Ok(0)), Step::Set(1, Err(87))],
            Err(DynamicCodePolicyError::Apply(87)),
        );
        require_steps(
            [Step::Read(Ok(8)), Step::Set(9, Ok(())), Step::Read(Err(0))],
            Err(DynamicCodePolicyError::ReadEffective(0)),
        );
    }
}

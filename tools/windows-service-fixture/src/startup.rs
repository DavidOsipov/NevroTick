// SPDX-License-Identifier: GPL-2.0-only
//! Order the fixed pre-SCM policies and dispatch only after every policy succeeds.

use crate::LabRole;

/// One operation requested from the fixture's startup effect adapter.
#[cfg_attr(test, derive(Debug, Eq, PartialEq))]
pub(super) enum StartupStep {
    /// Establish the fixed DLL search and image-load rules.
    ImageLoad,
    /// Establish the process critical-error mode.
    CriticalErrorMode,
    /// Require the current process dynamic-code policy.
    DynamicCode,
    /// Disable legacy extension points.
    ExtensionPoints,
    /// Require permanent invalid-handle checking.
    StrictHandles,
    /// Connect the process to SCM using the fixed role.
    Dispatch(LabRole),
}

/// Request the fixed operations in order, ending at a single dispatcher call.
///
/// # Errors
/// Return the first operation's original error without requesting a later operation.
pub(super) fn dispatch_after_startup<E>(
    role: LabRole,
    mut perform: impl FnMut(StartupStep) -> Result<(), E>,
) -> Result<(), E> {
    perform(StartupStep::ImageLoad)?;
    perform(StartupStep::CriticalErrorMode)?;
    perform(StartupStep::DynamicCode)?;
    perform(StartupStep::ExtensionPoints)?;
    perform(StartupStep::StrictHandles)?;
    perform(StartupStep::Dispatch(role))
}

#[cfg(test)]
mod tests {
    //! Exercise the production ordering with inert outcomes at individual effects.

    use super::{LabRole, StartupStep, dispatch_after_startup};
    #[cfg(windows)]
    use crate::FixtureError as Refusal;

    /// Distinct refusal payload for hosts without the Windows policy error types.
    #[cfg(not(windows))]
    #[derive(Debug, Eq, PartialEq)]
    struct Refusal {
        /// The requested policy flags in this scenario.
        requested: u32,
        /// The weaker flags observed after that request.
        observed: u32,
    }

    /// Return the independent refusal expectation with both observed fields.
    fn dynamic_code_refusal() -> Refusal {
        #[cfg(windows)]
        {
            use windows_platform_native::DynamicCodePolicyError;
            Refusal::DynamicCodePolicy(DynamicCodePolicyError::NotEffective {
                requested: 9,
                observed: 1,
            })
        }
        #[cfg(not(windows))]
        {
            Refusal {
                requested: 9,
                observed: 1,
            }
        }
    }

    /// A dynamic-code refusal reaches neither later policy nor SCM for either role.
    ///
    /// # Panics
    /// Fails if an expected stage, the typed refusal or a later effect differs.
    #[test]
    fn dynamic_code_refusal_stops_startup_before_dispatch_for_both_roles() {
        for role in [LabRole::Engine, LabRole::ClockBroker] {
            let mut steps: Vec<StartupStep> = Vec::new();
            let result: Result<(), Refusal> = dispatch_after_startup(role, |step: StartupStep| {
                let failed: bool = step == StartupStep::DynamicCode;
                steps.push(step);
                if failed {
                    Err(dynamic_code_refusal())
                } else {
                    Ok(())
                }
            });
            assert_eq!(result, Err(dynamic_code_refusal()));
            assert_eq!(
                steps,
                [
                    StartupStep::ImageLoad,
                    StartupStep::CriticalErrorMode,
                    StartupStep::DynamicCode,
                ]
            );
        }
    }

    /// Each fixed role dispatches exactly once after all five policies succeed.
    ///
    /// # Panics
    /// Fails if the configured role, call order or single dispatch differs.
    #[test]
    fn healthy_startup_dispatches_each_fixed_role_once_after_all_policies() {
        for role in [LabRole::Engine, LabRole::ClockBroker] {
            let mut steps: Vec<StartupStep> = Vec::new();
            let result: Result<(), Refusal> = dispatch_after_startup(role, |step: StartupStep| {
                steps.push(step);
                Ok(())
            });
            assert_eq!(result, Ok(()));
            assert_eq!(
                steps,
                [
                    StartupStep::ImageLoad,
                    StartupStep::CriticalErrorMode,
                    StartupStep::DynamicCode,
                    StartupStep::ExtensionPoints,
                    StartupStep::StrictHandles,
                    StartupStep::Dispatch(role),
                ]
            );
        }
    }
}

// SPDX-License-Identifier: GPL-2.0-only
//! Bind observed power events to at most one original acquisition Stop scope.
//!
//! The process observer and the acquisition owner share this target. Delivery,
//! activation and retirement serialize on its gate. Delivery may take the
//! original Stop gate while holding the target gate. Callers acquire or release
//! a binding without holding a Stop gate. A delivery requests cooperative Stop
//! and acknowledges no worker or native retirement.

use std::sync::{Arc, LockResult, Mutex, MutexGuard, PoisonError};

use super::{Failed, Failure, StopHandle, StopScope, job::SubmissionReservation};

/// One process observer's bounded route to its owner's current invocation.
pub(super) struct PowerTarget {
    /// Serializes idle observations, active delivery and lease retirement.
    state: Mutex<TargetState>,
}

/// Relevant event delivered to the original managed acquisition observer.
#[derive(Clone, Copy)]
pub(super) enum PowerEvent {
    /// A delivered notification of impending suspension.
    Suspending,
    /// A delivered notification of automatic resume.
    AutomaticResume,
}

/// What the original power observer recorded for one binding or intervening idle interval.
///
/// A historical observation supplies no clock mapping or current authorization.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use = "use the observation only as historical power-delivery evidence"]
pub enum ManagedPowerObservation {
    /// No event reached the available observer during this interval.
    NoEventObserved,
    /// At least one event reached the observer during this interval.
    Invalidated,
    /// The original binding could not establish even an event-free observation.
    Unavailable,
}

/// Current power epoch and, independently, the one retained active binding.
struct TargetState {
    /// Advance on every delivery and successful activation. Exhaustion is final.
    epoch: Option<u64>,
    /// A delivered suspension still awaits automatic resume; absence establishes no continuity.
    suspended: bool,
    /// Sticky until the next successful activation, even across abandoned preparations.
    idle_delivery: bool,
    /// The one original Stop scope held until its own lease retires.
    binding: Option<Binding>,
}

/// Preserve the activation identity even if delivery advances the current epoch.
struct Binding {
    /// Unique activation epoch within the target.
    epoch: u64,
    /// The actual acquired invocation latch.
    stop: StopHandle,
    /// Sticky evidence of delivery, independent of Stop and epoch advancement.
    delivered: bool,
    /// Script one automatic resume on this binding after guarded receiving.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    resume_after_receiving: bool,
}

/// One idle epoch observed before preparing an original invocation.
pub(super) struct PreparedPower<'target> {
    /// Physical target instance observed before preparation.
    target: &'target PowerTarget,
    /// Exact idle epoch that must still be current at activation.
    epoch: u64,
}

/// The unique owner of an invocation's binding until retirement.
#[must_use = "retain the binding through the actual acquisition and its collection"]
pub(super) struct ActivePower<'target> {
    /// Physical owner of the registered binding.
    target: &'target PowerTarget,
    /// Identify this activation until this owner detaches it exactly once.
    epoch: Option<u64>,
    /// Delivery while the target was idle, sealed before this binding became active.
    preceding_idle: ManagedPowerObservation,
}

/// The actual observation gate kept through a synchronous receiving effect.
#[must_use = "retain the observed binding through the receiving decision"]
pub(super) struct PowerObservationGuard<'a> {
    /// The original target state, locked through the receiving effect.
    state: MutexGuard<'a, TargetState>,
    /// The activation whose observation the consumer requires.
    epoch: Option<u64>,
    /// The original Stop scope associated with that activation.
    scope: &'a Arc<StopScope>,
    /// Whether the target lock was recovered from poisoning.
    poisoned: bool,
}

impl PowerObservationGuard<'_> {
    /// Reconcile the original binding while the target remains locked.
    pub(super) fn observation(&self) -> Option<ManagedPowerObservation> {
        match self
            .state
            .binding
            .as_ref()
            .filter(|binding: &&Binding| Some(binding.epoch) == self.epoch)
        {
            Some(binding) if Arc::ptr_eq(&binding.stop.scope, self.scope) => {
                Some(self.state.observation(binding, self.poisoned))
            }
            Some(_) => None,
            None => Some(ManagedPowerObservation::Unavailable),
        }
    }
}

impl PowerTarget {
    /// Start one idle target with no current acquisition or Stop route.
    pub(super) const fn new() -> Self {
        Self {
            state: Mutex::new(TargetState {
                epoch: Some(0),
                suspended: false,
                idle_delivery: false,
                binding: None,
            }),
        }
    }

    /// Observe the idle epoch before constructing the acquisition's Control.
    ///
    /// # Errors
    /// Refuse a suspended, active, exhausted or poisoned target without changing it.
    pub(super) fn prepare(&self) -> Result<PreparedPower<'_>, Failure> {
        let state: MutexGuard<'_, TargetState> = self.state.lock().map_err(|_| Failure::Control)?;
        if state.suspended || state.binding.is_some() {
            return Err(Failure::Control);
        }
        let epoch: u64 = state.epoch.ok_or(Failure::Control)?;
        Ok(PreparedPower {
            target: self,
            epoch,
        })
    }

    /// Keep the original observer idle through a synchronous catalogue decision.
    /// Unlike activation this never clears a delivery or opens a new Stop scope.
    /// # Errors
    /// Refuse contention, poisoning, exhaustion, no prior activation, a still
    /// active binding or any event in the interval since the last retirement.
    pub(super) fn lock_after_pass(&self) -> Result<impl Drop + '_, ManagedPowerObservation> {
        let state: MutexGuard<'_, TargetState> = self
            .state
            .try_lock()
            .map_err(|_| ManagedPowerObservation::Unavailable)?;
        if state.binding.is_some() || matches!(state.epoch, None | Some(0)) {
            return Err(ManagedPowerObservation::Unavailable);
        }
        if state.suspended || state.idle_delivery {
            return Err(ManagedPowerObservation::Invalidated);
        }
        Ok(state)
    }

    /// Inspect whether another owner retains the actual target gate.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) fn receiving_gate_is_held(&self) -> bool {
        matches!(
            self.state.try_lock(),
            Err(std::sync::TryLockError::WouldBlock)
        )
    }

    /// Lose the exact target gate after worker retirement in a receiving control.
    /// # Errors
    /// Refuse if the controlled unwind did not poison the target.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) fn poison_for_receiving_control(&self) -> Result<(), Failure> {
        tests::poison(&self.state)
    }

    /// Arm only the active test binding. Retirement discards any unused script.
    /// # Errors
    /// Refuse a poisoned or missing binding and duplicate requests.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) fn schedule_receiving_resume(&self) -> Result<(), Failure> {
        let mut state: MutexGuard<'_, TargetState> =
            self.state.lock().map_err(|_| Failure::Control)?;
        let binding: &mut Binding = state.binding.as_mut().ok_or(Failure::Control)?;
        if binding.resume_after_receiving {
            return Err(Failure::Control);
        }
        binding.resume_after_receiving = true;
        Ok(())
    }

    /// Apply one delivered event at the serialized current Stop scope.
    ///
    /// An idle delivery invalidates any earlier preparation. A delivered suspension
    /// also refuses fresh preparation until automatic resume. The active route stays
    /// attached for later events until its lease retires.
    ///
    /// # Errors
    /// Refuse exhausted or poisoned authority and retain the Stop attempt on a
    /// still-active binding. A failed Stop closes further admission.
    pub(super) fn deliver(&self, event: PowerEvent) -> Result<(), Failure> {
        let locked: LockResult<MutexGuard<'_, TargetState>> = self.state.lock();
        let poisoned: bool = locked.is_err();
        let mut state: MutexGuard<'_, TargetState> = locked.unwrap_or_else(PoisonError::into_inner);
        let stop_failed: bool = if let Some(binding) = state.binding.as_mut() {
            binding.delivered = true;
            binding.stop.request_stop().is_err()
        } else {
            state.idle_delivery = true;
            false
        };
        state.suspended = match event {
            PowerEvent::Suspending => true,
            PowerEvent::AutomaticResume => false,
        };
        state.epoch = if poisoned || stop_failed {
            None
        } else {
            state.epoch.and_then(|epoch: u64| epoch.checked_add(1))
        };
        state.epoch.map(|_| ()).ok_or(Failure::Control)
    }
}

impl<'target> PreparedPower<'target> {
    /// Attach the actual reserved invocation's original Stop handle.
    ///
    /// # Errors
    /// Refuse an event crossing preparation, an occupied route, or exhausted
    /// or poisoned authority before publishing the binding.
    pub(super) fn activate(
        self,
        reservation: &SubmissionReservation,
    ) -> Result<(ActivePower<'target>, StopHandle), Failed> {
        let (_, stop): (&super::job::WorkerSlot, StopHandle) = reservation.observer_entry()?;
        let active: ActivePower<'target> =
            self.activate_scope(stop.clone()).map_err(Failed::from)?;
        Ok((active, stop))
    }

    /// Publish the freshly checked original Stop under this preparation's idle epoch.
    /// # Errors
    /// Refuse changed or occupied binding authority while holding the target gate.
    fn activate_scope(self, stop: StopHandle) -> Result<ActivePower<'target>, Failure> {
        let mut state: MutexGuard<'_, TargetState> =
            self.target.state.lock().map_err(|_| Failure::Control)?;
        if state.binding.is_some() || state.epoch != Some(self.epoch) {
            return Err(Failure::Control);
        }
        state.epoch = self.epoch.checked_add(1);
        let epoch: u64 = state.epoch.ok_or(Failure::Control)?;
        let preceding_idle: ManagedPowerObservation = if std::mem::take(&mut state.idle_delivery) {
            ManagedPowerObservation::Invalidated
        } else {
            ManagedPowerObservation::NoEventObserved
        };
        state.binding = Some(Binding {
            epoch,
            stop,
            delivered: false,
            #[cfg(all(test, any(windows, target_os = "linux")))]
            resume_after_receiving: false,
        });
        Ok(ActivePower {
            target: self.target,
            epoch: Some(epoch),
            preceding_idle,
        })
    }
}

impl ActivePower<'_> {
    /// Read the closed idle interval without consuming this activation's Stop or delivery.
    /// Only a caller retaining one subscription across both jobs can use it as gap evidence.
    pub(super) const fn preceding_idle(&self) -> ManagedPowerObservation {
        self.preceding_idle
    }

    /// Independent nonblocking observation of the actual original target gate.
    #[cfg(all(test, any(windows, target_os = "linux")))]
    pub(super) fn receiving_gate_is_held(&self) -> bool {
        self.target.receiving_gate_is_held()
    }

    /// Retain the original target gate across a consuming receiving transition.
    pub(super) fn lock_observed<'a>(
        &'a self,
        scope: &'a Arc<StopScope>,
    ) -> PowerObservationGuard<'a> {
        let locked: LockResult<MutexGuard<'_, TargetState>> = self.target.state.lock();
        let poisoned: bool = locked.is_err();
        let state: MutexGuard<'_, TargetState> = locked.unwrap_or_else(PoisonError::into_inner);
        PowerObservationGuard {
            state,
            epoch: self.epoch,
            scope,
            poisoned,
        }
    }

    /// Serialize the receiving decision with delivery to the exact original Stop owner.
    /// A foreign Stop owner supplies no observation. Only the synchronous receipt
    /// decision runs under this gate, in target, Stop, then source-policy order.
    /// # Panics
    /// In a scripted test, fail if the selected post-receiving delivery fails.
    pub(super) fn while_observed<T>(
        &self,
        scope: &Arc<StopScope>,
        decide: impl FnOnce(Option<ManagedPowerObservation>) -> T,
    ) -> T {
        let guard: PowerObservationGuard<'_> = self.lock_observed(scope);
        let observation: Option<ManagedPowerObservation> = guard.observation();
        let result: T = decide(observation);
        #[cfg(all(test, any(windows, target_os = "linux")))]
        let resume: bool = observation == Some(ManagedPowerObservation::NoEventObserved)
            && guard
                .state
                .binding
                .as_ref()
                .is_some_and(|binding: &Binding| binding.resume_after_receiving);
        drop(guard);
        // Exercise the real event path outside the decision lock and before detach.
        #[cfg(all(test, any(windows, target_os = "linux")))]
        if resume {
            assert!(self.target.deliver(PowerEvent::AutomaticResume).is_ok());
        }
        result
    }

    /// Observe delivery and detach this exact binding in one target transaction.
    /// Consume the lease without acknowledging any worker or native completion.
    pub(super) fn retire(mut self) -> ManagedPowerObservation {
        self.detach()
    }

    /// Retire once even on a poisoned gate. Keep recorded delivery on refusal.
    /// The owner holds no Stop guard and leaves any other binding untouched.
    fn detach(&mut self) -> ManagedPowerObservation {
        let Some(epoch): Option<u64> = self.epoch.take() else {
            return ManagedPowerObservation::Unavailable;
        };
        let locked: LockResult<MutexGuard<'_, TargetState>> = self.target.state.lock();
        let poisoned: bool = locked.is_err();
        let mut state: MutexGuard<'_, TargetState> = locked.unwrap_or_else(PoisonError::into_inner);
        let Some(binding): Option<&Binding> = state
            .binding
            .as_ref()
            .filter(|binding: &&Binding| binding.epoch == epoch)
        else {
            return ManagedPowerObservation::Unavailable;
        };
        let observation: ManagedPowerObservation = state.observation(binding, poisoned);
        state.binding = None;
        observation
    }
}

impl TargetState {
    /// Classify the exact observed binding without changing its Stop or epoch.
    fn observation(&self, binding: &Binding, poisoned: bool) -> ManagedPowerObservation {
        if binding.delivered {
            ManagedPowerObservation::Invalidated
        } else if poisoned || self.epoch != Some(binding.epoch) {
            ManagedPowerObservation::Unavailable
        } else {
            ManagedPowerObservation::NoEventObserved
        }
    }
}

impl Drop for ActivePower<'_> {
    /// Detach the exact original binding on refusal before a report can be made.
    fn drop(&mut self) {
        let _observation: ManagedPowerObservation = self.detach();
    }
}

#[cfg(test)]
mod tests {
    use std::any::Any;
    use std::sync::{Arc, Mutex, MutexGuard};
    use std::thread::{self, Scope, ScopedJoinHandle};

    use super::super::{StopDisposition, StopScope};
    use super::{
        ActivePower, Failure, ManagedPowerObservation, PowerEvent, PowerTarget, PreparedPower,
        StopHandle, TargetState,
    };

    /// Create the original latch used by the actual cooperative Stop path.
    fn original_stop() -> StopHandle {
        StopHandle {
            scope: Arc::new(StopScope::new()),
        }
    }

    /// Exercise the exact observer target from a separate producer thread.
    ///
    /// # Errors
    /// Refuse a failed spawn, join or target delivery.
    fn deliver_from_producer(target: &PowerTarget) -> Result<(), Failure> {
        thread::scope(|scope: &Scope<'_, '_>| -> Result<(), Failure> {
            let callback: ScopedJoinHandle<'_, Result<(), Failure>> = thread::Builder::new()
                .spawn_scoped(scope, || target.deliver(PowerEvent::AutomaticResume))
                .map_err(|_| Failure::Control)?;
            callback.join().map_err(|_| Failure::Control)?
        })
    }

    /// Close the actual gate by unwinding while it is held without changing its value.
    ///
    /// # Errors
    /// Refuse absent actual poison or failed acquisition.
    pub(super) fn poison<T: std::panic::RefUnwindSafe>(gate: &Mutex<T>) -> Result<(), Failure> {
        let caught: Result<Result<(), Failure>, Box<dyn Any + Send>> =
            std::panic::catch_unwind(|| -> Result<(), Failure> {
                let _guard: MutexGuard<'_, T> = gate.try_lock().map_err(|_| Failure::Control)?;
                std::panic::resume_unwind(Box::new(()));
            });
        if caught.is_err() && gate.is_poisoned() {
            Ok(())
        } else {
            Err(Failure::Control)
        }
    }

    /// Admit history only under the actual target and Stop identity.
    /// # Errors
    /// Preserve actual target preparation or attachment failure.
    /// # Panics
    /// Reject a same-shaped foreign scope that obtains the original observation.
    #[test]
    fn joined_power_observation_requires_the_original_stop_scope() -> Result<(), Failure> {
        let target: PowerTarget = PowerTarget::new();
        let original: StopHandle = original_stop();
        let active: ActivePower<'_> = target.prepare()?.activate_scope(original.clone())?;
        let foreign: StopHandle = original_stop();
        assert_eq!(active.while_observed(&foreign.scope, |value| value), None);
        assert_eq!(
            active.while_observed(&original.scope, |value| value),
            Some(ManagedPowerObservation::NoEventObserved)
        );
        assert_eq!(active.retire(), ManagedPowerObservation::NoEventObserved);
        Ok(())
    }

    /// A delivery between preparation and attach on another thread refuses the old epoch.
    /// # Errors
    /// Propagate target, binding, or callback-thread refusal.
    /// # Panics
    /// Fail if an idle event leaves the old preparation current or an active event misses its Stop.
    #[test]
    fn idle_delivery_invalidates_earlier_preparation() -> Result<(), Failure> {
        let target: PowerTarget = PowerTarget::new();
        assert!(matches!(
            target.lock_after_pass(),
            Err(ManagedPowerObservation::Unavailable)
        ));
        let stale: PreparedPower<'_> = target.prepare()?;
        deliver_from_producer(&target)?;
        assert!(matches!(
            target.lock_after_pass(),
            Err(ManagedPowerObservation::Invalidated)
        ));
        let original: StopHandle = original_stop();
        assert!(matches!(
            stale.activate_scope(original.clone()),
            Err(Failure::Control)
        ));
        assert_eq!(original.request_stop(), Ok(StopDisposition::Latched));

        let _abandoned: PreparedPower<'_> = target.prepare()?;
        let current: StopHandle = original_stop();
        let active: ActivePower<'_> = target.prepare()?.activate_scope(current.clone())?;
        assert!(matches!(
            target.lock_after_pass(),
            Err(ManagedPowerObservation::Unavailable)
        ));
        assert_eq!(
            active.preceding_idle(),
            ManagedPowerObservation::Invalidated
        );
        assert!(!current.scope.lock()?.is_stopped());
        deliver_from_producer(&target)?;
        deliver_from_producer(&target)?;
        assert_eq!(current.request_stop(), Ok(StopDisposition::AlreadyLatched));
        assert_eq!(active.retire(), ManagedPowerObservation::Invalidated);
        let next: ActivePower<'_> = target.prepare()?.activate_scope(original_stop())?;
        assert_eq!(
            next.preceding_idle(),
            ManagedPowerObservation::NoEventObserved
        );
        assert_eq!(next.retire(), ManagedPowerObservation::NoEventObserved);
        assert!(target.lock_after_pass().is_ok());
        Ok(())
    }

    /// Refuse a fresh binding between delivered suspend and resume notifications.
    /// # Errors
    /// Preserve attachment or delivery refusal.
    /// # Panics
    /// Fail if a delivered suspend misses the active Stop or permits fresh preparation,
    /// or if the automatic resume reuses the preceding preparation or Stop scope.
    #[test]
    fn observed_suspend_refuses_preparation_until_automatic_resume() -> Result<(), Failure> {
        let target: PowerTarget = PowerTarget::new();
        let stale: PreparedPower<'_> = target.prepare()?;
        let original: StopHandle = original_stop();
        let active: ActivePower<'_> = target.prepare()?.activate_scope(original.clone())?;

        target.deliver(PowerEvent::Suspending)?;
        assert_eq!(original.request_stop(), Ok(StopDisposition::AlreadyLatched));
        drop(active);
        assert!(matches!(target.prepare(), Err(Failure::Control)));
        target.deliver(PowerEvent::Suspending)?;
        assert!(matches!(target.prepare(), Err(Failure::Control)));

        target.deliver(PowerEvent::AutomaticResume)?;
        let successor: StopHandle = original_stop();
        assert!(matches!(
            stale.activate_scope(successor.clone()),
            Err(Failure::Control)
        ));
        let _active: ActivePower<'_> = target.prepare()?.activate_scope(successor.clone())?;
        assert!(!successor.scope.lock()?.is_stopped());
        Ok(())
    }

    /// Keep the first binding exclusive and only Stop the successor after its attachment.
    /// # Errors
    /// Propagate target, binding, or callback-thread refusal.
    /// # Panics
    /// Fail if a retired preparation or Stop handle interferes with the next active scope.
    #[test]
    fn retirement_fences_old_preparation_and_stop_scope() -> Result<(), Failure> {
        let target: PowerTarget = PowerTarget::new();
        let prepared: PreparedPower<'_> = target.prepare()?;
        let duplicate: PreparedPower<'_> = target.prepare()?;
        let first: StopHandle = original_stop();
        let active: ActivePower<'_> = prepared.activate_scope(first.clone())?;
        assert!(matches!(target.prepare(), Err(Failure::Control)));
        assert_eq!(active.retire(), ManagedPowerObservation::NoEventObserved);

        let second: StopHandle = original_stop();
        assert!(matches!(
            duplicate.activate_scope(second.clone()),
            Err(Failure::Control)
        ));
        let successor: ActivePower<'_> = target.prepare()?.activate_scope(second.clone())?;
        assert_eq!(first.request_stop(), Ok(StopDisposition::Latched));
        assert!(!second.scope.lock()?.is_stopped());
        drop(successor);

        let third: StopHandle = original_stop();
        let successor: ActivePower<'_> = target.prepare()?.activate_scope(third.clone())?;
        deliver_from_producer(&target)?;
        assert!(!second.scope.lock()?.is_stopped());
        assert_eq!(third.request_stop(), Ok(StopDisposition::AlreadyLatched));
        assert_eq!(successor.retire(), ManagedPowerObservation::Invalidated);
        Ok(())
    }

    /// The final usable activation still gets stopped when delivery exhausts its epoch.
    /// # Errors
    /// Propagate fixture and original binding refusal.
    /// # Panics
    /// Fail if exhaustion skips the active Stop or reopens the target.
    #[test]
    fn exhausted_epoch_keeps_stop_delivery_and_refuses_reissue() -> Result<(), Failure> {
        let target: PowerTarget = PowerTarget::new();
        target.state.lock().map_err(|_| Failure::Control)?.epoch = Some(u64::MAX - 1);
        let original: StopHandle = original_stop();
        let active: ActivePower<'_> = target.prepare()?.activate_scope(original.clone())?;
        assert!(!original.scope.lock()?.is_stopped());
        assert_eq!(
            target.deliver(PowerEvent::AutomaticResume),
            Err(Failure::Control)
        );
        assert_eq!(original.request_stop(), Ok(StopDisposition::AlreadyLatched));
        assert_eq!(active.retire(), ManagedPowerObservation::Invalidated);
        assert!(matches!(target.prepare(), Err(Failure::Control)));
        assert!(matches!(
            target.lock_after_pass(),
            Err(ManagedPowerObservation::Unavailable)
        ));
        assert_eq!(
            target.deliver(PowerEvent::AutomaticResume),
            Err(Failure::Control)
        );
        Ok(())
    }

    /// Poison permits only best-effort withdrawal and original lease retirement.
    /// # Errors
    /// Propagate original attachment or poison setup refusal.
    /// # Panics
    /// Fail if poison prevents the withdrawal attempt, exact detach, or final admission refusal.
    #[test]
    fn poisoned_target_still_requests_stop_without_reopening() -> Result<(), Failure> {
        let target: PowerTarget = PowerTarget::new();
        let original: StopHandle = original_stop();
        let active: ActivePower<'_> = target.prepare()?.activate_scope(original.clone())?;
        poison(&target.state)?;
        assert_eq!(
            target.deliver(PowerEvent::AutomaticResume),
            Err(Failure::Control)
        );
        assert_eq!(original.request_stop(), Ok(StopDisposition::AlreadyLatched));
        assert_eq!(active.retire(), ManagedPowerObservation::Invalidated);
        let state: MutexGuard<'_, TargetState> = target
            .state
            .lock()
            .err()
            .ok_or(Failure::Control)?
            .into_inner();
        assert!(state.binding.is_none());
        drop(state);
        assert!(matches!(target.prepare(), Err(Failure::Control)));
        Ok(())
    }

    /// An unobservable gate may retire its binding but cannot report an event-free history.
    /// # Errors
    /// Propagate setup and original binding refusal.
    /// # Panics
    /// Fail if poisoned evidence establishes an event-free observation or retains the binding.
    #[test]
    fn poisoned_retirement_without_delivery_is_unavailable() -> Result<(), Failure> {
        let target: PowerTarget = PowerTarget::new();
        let active: ActivePower<'_> = target.prepare()?.activate_scope(original_stop())?;
        poison(&target.state)?;
        assert_eq!(active.retire(), ManagedPowerObservation::Unavailable);
        assert!(matches!(
            target.lock_after_pass(),
            Err(ManagedPowerObservation::Unavailable)
        ));
        let state: MutexGuard<'_, TargetState> = target
            .state
            .lock()
            .err()
            .ok_or(Failure::Control)?
            .into_inner();
        assert!(state.binding.is_none());
        Ok(())
    }

    /// A delivery to a poisoned Stop gate remains a refusal across retirement.
    /// # Errors
    /// Propagate original attachment or poison setup refusal.
    /// # Panics
    /// Fail if a failed active Stop leaves the target eligible for another preparation.
    #[test]
    fn failed_active_stop_closes_later_admission() -> Result<(), Failure> {
        let target: PowerTarget = PowerTarget::new();
        let original: StopHandle = original_stop();
        let active: ActivePower<'_> = target.prepare()?.activate_scope(original.clone())?;
        poison(&original.scope.stopped)?;
        assert_eq!(
            target.deliver(PowerEvent::AutomaticResume),
            Err(Failure::Control)
        );
        assert_eq!(active.retire(), ManagedPowerObservation::Invalidated);
        assert!(matches!(target.prepare(), Err(Failure::Control)));
        Ok(())
    }
}

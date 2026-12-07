// SPDX-License-Identifier: GPL-3.0-only
//! UI-thread ownership of the bounded About update simulation.

use std::{
    cell::RefCell,
    rc::{Rc, Weak},
    time::Duration,
};

use slint::{ComponentHandle, Timer, TimerMode};

use super::{
    AppWindow, BindingState, ProjectionGuard, SessionPage,
    generated::{UpdateCheckScenario, UpdatePreview, UpdateStage},
};

/// Closed, code-owned fixture selection; generated enum values grant no authority.
#[derive(Clone, Copy, Default, Eq, PartialEq)]
enum CheckScenario {
    /// A checked fixture offer is available.
    #[default]
    Available,
    /// A successful current check found no eligible update.
    NoUpdate,
    /// The simulated metadata transport is unavailable.
    Offline,
    /// The simulated metadata is expired.
    MetadataExpired,
    /// The simulated trusted time is unavailable.
    TimeUnavailable,
    /// The simulated installed identity is unknown.
    IdentityUnknown,
    /// An external management policy owns updating.
    ExternallyManaged,
    /// The sample acknowledgement is lost; reconciliation finds installation.
    UnknownInstalled,
    /// The sample acknowledgement is lost; reconciliation finds no effect.
    UnknownNoEffect,
}

impl CheckScenario {
    /// Admit only the nine code-owned raw choices, preserving state on rejection.
    const fn from_raw(choice: i32) -> Option<Self> {
        match choice {
            0 => Some(Self::Available),
            1 => Some(Self::NoUpdate),
            2 => Some(Self::Offline),
            3 => Some(Self::MetadataExpired),
            4 => Some(Self::TimeUnavailable),
            5 => Some(Self::IdentityUnknown),
            6 => Some(Self::ExternallyManaged),
            7 => Some(Self::UnknownInstalled),
            8 => Some(Self::UnknownNoEffect),
            _ => None,
        }
    }

    /// Project the accepted choice without deriving behavior from display labels.
    const fn projection(self) -> UpdateCheckScenario {
        match self {
            Self::Available => UpdateCheckScenario::Available,
            Self::NoUpdate => UpdateCheckScenario::NoUpdate,
            Self::Offline => UpdateCheckScenario::Offline,
            Self::MetadataExpired => UpdateCheckScenario::MetadataExpired,
            Self::TimeUnavailable => UpdateCheckScenario::TimeUnavailable,
            Self::IdentityUnknown => UpdateCheckScenario::IdentityUnknown,
            Self::ExternallyManaged => UpdateCheckScenario::ExternallyManaged,
            Self::UnknownInstalled => UpdateCheckScenario::UnknownInstalled,
            Self::UnknownNoEffect => UpdateCheckScenario::UnknownNoEffect,
        }
    }

    /// Resolve the frozen fixture check; three choices produce one exact offer.
    const fn finish(self) -> Phase {
        match self {
            Self::Available => Phase::Offered(SampleOffer::CHECKED),
            Self::NoUpdate => Phase::NoUpdate,
            Self::Offline => Phase::Offline,
            Self::MetadataExpired => Phase::MetadataExpired,
            Self::TimeUnavailable => Phase::TimeUnavailable,
            Self::IdentityUnknown => Phase::IdentityUnknown,
            Self::ExternallyManaged => Phase::ExternallyManaged,
            Self::UnknownInstalled => Phase::Offered(SampleOffer {
                outcome: SampleOutcome::UnknownInstalled,
                ..SampleOffer::CHECKED
            }),
            Self::UnknownNoEffect => Phase::Offered(SampleOffer {
                outcome: SampleOutcome::UnknownNoEffect,
                ..SampleOffer::CHECKED
            }),
        }
    }
}

/// A closed simulation result, frozen with the checked offer before consent.
#[derive(Clone, Copy)]
enum SampleOutcome {
    /// The ordinary sample install finishes with a known result.
    KnownInstalled,
    /// Only reconciliation confirms the sample installation completed.
    UnknownInstalled,
    /// Only reconciliation confirms the sample installation had no effect.
    UnknownNoEffect,
}

/// One fixed sample release version with three numeric components.
#[derive(Clone, Copy, Eq, PartialEq)]
struct SampleVersion([u16; 3]);

impl SampleVersion {
    /// Render the exact sample identity as a display value.
    fn display(self) -> slint::SharedString {
        let [major, minor, patch] = self.0;
        format!("{major}.{minor}.{patch}").into()
    }
}

/// Channel identity for the approved fixture.
#[derive(Clone, Copy)]
enum SampleChannel {
    /// The fixed Stable channel.
    Stable,
}

impl SampleChannel {
    /// Return the display name of the sample channel.
    const fn display(self) -> &'static str {
        match self {
            Self::Stable => "Stable",
        }
    }
}

/// The conditions described by the single reviewed offer message.
#[derive(Clone, Copy)]
enum SampleTerms {
    /// An unmetered, non-roaming connection without external management.
    UnmeteredNonRoamingUnmanaged,
}

/// The material fixture terms are fixed by the code and the dedicated offer copy.
#[derive(Clone, Copy)]
struct SampleOffer {
    /// Currently installed sample version.
    installed: SampleVersion,
    /// Complete package version offered once for this generation.
    target: SampleVersion,
    /// Release channel attached to this target.
    channel: SampleChannel,
    /// Exact sample package size in bytes.
    bytes: u32,
    /// Material conditions bound to the offered copy and decision.
    terms: SampleTerms,
    /// The code-owned eventual result of this one simulated attempt.
    outcome: SampleOutcome,
}

impl SampleOffer {
    /// Immutable package facts and conditions for the checked fixture.
    const CHECKED: Self = Self {
        installed: SampleVersion([1, 0, 0]),
        target: SampleVersion([1, 1, 0]),
        channel: SampleChannel::Stable,
        bytes: 12_582_912,
        terms: SampleTerms::UnmeteredNonRoamingUnmanaged,
        outcome: SampleOutcome::KnownInstalled,
    };

    /// Select the offer view whose text discloses these exact conditions.
    const fn offer_stage(self) -> UpdateStage {
        match self.terms {
            SampleTerms::UnmeteredNonRoamingUnmanaged => UpdateStage::Offered,
        }
    }
}

/// Consent consumes the offer and carries its identity through progress.
#[derive(Default)]
enum Phase {
    /// Ready for a fresh check with no outstanding offer.
    #[default]
    Idle,
    /// One pending check for the active About visit.
    Checking(CheckScenario),
    /// Unconsumed material terms for the current visit.
    Offered(SampleOffer),
    /// Consent has been consumed and simulated download is active.
    Downloading(SampleOffer),
    /// Simulated verification of the same package is active.
    Verifying(SampleOffer),
    /// Simulated installation of the same package is active.
    Installing(SampleOffer),
    /// All simulated steps completed and the timer has retired.
    Complete,
    /// The acknowledgement was lost; no new installation may start.
    OutcomeUnknown(SampleOffer),
    /// Read-only sample reconciliation is in progress.
    Reconciling(SampleOffer),
    /// Reconciliation confirmed that this sample installation completed.
    Installed(SampleOffer),
    /// Reconciliation confirmed that this sample installation had no effect.
    NoEffect(SampleOffer),
    /// A pre-install operation was cancelled and its timer retired.
    Cancelled,
    /// A successful current fixture check found no eligible update.
    NoUpdate,
    /// Metadata could not be retrieved in this fixture.
    Offline,
    /// Expired metadata cannot establish current eligibility.
    MetadataExpired,
    /// Trusted time is unavailable in this fixture.
    TimeUnavailable,
    /// Installed product identity is unknown in this fixture.
    IdentityUnknown,
    /// External management blocks this fixture's update offer.
    ExternallyManaged,
}

impl Phase {
    /// Only idle and terminal states admit another check or scenario selection.
    const fn ready(&self) -> bool {
        match self {
            Self::Idle
            | Self::Complete
            | Self::Installed(_)
            | Self::NoEffect(_)
            | Self::Cancelled
            | Self::NoUpdate
            | Self::Offline
            | Self::MetadataExpired
            | Self::TimeUnavailable
            | Self::IdentityUnknown
            | Self::ExternallyManaged => true,
            Self::Checking(_)
            | Self::Offered(_)
            | Self::Downloading(_)
            | Self::Verifying(_)
            | Self::Installing(_)
            | Self::OutcomeUnknown(_)
            | Self::Reconciling(_) => false,
        }
    }
}

/// Identify which arm owns a tick. The check arm cannot advance consented work.
#[derive(Clone, Copy)]
enum Arm {
    /// Resolves the pending fixture check in the active visit.
    Check,
    /// Advances steps only after consent.
    Progress,
    /// Resolves an unknown sample result without repeating installation.
    Reconcile,
}

/// The accepted About-only state and sole pending timer for one UI session.
#[derive(Default)]
pub(super) struct UpdatePreviewState {
    /// Monotonic operation identity. Zero is reserved for session construction.
    generation: i32,
    /// Accepted fixture choice, copied into each pending check at its start.
    scenario: CheckScenario,
    /// Fixed target whose installation this session has confirmed.
    confirmed_installed_target: Option<SampleVersion>,
    /// Sole accepted phase and current offer custody.
    phase: Phase,
    /// At most one scheduled arm, with weak references to the UI owner.
    timer: Option<Timer>,
}

impl UpdatePreviewState {
    /// Project current facts from the same offer value that consent consumes.
    fn projection(&self) -> UpdatePreview {
        let (stage, offer): (UpdateStage, Option<SampleOffer>) = match self.phase {
            Phase::Idle => (UpdateStage::Idle, None),
            Phase::Checking(_) => (UpdateStage::Checking, None),
            Phase::Offered(offer) => (offer.offer_stage(), Some(offer)),
            Phase::Downloading(offer) => (UpdateStage::Downloading, Some(offer)),
            Phase::Verifying(offer) => (UpdateStage::Verifying, Some(offer)),
            Phase::Installing(offer) => (UpdateStage::Installing, Some(offer)),
            Phase::Complete => (UpdateStage::Complete, None),
            Phase::OutcomeUnknown(offer) => (UpdateStage::OutcomeUnknown, Some(offer)),
            Phase::Reconciling(offer) => (UpdateStage::Reconciling, Some(offer)),
            Phase::Installed(offer) => (UpdateStage::Installed, Some(offer)),
            Phase::NoEffect(offer) => (UpdateStage::NoEffect, Some(offer)),
            Phase::Cancelled => (UpdateStage::Cancelled, None),
            Phase::NoUpdate => (UpdateStage::NoUpdate, None),
            Phase::Offline => (UpdateStage::Offline, None),
            Phase::MetadataExpired => (UpdateStage::MetadataExpired, None),
            Phase::TimeUnavailable => (UpdateStage::TimeUnavailable, None),
            Phase::IdentityUnknown => (UpdateStage::IdentityUnknown, None),
            Phase::ExternallyManaged => (UpdateStage::ExternallyManaged, None),
        };
        let mut preview: UpdatePreview = UpdatePreview {
            generation: self.generation,
            scenario: self.scenario.projection(),
            stage,
            ..UpdatePreview::default()
        };
        if let Some(offer) = offer {
            preview.installed = match self.phase {
                Phase::OutcomeUnknown(_) | Phase::Reconciling(_) => slint::SharedString::default(),
                Phase::Installed(_) => offer.target.display(),
                _ => offer.installed.display(),
            };
            preview.target = offer.target.display();
            preview.channel = offer.channel.display().into();
            preview.size = format!("{} B", offer.bytes).into();
        }
        preview
    }
}

/// Install receiver bindings with weak window and owner handles.
pub(super) fn install(window: &AppWindow, state: &Rc<RefCell<BindingState>>) {
    let weak: slint::Weak<AppWindow> = window.as_weak();
    let owner: Weak<RefCell<BindingState>> = Rc::downgrade(state);
    window.on_preview_update_scenario(move |choice| {
        if let (Some(window), Some(state)) = (weak.upgrade(), owner.upgrade()) {
            select_scenario(&window, &state, choice);
        }
    });
    let weak: slint::Weak<AppWindow> = window.as_weak();
    let owner: Weak<RefCell<BindingState>> = Rc::downgrade(state);
    window.on_preview_update_check(move || {
        if let (Some(window), Some(state)) = (weak.upgrade(), owner.upgrade()) {
            check(&window, &state);
        }
    });
    let weak: slint::Weak<AppWindow> = window.as_weak();
    let owner: Weak<RefCell<BindingState>> = Rc::downgrade(state);
    window.on_preview_update_yes(move |generation| {
        if let (Some(window), Some(state)) = (weak.upgrade(), owner.upgrade()) {
            resolve(&window, &state, generation, Decision::Accept);
        }
    });
    let weak: slint::Weak<AppWindow> = window.as_weak();
    let owner: Weak<RefCell<BindingState>> = Rc::downgrade(state);
    window.on_preview_update_later(move |generation| {
        if let (Some(window), Some(state)) = (weak.upgrade(), owner.upgrade()) {
            resolve(&window, &state, generation, Decision::Dismiss);
        }
    });
    let weak: slint::Weak<AppWindow> = window.as_weak();
    let owner: Weak<RefCell<BindingState>> = Rc::downgrade(state);
    window.on_preview_update_cancel(move |generation| {
        if let (Some(window), Some(state)) = (weak.upgrade(), owner.upgrade()) {
            cancel(&window, &state, generation);
        }
    });
    let weak: slint::Weak<AppWindow> = window.as_weak();
    let owner: Weak<RefCell<BindingState>> = Rc::downgrade(state);
    window.on_preview_update_reconcile(move |generation| {
        if let (Some(window), Some(state)) = (weak.upgrade(), owner.upgrade()) {
            reconcile(&window, &state, generation);
        }
    });
}

/// Change the next fixture only on visible About while no operation is active.
fn select_scenario(window: &AppWindow, state: &RefCell<BindingState>, choice: i32) {
    let Some(_guard) = ProjectionGuard::enter(state) else {
        return;
    };
    if !offer_visible(window) {
        return;
    }
    let Some(scenario) = CheckScenario::from_raw(choice) else {
        return;
    };
    let preview: UpdatePreview = {
        let mut owner: std::cell::RefMut<'_, BindingState> = state.borrow_mut();
        if owner.navigation.page() != SessionPage::About || !owner.updates.phase.ready() {
            return;
        }
        if owner.updates.scenario != scenario {
            owner.updates.scenario = scenario;
            owner.updates.confirmed_installed_target = None;
            // A previous result described the previous fixture. Clear its view
            // rather than combine it with a newly selected sample condition.
            owner.updates.phase = Phase::Idle;
        }
        owner.updates.projection()
    };
    apply(window, preview);
}

/// Cancel only the current pre-install sample and retire its timer.
fn cancel(window: &AppWindow, state: &Rc<RefCell<BindingState>>, generation: i32) {
    let Some(_guard) = ProjectionGuard::enter(state) else {
        return;
    };
    if !offer_visible(window) {
        return;
    }
    let (preview, timer): (UpdatePreview, Option<Timer>) = {
        let mut owner: std::cell::RefMut<'_, BindingState> = state.borrow_mut();
        if owner.navigation.page() != SessionPage::About
            || owner.updates.generation != generation
            || !matches!(
                owner.updates.phase,
                Phase::Checking(_) | Phase::Downloading(_) | Phase::Verifying(_)
            )
        {
            return;
        }
        owner.updates.phase = Phase::Cancelled;
        (owner.updates.projection(), owner.updates.timer.take())
    };
    drop(timer);
    apply(window, preview);
}

/// Invalidate an unconfirmed check or offer when About leaves view.
pub(super) fn leave_about(window: &AppWindow, state: &RefCell<BindingState>) {
    let retired: Option<(Option<Timer>, UpdatePreview)> = {
        let mut owner: std::cell::RefMut<'_, BindingState> = state.borrow_mut();
        let updates: &mut UpdatePreviewState = &mut owner.updates;
        if matches!(updates.phase, Phase::Checking(_) | Phase::Offered(_)) {
            updates.phase = Phase::Idle;
            Some((updates.timer.take(), updates.projection()))
        } else {
            None
        }
    };
    if let Some((timer, preview)) = retired {
        drop(timer);
        apply(window, preview);
    }
}

/// The Windows receiver also requires the actual window to be visible.
fn offer_visible(window: &AppWindow) -> bool {
    #[cfg(windows)]
    {
        window.window().is_visible()
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        true
    }
}

/// Start one fresh check while About is the accepted navigation destination.
fn check(window: &AppWindow, state: &Rc<RefCell<BindingState>>) {
    let Some(_guard) = ProjectionGuard::enter(state) else {
        return;
    };
    if !offer_visible(window) {
        return;
    }
    let preview: UpdatePreview = {
        let mut owner: std::cell::RefMut<'_, BindingState> = state.borrow_mut();
        if owner.navigation.page() != SessionPage::About || !owner.updates.phase.ready() {
            return;
        }
        let Some(generation) = owner.updates.generation.checked_add(1) else {
            return;
        };
        // This fixture has one fixed target. Keep its confirmed installation
        // across checks until the operator selects a different sample scenario.
        let scenario: CheckScenario =
            if owner.updates.confirmed_installed_target == Some(SampleOffer::CHECKED.target) {
                CheckScenario::NoUpdate
            } else {
                owner.updates.scenario
            };
        owner.updates.generation = generation;
        owner.updates.phase = Phase::Checking(scenario);
        owner.updates.projection()
    };
    arm(window, state, preview.generation, Arm::Check);
    apply(window, preview);
}

/// The two permitted transitions from an active, unconsumed offer.
#[derive(Clone, Copy)]
enum Decision {
    /// Consume the current offer and start simulated download.
    Accept,
    /// Close the current offer without consent.
    Dismiss,
}

/// Reject stale or wrong-page decisions before changing the accepted state.
fn resolve(
    window: &AppWindow,
    state: &Rc<RefCell<BindingState>>,
    generation: i32,
    decision: Decision,
) {
    let Some(_guard) = ProjectionGuard::enter(state) else {
        return;
    };
    if !offer_visible(window) {
        return;
    }
    let preview: UpdatePreview = {
        let mut owner: std::cell::RefMut<'_, BindingState> = state.borrow_mut();
        if owner.navigation.page() != SessionPage::About || owner.updates.generation != generation {
            return;
        }
        let Phase::Offered(offer) = owner.updates.phase else {
            return;
        };
        owner.updates.phase = match decision {
            Decision::Accept => Phase::Downloading(offer),
            Decision::Dismiss => Phase::Idle,
        };
        owner.updates.projection()
    };
    if matches!(decision, Decision::Accept) {
        arm(window, state, generation, Arm::Progress);
    }
    apply(window, preview);
}

/// Check only the current unknown sample attempt; never repeat its install arm.
fn reconcile(window: &AppWindow, state: &Rc<RefCell<BindingState>>, generation: i32) {
    let Some(_guard) = ProjectionGuard::enter(state) else {
        return;
    };
    if !offer_visible(window) {
        return;
    }
    let preview: UpdatePreview = {
        let mut owner: std::cell::RefMut<'_, BindingState> = state.borrow_mut();
        if owner.navigation.page() != SessionPage::About || owner.updates.generation != generation {
            return;
        }
        let Phase::OutcomeUnknown(offer) = owner.updates.phase else {
            return;
        };
        owner.updates.phase = Phase::Reconciling(offer);
        owner.updates.projection()
    };
    arm(window, state, generation, Arm::Reconcile);
    apply(window, preview);
}

/// Schedule the admitted check or progress arm. The caller holds the guard.
fn arm(window: &AppWindow, state: &Rc<RefCell<BindingState>>, generation: i32, arm: Arm) {
    const STEP: Duration = Duration::from_millis(400);
    let weak: slint::Weak<AppWindow> = window.as_weak();
    let owner: Weak<RefCell<BindingState>> = Rc::downgrade(state);
    let timer: Timer = Timer::default();
    timer.start(TimerMode::Repeated, STEP, move || {
        if let (Some(window), Some(state)) = (weak.upgrade(), owner.upgrade()) {
            tick(&state, &window, generation, arm);
        }
    });
    state.borrow_mut().updates.timer = Some(timer);
}

/// Publish an offer only in view. Already-consented progress survives navigation.
fn tick(state: &RefCell<BindingState>, window: &AppWindow, generation: i32, arm: Arm) {
    let Some(_guard) = ProjectionGuard::enter(state) else {
        return;
    };
    let check_arm: bool = matches!(arm, Arm::Check);
    let visible: bool = !check_arm || offer_visible(window);
    let (preview, timer): (UpdatePreview, Option<Timer>) = {
        let mut owner: std::cell::RefMut<'_, BindingState> = state.borrow_mut();
        if owner.updates.generation != generation
            || (check_arm && owner.navigation.page() != SessionPage::About)
        {
            return;
        }
        let updates: &mut UpdatePreviewState = &mut owner.updates;
        updates.phase = match (&updates.phase, arm) {
            (Phase::Checking(scenario), Arm::Check) if visible => scenario.finish(),
            (Phase::Checking(_), Arm::Check) => Phase::Idle,
            (Phase::Downloading(offer), Arm::Progress) => Phase::Verifying(*offer),
            (Phase::Verifying(offer), Arm::Progress) => Phase::Installing(*offer),
            (Phase::Installing(offer), Arm::Progress) => match offer.outcome {
                SampleOutcome::KnownInstalled => Phase::Complete,
                SampleOutcome::UnknownInstalled | SampleOutcome::UnknownNoEffect => {
                    Phase::OutcomeUnknown(*offer)
                }
            },
            (Phase::Reconciling(offer), Arm::Reconcile) => match offer.outcome {
                SampleOutcome::UnknownInstalled => Phase::Installed(*offer),
                SampleOutcome::UnknownNoEffect => Phase::NoEffect(*offer),
                SampleOutcome::KnownInstalled => return,
            },
            _ => return,
        };
        let confirmed_target: Option<SampleVersion> = match &updates.phase {
            Phase::Complete => Some(SampleOffer::CHECKED.target),
            Phase::Installed(offer) => Some(offer.target),
            _ => None,
        };
        if let Some(target) = confirmed_target {
            updates.confirmed_installed_target = Some(target);
        }
        let timer: Option<Timer> = if updates.phase.ready()
            || matches!(updates.phase, Phase::Offered(_) | Phase::OutcomeUnknown(_))
        {
            updates.timer.take()
        } else {
            None
        };
        (updates.projection(), timer)
    };
    drop(timer);
    apply(window, preview);
}

/// Publish one complete About projection after releasing all state borrows.
fn apply(window: &AppWindow, preview: UpdatePreview) {
    window.set_update_preview(preview);
}

/// Drive the same receiver without wall-clock waiting in headless tests.
#[cfg(all(test, not(windows)))]
pub(super) fn advance_for_test(
    state: &Rc<RefCell<BindingState>>,
    window: &AppWindow,
    generation: i32,
) {
    let arm: Arm = match &state.borrow().updates.phase {
        Phase::Checking(_) => Arm::Check,
        Phase::Reconciling(_) => Arm::Reconcile,
        _ => Arm::Progress,
    };
    tick(state, window, generation, arm);
}

/// Observe timer custody before fixture teardown can hide an unretired timer.
#[cfg(all(test, not(windows)))]
pub(super) fn has_timer_for_test(state: &RefCell<BindingState>) -> bool {
    state.borrow().updates.timer.is_some()
}

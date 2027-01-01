//! Controlled loopback transport experiment; no service, estimator or clock effects.
//!
//! Exactly two explicit numeric loopback peers and a query lifetime are required. Initialization,
//! including OS entropy acquisition, precedes the measured active-control phase.
//! Output is a finite diagnostic projection, never an authenticated or eligible
//! synchronization sample. Native Windows teardown needs separate observations.

#![forbid(unsafe_code)]

use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::net::SocketAddr;
use std::process::ExitCode;
use std::time::Duration;

use nevrotick_engine::{
    Config, ControlHandle, ControlSchedule, ExperimentalProfile, PilotError, PilotReport,
    PreparedPilot, SendDisposition, execute, prepare,
};

#[cfg(windows)]
use windows_platform_native::{ClockAdjustment, ResumeWatch, read_clock_adjustment};

#[cfg(any(windows, test))]
#[path = "nevrotick_observe/adjustment_observation.rs"]
mod adjustment_observation;

#[cfg(any(windows, test))]
#[path = "nevrotick_observe/leap_presentation.rs"]
mod leap_presentation;

/// Finite command syntax or runtime failures; no rejected input is retained.
#[derive(Debug)]
enum CliError {
    /// Missing, repeated, oversized or unsupported command argument.
    Arguments,
    /// A numeric endpoint failed parsing; its original bytes are discarded.
    Endpoint,
    /// The output sink rejected a bounded diagnostic record.
    Output,
    /// A checked engine operation failed with a safe typed code.
    Pilot(PilotError),
    /// The requested raw adjustment read needs the native Windows adapter.
    #[cfg(not(windows))]
    AdjustmentUnavailable,
    /// The requested process presentation read needs the native Windows adapter.
    #[cfg(not(windows))]
    LeapPresentationUnavailable,
    /// Windows could not establish resume notification before acquisition.
    #[cfg(windows)]
    ResumeRegistration,
    /// The callback was disarmed but native release failed. Keep an earlier failure.
    ResumeUnregistration {
        /// Preserve the first bounded diagnostic, if observation also failed.
        primary: Option<&'static str>,
    },
}

impl CliError {
    /// Project a fixed code without endpoint text, OS messages or raw packets.
    fn as_str(&self) -> &'static str {
        match self {
            Self::Arguments => "invalid_arguments",
            Self::Endpoint => "invalid_endpoint",
            Self::Output => "diagnostic_output_failed",
            Self::Pilot(error) => error.as_str(),
            #[cfg(not(windows))]
            Self::AdjustmentUnavailable => "clock_adjustment_unavailable",
            #[cfg(not(windows))]
            Self::LeapPresentationUnavailable => "leap_presentation_unavailable",
            #[cfg(windows)]
            Self::ResumeRegistration => "resume_registration_failed",
            Self::ResumeUnregistration { primary } => {
                primary.unwrap_or("resume_unregistration_failed")
            }
        }
    }
}

/// Checked syntax before the engine's mandatory endpoint/budget construction.
struct Arguments {
    /// Two caller-selected numeric addresses; Config owns semantic admission.
    peers: [SocketAddr; 2],
    /// Requested query lifetime; Config enforces its experiment bounds.
    timeout: Duration,
    /// Optional bounded stop injection after active-control startup.
    stop_after: Option<Duration>,
    /// Optional bounded generation invalidation after active-control startup.
    invalidate_after: Option<Duration>,
    /// Explicit caller-declared experimental dates and software-clock model.
    experimental_profile: Option<ExperimentalProfile>,
    /// Request two read-only Windows adjustment observations.
    observe_adjustment: bool,
    /// Request one read-only observation of this Windows process's leap presentation.
    observe_leap_presentation: bool,
}

/// Private allowance for at most eight option/value pairs in this one CLI parse.
struct ArgumentBudget {
    /// Unconsumed complete-pair allowance; exhaustion can never wrap or reset.
    remaining_pairs: u8,
}

impl ArgumentBudget {
    /// Establish the CLI's fixed sixteen-atom allowance without reading input.
    fn for_cli() -> Self {
        Self { remaining_pairs: 8 }
    }

    /// Charge one raw option before decoding it or fetching its paired value.
    ///
    /// # Errors
    /// Reject exhaustion and preserve the previous state; repeated failure stays exhausted.
    fn charge_pair(&mut self) -> Result<(), CliError> {
        let remaining = self
            .remaining_pairs
            .checked_sub(1)
            .ok_or(CliError::Arguments)?;
        self.remaining_pairs = remaining;
        Ok(())
    }
}

/// Closed raw argument roles; callers cannot choose an arbitrary decoding budget.
#[derive(Clone, Copy)]
enum ArgumentTextKind {
    /// Option names admit at most thirty-two encoded bytes before grammar matching.
    Option,
    /// Option values admit at most one hundred twenty-eight encoded bytes.
    Value,
}

/// Admit bounded text without copying or retaining the original OS argument.
/// Check encoded byte length BEFORE UTF-8 conversion; grammar remains with the parser.
///
/// # Errors
/// Reject an over-budget or non-text argument with the same fixed syntax error.
fn argument_text(value: &OsStr, kind: ArgumentTextKind) -> Result<&str, CliError> {
    let maximum = match kind {
        ArgumentTextKind::Option => 32,
        ArgumentTextKind::Value => 128,
    };
    if value.len() > maximum {
        return Err(CliError::Arguments);
    }
    value.to_str().ok_or(CliError::Arguments)
}

/// Parse at most sixteen bounded arguments without retaining raw caller strings.
///
/// No network, file or clock mutation occurs. Endpoint meaning and timeout bounds
/// are admitted later through Config, which direct library callers also require.
///
/// # Errors
/// Reject missing/repeated options, oversized or non-text arguments, invalid
/// numeric endpoints and disallowed decimal duration syntax.
fn arguments(mut raw: impl Iterator<Item = OsString>) -> Result<Arguments, CliError> {
    let mut peers = Vec::with_capacity(2);
    let mut timeout = None;
    let mut stop_after = None;
    let mut invalidate_after = None;
    let mut experimental_profile = None;
    let mut observe_adjustment: bool = false;
    let mut observe_leap_presentation: bool = false;
    let mut budget = ArgumentBudget::for_cli();
    while let Some(option) = raw.next() {
        budget.charge_pair()?;
        let option = argument_text(&option, ArgumentTextKind::Option)?;
        let value = raw.next().ok_or(CliError::Arguments)?;
        let value = argument_text(&value, ArgumentTextKind::Value)?;
        match option {
            "--peer" if peers.len() < 2 => {
                peers.push(value.parse().map_err(|_| CliError::Endpoint)?);
            }
            "--timeout-ms" if timeout.is_none() => {
                timeout = Some(milliseconds(value)?);
            }
            "--stop-after-ms" if stop_after.is_none() => {
                stop_after = Some(milliseconds(value)?);
            }
            "--invalidate-after-ms" if invalidate_after.is_none() => {
                invalidate_after = Some(milliseconds(value)?);
            }
            "--experimental-clock" if experimental_profile.is_none() => {
                experimental_profile = Some(clock_profile(value)?);
            }
            "--clock-adjustment" if value == "raw" && !observe_adjustment => {
                observe_adjustment = true;
            }
            "--leap-presentation" if value == "raw" && !observe_leap_presentation => {
                observe_leap_presentation = true;
            }
            _ => return Err(CliError::Arguments),
        }
    }
    Ok(Arguments {
        peers: peers.try_into().map_err(|_| CliError::Arguments)?,
        timeout: timeout.ok_or(CliError::Arguments)?,
        stop_after,
        invalidate_after,
        experimental_profile,
        observe_adjustment,
        observe_leap_presentation,
    })
}

/// Decode exactly three bounded unsigned decimal declarations, without inference.
///
/// The inclusive whole NTP seconds and comparison allowance are caller-supplied
/// experimental assumptions, never trusted date evidence or wire-time accuracy.
///
/// # Errors
/// Reject missing/extra fields, signs, whitespace, overflow or invalid profile bounds.
fn clock_profile(value: &str) -> Result<ExperimentalProfile, CliError> {
    let mut fields = value.split(':');
    let earliest = unsigned_decimal(fields.next().ok_or(CliError::Arguments)?)?;
    let latest = unsigned_decimal(fields.next().ok_or(CliError::Arguments)?)?;
    let allowance = unsigned_decimal(fields.next().ok_or(CliError::Arguments)?)?;
    if fields.next().is_some() {
        return Err(CliError::Arguments);
    }
    ExperimentalProfile::new(earliest, latest, allowance).map_err(|_| CliError::Arguments)
}

/// Decode one at-most-twenty-digit unsigned value; retain no raw caller text.
///
/// # Errors
/// Reject empty, signed, non-ASCII-decimal or unrepresentable values.
fn unsigned_decimal(value: &str) -> Result<u64, CliError> {
    if value.is_empty() || value.len() > 20 || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(CliError::Arguments);
    }
    value.parse().map_err(|_| CliError::Arguments)
}

/// Convert a bounded ASCII decimal duration, rejecting signs and other syntax.
///
/// # Errors
/// Reject empty, oversized, non-decimal or unrepresentable millisecond values.
fn milliseconds(value: &str) -> Result<Duration, CliError> {
    if value.is_empty() || value.len() > 8 || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(CliError::Arguments);
    }
    let milliseconds = value.parse::<u64>().map_err(|_| CliError::Arguments)?;
    Ok(Duration::from_millis(milliseconds))
}

/// Report the local Tokio send call. Even a complete call cannot establish peer receipt.
fn send_call(disposition: SendDisposition) -> &'static str {
    match disposition {
        SendDisposition::NotInvoked => "not_invoked",
        SendDisposition::InvokedUnconfirmed => "invoked_unconfirmed",
        SendDisposition::ConfirmedComplete => "confirmed_complete",
    }
}

/// Write two slot records, at most two measurement records and one completion record.
/// Every finite measurement line is below 1,024 bytes even at integer extremes.
/// A pre-send capture refusal adds its fixed reason to its result line.
/// Raw packets, tokens, native error text and endpoint strings are never included.
///
/// # Errors
/// Return a diagnostic-output failure if the sink rejects any record; earlier
/// partial output is not relabelled as a complete report.
fn write_report(report: &PilotReport, output: &mut impl Write) -> Result<(), CliError> {
    for slot in report.slots() {
        write!(
            output,
            "event=result slot={} status={} authentication=none eligible=0 sent={} send_call={} received={} rejected={}",
            slot.slot(),
            slot.status().as_str(),
            u8::from(slot.sent()),
            send_call(slot.send_disposition()),
            slot.received(),
            slot.rejected(),
        )
        .map_err(|_| CliError::Output)?;
        if let Some(stratum) = slot.stratum() {
            write!(output, " stratum={stratum}").map_err(|_| CliError::Output)?;
        }
        if let Some(reason) = slot.capture_refusal() {
            write!(output, " reason={}", reason.as_str()).map_err(|_| CliError::Output)?;
        }
        writeln!(output).map_err(|_| CliError::Output)?;
        slot.write_measurement(output)
            .map_err(|_| CliError::Output)?;
    }
    writeln!(output, "event=done elapsed_ns={}", report.done_elapsed_ns())
        .map_err(|_| CliError::Output)
}

/// Execute one explicit lab operation through the checked runtime owner.
///
/// # Errors
/// Return syntax, checked-plan, startup, executor or diagnostic sink failures.
/// Per-slot transport outcomes remain explicit bounded report values.
fn run() -> Result<(), CliError> {
    let args: Arguments = arguments(std::env::args_os().skip(1))?;
    #[cfg(not(windows))]
    {
        if args.observe_adjustment {
            return Err(CliError::AdjustmentUnavailable);
        }
        if args.observe_leap_presentation {
            return Err(CliError::LeapPresentationUnavailable);
        }
    }
    let config = Config::new(args.peers, args.timeout).map_err(CliError::Pilot)?;
    let config = match args.experimental_profile {
        Some(profile) => config.with_experimental_profile(profile),
        None => config,
    };
    let schedule =
        ControlSchedule::new(args.stop_after, args.invalidate_after).map_err(CliError::Pilot)?;
    // OS entropy and synchronous socket setup precede active-control timing.
    // Their source review does not establish bounded startup latency.
    let (pilot, control): (PreparedPilot, ControlHandle) =
        prepare(&config).map_err(CliError::Pilot)?;
    #[cfg(windows)]
    let observer: ResumeWatch =
        ResumeWatch::subscribe(move || control.invalidate().map_err(|_| ()))
            .map_err(|_| CliError::ResumeRegistration)?;
    #[cfg(windows)]
    let close = || observer.close().map_err(|_| ());
    #[cfg(not(windows))]
    let close = || {
        drop(control);
        Ok(())
    };
    #[cfg(windows)]
    let read = args.observe_adjustment.then_some(read_adjustment);
    #[cfg(all(not(windows), test))]
    let read: Option<fn() -> Result<adjustment_observation::AdjustmentState, u32>> = None;
    #[cfg(windows)]
    let read_presentation: Option<fn() -> leap_presentation::Observation> = args
        .observe_leap_presentation
        .then_some(leap_presentation::read);
    #[cfg(all(not(windows), test))]
    let read_presentation: Option<fn() -> leap_presentation::Observation> = None;
    observe(
        pilot,
        schedule,
        |pilot: &PreparedPilot| write_bound(pilot, &mut io::stdout().lock()),
        close,
        || io::stdout().lock(),
        #[cfg(any(windows, test))]
        read,
        #[cfg(any(windows, test))]
        read_presentation,
    )
}

/// Forward one native read into the CLI's bounded historical projection.
///
/// # Errors
/// Preserve the original native error code, including an unreported code of zero.
#[cfg(windows)]
fn read_adjustment() -> Result<adjustment_observation::AdjustmentState, u32> {
    let state: ClockAdjustment = read_clock_adjustment()?;
    Ok(adjustment_observation::AdjustmentState {
        adjustment: state.adjustment(),
        increment: state.increment(),
        periodic_adjustment_disabled: state.periodic_adjustment_disabled(),
    })
}

/// Publish and flush the prepared endpoints before attempting execution.
///
/// # Errors
/// Return a bounded sink failure without permitting execution.
fn write_bound(pilot: &PreparedPilot, output: &mut impl Write) -> Result<(), CliError> {
    for (slot, local) in pilot.local_endpoints().iter().enumerate() {
        writeln!(output, "event=bound slot={slot} local={local}").map_err(|_| CliError::Output)?;
    }
    output.flush().map_err(|_| CliError::Output)
}

/// Execute under the invocation's control, close it, then attempt observed output.
///
/// Read process presentation after successful publication, immediately before
/// execution. The opt-in historical observations survive an execution or teardown
/// error. Stop on a refused sink and preserve any earlier error. Execution or
/// close failure prevents normal result and completion records.
///
/// # Errors
/// Preserve binding, Engine, unregistration and output error precedence.
fn observe<W: Write>(
    pilot: PreparedPilot,
    schedule: ControlSchedule,
    publish: impl FnOnce(&PreparedPilot) -> Result<(), CliError>,
    close: impl FnOnce() -> Result<(), ()>,
    output: impl FnOnce() -> W,
    #[cfg(any(windows, test))] read: Option<
        impl FnMut() -> Result<adjustment_observation::AdjustmentState, u32>,
    >,
    #[cfg(any(windows, test))] read_presentation: Option<
        impl FnOnce() -> leap_presentation::Observation,
    >,
) -> Result<(), CliError> {
    let bound: Result<(), CliError> = publish(&pilot);
    #[cfg(any(windows, test))]
    let mut presentation: Option<leap_presentation::Observation> = None;
    let operation = || {
        #[cfg(any(windows, test))]
        {
            presentation = read_presentation.map(|read| read());
        }
        execute(pilot, schedule).map_err(CliError::Pilot)
    };
    #[cfg(any(windows, test))]
    let (result, adjustment): (
        Result<PilotReport, CliError>,
        Option<adjustment_observation::AdjustmentObservation>,
    ) = match (bound, read) {
        (Ok(()), Some(read)) => {
            let (result, history) = adjustment_observation::observe(read, operation);
            (result, Some(history))
        }
        (bound, _) => (bound.and_then(|()| operation()), None),
    };
    #[cfg(not(any(windows, test)))]
    let result: Result<PilotReport, CliError> = bound.and_then(|()| operation());

    let completed: Result<PilotReport, CliError> = if close().is_err() {
        Err(CliError::ResumeUnregistration {
            primary: result.err().map(|error: CliError| error.as_str()),
        })
    } else {
        result
    };

    #[cfg(any(windows, test))]
    if adjustment.is_some() || presentation.is_some() {
        let mut output: W = output();
        let written: Result<(), CliError> =
            write_observations(&mut output, adjustment, presentation);
        let report: PilotReport = completed?;
        written?;
        return write_report(&report, &mut output);
    }
    let report: PilotReport = completed?;
    write_report(&report, &mut output())
}

/// Write the requested historical observations in a fixed order.
///
/// # Errors
/// Stop on the first output refusal before any later observation or normal report.
#[cfg(any(windows, test))]
fn write_observations(
    output: &mut impl Write,
    adjustment: Option<adjustment_observation::AdjustmentObservation>,
    presentation: Option<leap_presentation::Observation>,
) -> Result<(), CliError> {
    if let Some(adjustment) = adjustment {
        adjustment.write(output).map_err(|_| CliError::Output)?;
    }
    if let Some(presentation) = presentation {
        presentation.write(output).map_err(|_| CliError::Output)?;
    }
    Ok(())
}

/// Return through Rust's normal process teardown; never change host clock state.
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let mut stderr: io::StderrLock<'static> = io::stderr().lock();
            let result: io::Result<()> = writeln!(stderr, "error={}", error.as_str());
            if let CliError::ResumeUnregistration { primary: Some(_) } = error {
                let _cleanup_written: io::Result<()> =
                    writeln!(stderr, "cleanup=resume_unregistration_failed");
            }
            result.map_or(ExitCode::FAILURE, |()| ExitCode::from(2))
        }
    }
}

/// Direct resource-owner checks live outside the production coverage denominator.
#[cfg(test)]
#[path = "../../tests/private/argument_guards.rs"]
mod argument_guard_tests;

#[cfg(test)]
#[path = "../../tests/private/adjustment_observation.rs"]
mod adjustment_observation_tests;

#[cfg(test)]
#[path = "../../tests/private/leap_presentation.rs"]
mod leap_presentation_tests;

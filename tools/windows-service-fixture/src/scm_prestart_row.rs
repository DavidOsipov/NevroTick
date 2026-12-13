// SPDX-License-Identifier: GPL-2.0-only
//! Render one redacted observation for both untouched-service selectors.
//! The supervisor admits the complete ordered pair and the later access echo.

use std::fmt;
use windows_platform::privilege_observation::configured_privileges_match;

use crate::LabRole;

/// Preserve the three native DACL dispositions without retaining the ACL.
#[derive(Clone, Copy)]
pub(super) enum Dacl {
    /// Descriptor has no DACL flag.
    Absent,
    /// Descriptor explicitly supplies a null DACL.
    Null,
    /// Non-null DACL with the captured byte extent.
    Present(usize),
}

/// Borrow only the original privilege list for the duration of formatting.
/// The native owner has already bounded the captures and sampled stopped status.
pub(super) struct PrestartRow<'a> {
    /// Fixed identity selects both the printed key and required profile.
    pub(super) role: LabRole,
    /// Original configured service type.
    pub(super) configured_type: u32,
    /// Original start mode.
    pub(super) start: u32,
    /// Original error control.
    pub(super) error: u32,
    /// Raw service type and state before the reads.
    pub(super) before: (u32, u32),
    /// Raw service type and state after the reads.
    pub(super) after: (u32, u32),
    /// Service SID type.
    pub(super) sid_type: u32,
    /// Binary path extent in UTF-16 units, if present.
    pub(super) path: Option<usize>,
    /// Account extent in UTF-16 units, if present.
    pub(super) account: Option<usize>,
    /// Original terminated list including the final empty element, or null.
    pub(super) privileges: Option<&'a [u16]>,
    /// Security descriptor control bits.
    pub(super) control: u16,
    /// Owner SID byte extent.
    pub(super) owner_bytes: usize,
    /// DACL disposition and any captured length.
    pub(super) dacl: Dacl,
}

impl fmt::Display for PrestartRow<'_> {
    /// Derive both privilege facts from one capture without printing its contents.
    ///
    /// # Errors
    /// Propagate a formatter refusal. No service or token operations occur here.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let profile: &str = match self.privileges {
            None => "absent",
            Some([0]) => "empty",
            Some(units) if configured_privileges_match(self.role.service_role(), units) => "match",
            Some(_) => "mismatch",
        };
        let (kind, bytes): (&str, usize) = match self.dacl {
            Dacl::Absent => ("absent", 0),
            Dacl::Null => ("null", 0),
            Dacl::Present(length) => ("present", length),
        };
        write!(
            formatter,
            concat!(
                "scm-prestart {} configured-type={} start={} error={} ",
                "before-type={} before-state={} after-type={} after-state={} sid-type={} ",
                "path-units={:?} account-units={:?} privilege-units={:?} privilege-profile={} ",
                "security-control={} owner-bytes={} dacl={} dacl-bytes={}"
            ),
            self.role.name(),
            self.configured_type,
            self.start,
            self.error,
            self.before.0,
            self.before.1,
            self.after.0,
            self.after.1,
            self.sid_type,
            self.path,
            self.account,
            self.privileges.map(<[u16]>::len),
            profile,
            self.control,
            self.owner_bytes,
            kind,
            bytes,
        )
    }
}

#[cfg(test)]
mod tests {
    //! Independent literal rows for the two returned role observations.

    use super::{Dacl, LabRole, PrestartRow};

    /// Include equal-width substitutions and both legal Broker orders.
    ///
    /// # Panics
    /// Fails if the role, redaction, ordering or original extent changes.
    #[test]
    fn privilege_disposition_belongs_to_the_original_role() {
        let engine: PrestartRow<'_> = PrestartRow {
            role: LabRole::Engine,
            configured_type: 528,
            start: 4,
            error: 1,
            before: (528, 1),
            after: (528, 1),
            sid_type: 0,
            path: Some(135),
            account: Some(24),
            privileges: None,
            control: 32772,
            owner_bytes: 12,
            dacl: Dacl::Present(140),
        };
        let broker: PrestartRow<'_> = PrestartRow {
            role: LabRole::ClockBroker,
            before: (16, 1),
            after: (16, 1),
            control: 32768,
            dacl: Dacl::Absent,
            ..engine
        };
        for (original, key, status, security, cases) in [
            (
                &engine,
                "NevroTick-Lab-S02-Engine",
                528,
                "32772 owner-bytes=12 dacl=present dacl-bytes=140",
                [
                    (None, "None privilege-profile=absent"),
                    (Some("\0"), "Some(1) privilege-profile=empty"),
                    (
                        Some("SeChangeNotifyPrivilege\0\0"),
                        "Some(25) privilege-profile=match",
                    ),
                    (
                        Some("SeChangeXotifyPrivilege\0\0"),
                        "Some(25) privilege-profile=mismatch",
                    ),
                ],
            ),
            (
                &broker,
                "NevroTick-Lab-S02-Broker",
                16,
                "32768 owner-bytes=12 dacl=absent dacl-bytes=0",
                [
                    (
                        Some("SeSystemtimePrivilege\0SeChangeNotifyPrivilege\0\0"),
                        "Some(47) privilege-profile=match",
                    ),
                    (
                        Some("SeChangeNotifyPrivilege\0SeSystemtimePrivilege\0\0"),
                        "Some(47) privilege-profile=match",
                    ),
                    (
                        Some("SeChangeNotifyPrivilege\0SeSystemXimePrivilege\0\0"),
                        "Some(47) privilege-profile=mismatch",
                    ),
                    (
                        Some("SeChangeNotifyPrivilege\0\0"),
                        "Some(25) privilege-profile=mismatch",
                    ),
                ],
            ),
        ] {
            for (raw, expected) in cases {
                let list: Option<Vec<u16>> = raw.map(|names: &str| names.encode_utf16().collect());
                let row: PrestartRow<'_> = PrestartRow {
                    privileges: list.as_deref(),
                    ..*original
                };
                assert_eq!(
                    row.to_string(),
                    format!(
                        "scm-prestart {key} configured-type=528 start=4 error=1 before-type={status} before-state=1 after-type={status} after-state=1 sid-type=0 path-units=Some(135) account-units=Some(24) privilege-units={expected} security-control={security}"
                    )
                );
                println!("{row}");
            }
        }
        let null: PrestartRow<'_> = PrestartRow {
            dacl: Dacl::Null,
            ..engine
        };
        assert!(null.to_string().ends_with("dacl=null dacl-bytes=0"));
    }
}

// SPDX-License-Identifier: GPL-2.0-only
//! Deterministic withdrawal through the original owners after a staged receipt.

use super::{ExchangeError, RecoveryControl, RoundControl, StagedReceipt};

/// The existing authority owners available at the publication checkpoint.
type Withdraw = fn(&RoundControl, Option<&RecoveryControl>);

/// Deliver one controlled withdrawal after a successful read releases its guard.
pub(super) struct BeforePublish(Option<Withdraw>);

impl BeforePublish {
    /// Begin with no armed withdrawal.
    pub(super) const READY: Self = Self(None);

    /// Arm a callback for the next successful staging of a receipt.
    pub(super) fn arm(&mut self, withdraw: Withdraw) {
        self.0 = Some(withdraw);
    }

    /// Consume the callback immediately before reacquiring the publication guard.
    pub(super) fn after_read(
        &mut self,
        observed: &Result<Option<StagedReceipt<'_>>, ExchangeError>,
        round: &RoundControl,
        recovery: Option<&RecoveryControl>,
    ) {
        if matches!(observed, Ok(Some(_)))
            && let Some(withdraw) = self.0.take()
        {
            withdraw(round, recovery);
        }
    }
}

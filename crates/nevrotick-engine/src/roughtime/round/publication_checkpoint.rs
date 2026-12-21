// SPDX-License-Identifier: GPL-2.0-only
//! Invocation-local controls for staged receipt withdrawal and final acceptance.

use super::{ExchangeError, RecoveryControl, RoundControl, StagedReceipt};
use std::time::Instant;

/// The existing authority owners available at the publication checkpoint.
type Withdraw = fn(&RoundControl, Option<&RecoveryControl>);

/// Control one staged withdrawal or final acceptance observation on the original round.
pub(super) struct BeforePublish {
    /// Original withdrawal callback armed for a successfully staged receipt.
    withdraw: Option<Withdraw>,
    /// One scripted observation consumed only at final acceptance.
    closing: Option<Instant>,
}

impl BeforePublish {
    /// Begin with neither a withdrawal nor a closing observation armed.
    pub(super) const READY: Self = Self {
        withdraw: None,
        closing: None,
    };

    /// Arm a callback for the next successful staging of a receipt.
    pub(super) fn arm(&mut self, withdraw: Withdraw) {
        self.withdraw = Some(withdraw);
    }

    /// Consume the callback immediately before reacquiring the publication guard.
    pub(super) fn after_read(
        &mut self,
        observed: &Result<Option<StagedReceipt<'_>>, ExchangeError>,
        round: &RoundControl,
        recovery: Option<&RecoveryControl>,
    ) {
        if matches!(observed, Ok(Some(_)))
            && let Some(withdraw) = self.withdraw.take()
        {
            withdraw(round, recovery);
        }
    }

    /// Arm one closing sample for the next transferred receipt's final acceptance.
    ///
    /// # Panics
    /// Panics if an earlier scripted observation remains unconsumed.
    pub(super) fn arm_closing(&mut self, closing: Instant) {
        assert!(
            self.closing.is_none(),
            "previous closing observation remains armed"
        );
        self.closing = Some(closing);
    }

    /// Read back whether the original final acceptance observation remains armed.
    pub(super) const fn pending_closing(&self) -> Option<Instant> {
        self.closing
    }

    /// Consume one scripted closing sample after tentative receipt transfer.
    ///
    /// An unarmed checkpoint preserves the owner's real clock reading. A
    /// scripted sample must not precede that reading.
    ///
    /// # Panics
    /// Panics if the real clock already passed the scripted sample.
    pub(super) fn closing_observation(&mut self, observed: Instant) -> Instant {
        match self.closing.take() {
            Some(closing) => {
                assert!(
                    observed <= closing,
                    "real acceptance exceeded the scripted sample"
                );
                closing
            }
            None => observed,
        }
    }
}

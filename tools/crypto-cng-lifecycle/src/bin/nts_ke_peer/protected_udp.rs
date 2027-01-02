// SPDX-License-Identifier: GPL-2.0-only
//! One owned IPv4 loopback socket for the standalone protected peer.

use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::num::NonZeroU16;
use std::time::{Duration, Instant};

#[cfg(windows)]
use windows_platform_native::{ClockCoordinates, read_clock_coordinates};
use zeroize::{Zeroize, Zeroizing};

use super::{
    Budget, ClientExit, Failed, Failure, InitialReply,
    protected_packet::{
        Correlation, DENY_BYTES, IssuedSuccessor, NAK_BYTES, PacketFailure, REPLY_BYTES,
        REQUEST_BYTES, SuccessorCorrelation, admit_and_seal, admit_and_seal_initial_deny,
        admit_successor, correlated_nak, seal_deny, seal_ordinary_successor,
    },
};

/// Windows reports an overlong UDP datagram as a receive error.
#[cfg(windows)]
const WSAEMSGSIZE: i32 = 10_040;

/// Fixed reply sequence after the authenticated initial request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum SuccessorReply {
    /// One authenticated DENY.
    Deny,
    /// One authenticated ordinary reply with a fresh replacement cookie.
    Ordinary,
    /// Two further ordinary replies, each bound to the preceding issued cookie.
    Series,
    /// The ordinary reply sequence with raw local captures on both legs.
    OrdinaryTiming,
    /// One NTSN immediately followed by the authenticated ordinary reply.
    NakThenOrdinary,
}

/// The admitted local observation positions on one exchange leg.
#[derive(Clone, Copy)]
enum CapturePoint {
    /// Immediately after a successful socket receive.
    ReceiveReturn,
    /// After preparing the nonblocking send, before the final deadline check and send.
    PreSend,
}

/// The actual sender and the original listener ports for a single IPv4 loopback leg.
#[cfg(windows)]
struct ObservedPorts {
    /// Request sender port returned by the successful receive.
    client_port: NonZeroU16,
    /// Bound port of the same socket used for receive and send.
    peer_port: NonZeroU16,
}

/// Captures for one leg, private until both exchanges and exit observation complete.
enum LegTiming {
    /// This leg performs no extra clock reads.
    Disabled,
    /// Portable callers cannot produce native evidence through the test seam.
    #[cfg(not(windows))]
    Unsupported,
    /// Retain each original checked Windows bracket at its socket boundary.
    #[cfg(windows)]
    Enabled {
        /// Observation adjacent to the original successful receive.
        receive_return: Option<ClockCoordinates>,
        /// Observation preceding the original send attempt.
        pre_send: Option<ClockCoordinates>,
        /// Endpoint facts of the same receive that supplied the first bracket.
        ports: Option<ObservedPorts>,
    },
}

impl LegTiming {
    /// Arm native observations only for the ordinary timing selector.
    fn for_reply(reply: SuccessorReply) -> Self {
        match reply {
            #[cfg(windows)]
            SuccessorReply::OrdinaryTiming => Self::Enabled {
                receive_return: None,
                pre_send: None,
                ports: None,
            },
            #[cfg(not(windows))]
            SuccessorReply::OrdinaryTiming => Self::Unsupported,
            _ => Self::Disabled,
        }
    }

    /// Read and retain a raw bracket at its caller's original socket boundary.
    ///
    /// # Errors
    /// Refuse a failed native read or a second observation at the same position.
    fn capture(&mut self, point: CapturePoint) -> Result<(), Failure> {
        match (self, point) {
            (Self::Disabled, _) => Ok(()),
            #[cfg(not(windows))]
            (Self::Unsupported, _) => Err(Failure::IncompleteTiming),
            #[cfg(windows)]
            (
                Self::Enabled {
                    receive_return,
                    pre_send,
                    ports: _,
                },
                point,
            ) => {
                let slot: &mut Option<ClockCoordinates> = match point {
                    CapturePoint::ReceiveReturn => receive_return,
                    CapturePoint::PreSend => pre_send,
                };
                if slot.is_some() {
                    return Err(Failure::IncompleteTiming);
                }
                *slot = Some(read_clock_coordinates().map_err(Failure::TimingRead)?);
                Ok(())
            }
        }
    }

    /// Retain the checked sender of the only receive captured for this timed leg.
    ///
    /// # Errors
    /// Refuse a zero sender port without constructing an observation.
    #[cfg(windows)]
    fn retain_ports(&mut self, sender: SocketAddrV4, peer_port: NonZeroU16) -> Result<(), Failure> {
        if let Self::Enabled { ports, .. } = self {
            let client_port: NonZeroU16 =
                NonZeroU16::new(sender.port()).ok_or(Failure::Arguments)?;
            *ports = Some(ObservedPorts {
                client_port,
                peer_port,
            });
        }
        Ok(())
    }

    /// Yield the endpoints and both brackets after the owning exchange has finished.
    ///
    /// # Errors
    /// Refuse if an original observation is absent.
    #[cfg(windows)]
    fn finish(self) -> Result<CompletedLegTiming, Failure> {
        match self {
            Self::Enabled {
                receive_return: Some(receive_return),
                pre_send: Some(pre_send),
                ports: Some(ports),
            } => Ok(CompletedLegTiming {
                ports,
                captures: [receive_return, pre_send],
            }),
            _ => Err(Failure::IncompleteTiming),
        }
    }
}

/// The selected exchange has finished its socket and exporter lifecycle.
#[must_use = "retain the completed peer observations"]
pub(super) enum CompletedExchange {
    /// The selected exchange completed without timing observations.
    Untimed,
    /// Both authenticated legs completed before client exit and no-extra checks.
    #[cfg(windows)]
    Timed(CompletedTiming),
}

/// The endpoint pair and two completed clock observations for one original leg.
#[cfg(windows)]
struct CompletedLegTiming {
    /// Actual checked sender port and bound listener port.
    ports: ObservedPorts,
    /// Original receive-return and pre-send brackets in socket-call order.
    captures: [ClockCoordinates; 2],
}

/// Observations in socket-call order, with no packet or session material.
#[cfg(windows)]
pub(super) struct CompletedTiming {
    /// First authenticated leg.
    first: CompletedLegTiming,
    /// Successor authenticated leg.
    successor: CompletedLegTiming,
}

#[cfg(windows)]
impl CompletedTiming {
    /// Render the original raw observations, in order, for the fixture reader.
    ///
    /// # Errors
    /// Preserve an output write failure.
    pub(super) fn write_rows(self, output: &mut impl std::io::Write) -> std::io::Result<()> {
        for (leg, observation) in [("first", self.first), ("successor", self.successor)] {
            let [receive_return, pre_send]: [ClockCoordinates; 2] = observation.captures;
            let ObservedPorts {
                client_port,
                peer_port,
            } = observation.ports;
            for (point, raw) in [("receive-return", receive_return), ("pre-send", pre_send)] {
                writeln!(
                    output,
                    "scope=managed-protected-peer-timing leg={leg} point={point} client_port={client_port} peer_port={peer_port} qpc_before={} filetime_100ns={} qpc_after={} frequency_hz={}",
                    raw.qpc_before(),
                    raw.filetime_100ns(),
                    raw.qpc_after(),
                    raw.frequency_hz(),
                )?;
            }
        }
        Ok(())
    }
}

/// One kernel-assigned loopback endpoint and its original invocation deadline.
pub(super) struct ProtectedUdp {
    /// Owns the sole socket through completion or first refusal.
    socket: UdpSocket,
    /// The nonzero local port bound on the same socket used for exchange.
    port: NonZeroU16,
    /// Prevents supplying a refreshed lifetime after port publication.
    deadline: Instant,
}

impl ProtectedUdp {
    /// Bind the endpoint before its port is available to the KE producer.
    ///
    /// # Errors
    /// Refuse expiration, socket setup failure or an invalid local endpoint.
    pub(super) fn bind(budget: &Budget) -> Result<Self, Failure> {
        budget.poll(Instant::now())?;
        let socket: UdpSocket = UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0))
            .map_err(|error| Failure::Io(error.kind()))?;
        let local: SocketAddr = socket
            .local_addr()
            .map_err(|error| Failure::Io(error.kind()))?;
        let SocketAddr::V4(local) = local else {
            return Err(Failure::Arguments);
        };
        if *local.ip() != Ipv4Addr::LOCALHOST {
            return Err(Failure::Arguments);
        }
        let port: NonZeroU16 = NonZeroU16::new(local.port()).ok_or(Failure::Arguments)?;
        budget.poll(Instant::now())?;
        Ok(Self {
            socket,
            port,
            deadline: budget.deadline,
        })
    }

    /// The kernel-assigned port for this still-owned socket.
    pub(super) const fn port(&self) -> NonZeroU16 {
        self.port
    }

    /// Consume this socket for one request with the completed KE session's keys.
    ///
    /// Bound each receive wait by the observed time remaining. With the
    /// original invocation still current, authenticate the first datagram
    /// and try one nonblocking send to its exact source endpoint.
    /// Any terminal outcome ends this socket's lifetime, including uncertainty
    /// about an attempted send.
    ///
    /// # Errors
    /// Preserve deadline, I/O, sender, packet and nonce-generation refusals.
    pub(super) fn exchange(
        self,
        budget: &Budget,
        c2s: &[u8; 32],
        s2c: &[u8; 32],
        fill: impl FnOnce(&mut [u8; 16]) -> Result<(), Failure>,
    ) -> Result<(), Failure> {
        self.exchange_with_clock(budget, c2s, s2c, fill, Instant::now)
    }

    /// Reuse the real exchange with an internal clock seam for the late control.
    ///
    /// # Errors
    /// Reject an altered deadline or incomplete operation. A late observation
    /// after a successful OS send cannot undo the transmitted datagram.
    fn exchange_with_clock(
        &self,
        budget: &Budget,
        c2s: &[u8; 32],
        s2c: &[u8; 32],
        fill: impl FnOnce(&mut [u8; 16]) -> Result<(), Failure>,
        now: impl Fn() -> Instant,
    ) -> Result<(), Failure> {
        if self.deadline != budget.deadline {
            return Err(Failure::Deadline);
        }

        self.initial_exchange(budget, c2s, s2c, fill, &now, &mut LegTiming::Disabled)
            .map(|_: Correlation| ())
    }

    /// Return one authenticated initial reply, erase both exporters, and observe client exit.
    ///
    /// The originally advertised socket and its deadline remain owned through the
    /// receive-only observation. Any datagram after the one reply refuses completion.
    ///
    /// # Errors
    /// Preserve exchange refusal, an unexpected datagram or acknowledgement failure.
    pub(super) fn exchange_initial_observe_exit(
        self,
        budget: &Budget,
        c2s: &mut Zeroizing<[u8; 32]>,
        s2c: &mut Zeroizing<[u8; 32]>,
        fill: impl FnOnce(&mut [u8; 16]) -> Result<(), Failure>,
        read_exit: impl FnMut() -> Result<Option<ClientExit>, Failure>,
        selected: InitialReply,
    ) -> Result<(), Failure> {
        let reply: Result<(), Failure> = match selected {
            InitialReply::Ordinary => {
                self.exchange_with_clock(budget, c2s, s2c, fill, Instant::now)
            }
            InitialReply::Deny => self.reply_to_initial_deny(budget, c2s, s2c, fill),
        };
        c2s.zeroize();
        s2c.zeroize();
        reply?;
        self.observe_client_exit(budget, read_exit, Instant::now)
    }

    /// Use the KE cookie and original directional exporters for the only reply.
    ///
    /// # Errors
    /// Preserve the first deadline, I/O, entropy or packet refusal.
    fn reply_to_initial_deny(
        &self,
        budget: &Budget,
        c2s: &[u8; 32],
        s2c: &[u8; 32],
        fill: impl FnOnce(&mut [u8; 16]) -> Result<(), Failure>,
    ) -> Result<(), Failure> {
        if self.deadline != budget.deadline {
            return Err(Failure::Deadline);
        }
        let (request, sender): (Zeroizing<[u8; REQUEST_BYTES + 1]>, SocketAddrV4) =
            self.receive(budget, &Instant::now, &mut LegTiming::Disabled)?;
        let nonce: Zeroizing<[u8; 16]> = Self::reply_nonce(budget, &Instant::now, fill)?;
        let reply: Zeroizing<[u8; DENY_BYTES]> =
            admit_and_seal_initial_deny(&request[..REQUEST_BYTES], c2s, s2c, &nonce)
                .map_err(Failure::Datagram)?;
        self.send_reply(
            budget,
            &Instant::now,
            sender,
            &reply[..],
            &mut LegTiming::Disabled,
        )
    }

    /// Use one listener and the original exporters for an ordinary reply and a DENY.
    ///
    /// The second receive can come from a new ephemeral port. The full request
    /// must authenticate with the issued cookie and distinct UID and transmit
    /// token. Each leg reads at most one complete datagram and attempts at most
    /// one send. A failure never opens another attempt or a renewed deadline.
    ///
    /// # Errors
    /// Preserve the first deadline, I/O, entropy or packet refusal.
    pub(super) fn exchange_successor_deny(
        self,
        budget: &Budget,
        c2s: &[u8; 32],
        s2c: &[u8; 32],
        fill: impl FnMut(&mut [u8; 16]) -> Result<(), Failure>,
    ) -> Result<(), Failure> {
        self.reply_to_successor(budget, c2s, s2c, fill, SuccessorReply::Deny, &Instant::now)
            .map(|_: [LegTiming; 2]| ())
    }

    /// Complete the selected exchanges, erase the exporters, then observe the socket.
    ///
    /// All reply sends and exit observation share the original budget and endpoint.
    ///
    /// # Errors
    /// Preserve exchange refusal, an unexpected datagram or acknowledgement failure.
    pub(super) fn exchange_successor_observe_exit(
        self,
        budget: &Budget,
        c2s: &mut Zeroizing<[u8; 32]>,
        s2c: &mut Zeroizing<[u8; 32]>,
        fill: impl FnMut(&mut [u8; 16]) -> Result<(), Failure>,
        read_exit: impl FnMut() -> Result<Option<ClientExit>, Failure>,
        successor_reply: SuccessorReply,
    ) -> Result<CompletedExchange, Failure> {
        let replies: Result<[LegTiming; 2], Failure> =
            self.reply_to_successor(budget, c2s, s2c, fill, successor_reply, &Instant::now);
        c2s.zeroize();
        s2c.zeroize();
        let [first, successor]: [LegTiming; 2] = replies?;
        self.observe_client_exit(budget, read_exit, Instant::now)?;
        match (successor_reply, first, successor) {
            #[cfg(windows)]
            (SuccessorReply::OrdinaryTiming, first, successor) => {
                Ok(CompletedExchange::Timed(CompletedTiming {
                    first: first.finish()?,
                    successor: successor.finish()?,
                }))
            }
            #[cfg(not(windows))]
            (SuccessorReply::OrdinaryTiming, _, _) => Err(Failure::IncompleteTiming),
            _ => Ok(CompletedExchange::Untimed),
        }
    }

    /// Finish a full initial series before allowing the second KE on this endpoint.
    ///
    /// The renewal consumes the remaining TLS allowance under the original deadline.
    /// Its only output is the new session's exporters in the two erased slots.
    /// On failure retire even partially supplied keys. Only the final triplet may
    /// await and accept client exit.
    ///
    /// # Errors
    /// Preserve the first exchange, renewal (including cleanup), or exit failure.
    pub(super) fn exchange_series_pair_observe_exit(
        self,
        budget: &mut Budget,
        c2s: &mut Zeroizing<[u8; 32]>,
        s2c: &mut Zeroizing<[u8; 32]>,
        mut fill: impl FnMut(&mut [u8; 16]) -> Result<(), Failure>,
        renew: impl FnOnce(
            &Self,
            &mut Budget,
            &mut Zeroizing<[u8; 32]>,
            &mut Zeroizing<[u8; 32]>,
        ) -> Result<(), Failed>,
        mut read_exit: impl FnMut() -> Result<Option<ClientExit>, Failure>,
    ) -> Result<CompletedExchange, Failed> {
        let first: Result<[LegTiming; 2], Failure> = self.reply_to_successor(
            budget,
            c2s,
            s2c,
            &mut fill,
            SuccessorReply::Series,
            &Instant::now,
        );
        c2s.zeroize();
        s2c.zeroize();
        first?;
        budget.poll(Instant::now())?;
        self.refuse_extra_datagram()?;
        if read_exit()?.is_some() {
            return Err(Failure::ExitAcknowledgement.into());
        }
        if let Err(failure) = renew(&self, budget, c2s, s2c) {
            c2s.zeroize();
            s2c.zeroize();
            return Err(failure);
        }
        self.exchange_successor_observe_exit(
            budget,
            c2s,
            s2c,
            fill,
            read_exit,
            SuccessorReply::Series,
        )
        .map_err(Failed::from)
    }

    /// Check for a premature datagram before exposing the second KE response.
    /// The final send of the first series left this socket nonblocking.
    ///
    /// # Errors
    /// Reject a replaced or expired deadline, extra packet or mode change failure.
    pub(super) fn prepare_second_series(&self, budget: &Budget) -> Result<(), Failure> {
        if self.deadline != budget.deadline {
            return Err(Failure::Deadline);
        }
        budget.poll(Instant::now())?;
        self.refuse_extra_datagram()?;
        self.socket
            .set_nonblocking(false)
            .map_err(|error| Failure::Io(error.kind()))?;
        budget.poll(Instant::now())?;
        Ok(())
    }

    /// Complete the initial and all selected successor legs before observing exit.
    ///
    /// Authenticate exactly one request per leg. Both successor responses in
    /// the NTSN sequence use the second request's checked correlation and sender.
    /// Only the untimed series consumes a third request. The timing mode
    /// always returns the original two brackets.
    ///
    /// # Errors
    /// Preserve the first deadline, I/O, entropy or packet refusal.
    fn reply_to_successor(
        &self,
        budget: &Budget,
        c2s: &[u8; 32],
        s2c: &[u8; 32],
        mut fill: impl FnMut(&mut [u8; 16]) -> Result<(), Failure>,
        successor_reply: SuccessorReply,
        now: &impl Fn() -> Instant,
    ) -> Result<[LegTiming; 2], Failure> {
        if self.deadline != budget.deadline {
            return Err(Failure::Deadline);
        }
        let mut first_timing: LegTiming = LegTiming::for_reply(successor_reply);
        let mut successor_timing: LegTiming = LegTiming::for_reply(successor_reply);
        let initial: Correlation =
            self.initial_exchange(budget, c2s, s2c, &mut fill, now, &mut first_timing)?;
        let (request, sender): (Zeroizing<[u8; REQUEST_BYTES + 1]>, SocketAddrV4) =
            self.receive_next(budget, now, &mut successor_timing)?;
        let successor: SuccessorCorrelation =
            admit_successor(&request[..REQUEST_BYTES], c2s, initial).map_err(Failure::Datagram)?;
        let nonce: Zeroizing<[u8; 16]> = Self::reply_nonce(budget, now, &mut fill)?;
        match successor_reply {
            SuccessorReply::Deny => {
                let reply: Zeroizing<[u8; DENY_BYTES]> =
                    seal_deny(successor, s2c, &nonce).map_err(Failure::Datagram)?;
                self.send_reply(budget, now, sender, &reply[..], &mut successor_timing)?;
            }
            SuccessorReply::Ordinary
            | SuccessorReply::Series
            | SuccessorReply::OrdinaryTiming
            | SuccessorReply::NakThenOrdinary => {
                let nak: Option<[u8; NAK_BYTES]> = (successor_reply
                    == SuccessorReply::NakThenOrdinary)
                    .then(|| correlated_nak(&successor));
                let (issued, reply): (IssuedSuccessor, Zeroizing<[u8; REPLY_BYTES]>) =
                    seal_ordinary_successor(successor, s2c, &nonce).map_err(Failure::Datagram)?;
                if let Some(nak) = nak {
                    self.send_reply(budget, now, sender, &nak, &mut LegTiming::Disabled)?;
                }
                self.send_reply(budget, now, sender, &reply[..], &mut successor_timing)?;
                if successor_reply == SuccessorReply::Series {
                    let (third, last_sender): (Zeroizing<[u8; REQUEST_BYTES + 1]>, SocketAddrV4) =
                        self.receive_next(budget, now, &mut LegTiming::Disabled)?;
                    let last_nonce: Zeroizing<[u8; 16]> = Self::reply_nonce(budget, now, fill)?;
                    let final_reply: Zeroizing<[u8; REPLY_BYTES]> = issued
                        .seal_third(&third[..REQUEST_BYTES], c2s, s2c, &last_nonce)
                        .map_err(Failure::Datagram)?;
                    self.send_reply(
                        budget,
                        now,
                        last_sender,
                        &final_reply[..],
                        &mut LegTiming::Disabled,
                    )?;
                }
            }
        }
        Ok([first_timing, successor_timing])
    }

    /// Restore bounded blocking receives on the original socket after a reply.
    ///
    /// # Errors
    /// Preserve a failed transition, expired budget or receive refusal.
    fn receive_next(
        &self,
        budget: &Budget,
        now: &impl Fn() -> Instant,
        timing: &mut LegTiming,
    ) -> Result<(Zeroizing<[u8; REQUEST_BYTES + 1]>, SocketAddrV4), Failure> {
        budget.poll(now())?;
        self.socket
            .set_nonblocking(false)
            .map_err(|error| Failure::Io(error.kind()))?;
        self.receive(budget, now, timing)
    }

    /// Obtain a fresh response nonce inside the original exclusive time budget.
    ///
    /// # Errors
    /// Erase the buffer and preserve any deadline or entropy failure.
    fn reply_nonce(
        budget: &Budget,
        now: &impl Fn() -> Instant,
        fill: impl FnOnce(&mut [u8; 16]) -> Result<(), Failure>,
    ) -> Result<Zeroizing<[u8; 16]>, Failure> {
        let mut nonce: Zeroizing<[u8; 16]> = Zeroizing::new([0; 16]);
        budget.poll(now())?;
        fill(&mut nonce)?;
        budget.poll(now())?;
        Ok(nonce)
    }

    /// Hold the existing nonblocking socket until the exact exit acknowledgement.
    ///
    /// Check the queue again after acknowledgement to cover any packet arriving
    /// between the first probe and reading the marker.
    ///
    /// # Errors
    /// Refuse late completion, extra datagrams or failed socket/marker reads.
    fn observe_client_exit(
        self,
        budget: &Budget,
        mut read_exit: impl FnMut() -> Result<Option<ClientExit>, Failure>,
        now: impl Fn() -> Instant,
    ) -> Result<(), Failure> {
        loop {
            budget.poll(now())?;
            self.refuse_extra_datagram()?;
            let exited: Option<ClientExit> = read_exit()?;
            let pause: Duration = budget.poll(now())?;
            if let Some(ClientExit) = exited {
                self.refuse_extra_datagram()?;
                budget.poll(now())?;
                return Ok(());
            }
            std::thread::sleep(pause);
        }
    }

    /// Observe at most one queued datagram without parsing or replying.
    ///
    /// # Errors
    /// Refuse any datagram, including zero-length and truncated receives, and
    /// any I/O error other than the nonblocking empty queue.
    fn refuse_extra_datagram(&self) -> Result<(), Failure> {
        let mut sentinel: [u8; 1] = [0; 1];
        match self.socket.recv_from(&mut sentinel) {
            Ok(_) => Err(Failure::UnexpectedDatagram),
            Err(error) if error.kind() == ErrorKind::WouldBlock => Ok(()),
            #[cfg(windows)]
            Err(error) if error.raw_os_error() == Some(WSAEMSGSIZE) => {
                Err(Failure::UnexpectedDatagram)
            }
            Err(error) => Err(Failure::Io(error.kind())),
        }
    }

    /// Authenticate the initial request, return its matching reply, and retain correlation.
    ///
    /// # Errors
    /// Preserve dispatch, budget, entropy and packet refusals.
    fn initial_exchange(
        &self,
        budget: &Budget,
        c2s: &[u8; 32],
        s2c: &[u8; 32],
        fill: impl FnOnce(&mut [u8; 16]) -> Result<(), Failure>,
        now: &impl Fn() -> Instant,
        timing: &mut LegTiming,
    ) -> Result<Correlation, Failure> {
        let (request, sender): (Zeroizing<[u8; REQUEST_BYTES + 1]>, SocketAddrV4) =
            self.receive(budget, now, timing)?;
        let nonce: Zeroizing<[u8; 16]> = Self::reply_nonce(budget, now, fill)?;
        let (initial, reply): (Correlation, Zeroizing<[u8; REPLY_BYTES]>) =
            admit_and_seal(&request[..REQUEST_BYTES], c2s, s2c, &nonce)
                .map_err(Failure::Datagram)?;
        self.send_reply(budget, now, sender, &reply[..], timing)?;
        Ok(initial)
    }

    /// Consume one bounded datagram from this listener's IPv4 loopback.
    ///
    /// # Errors
    /// Refuse a bad endpoint or extent, expired deadline or failed read.
    fn receive(
        &self,
        budget: &Budget,
        now: &impl Fn() -> Instant,
        timing: &mut LegTiming,
    ) -> Result<(Zeroizing<[u8; REQUEST_BYTES + 1]>, SocketAddrV4), Failure> {
        // A one-byte sentinel distinguishes an overlong truncated datagram from
        // an exact frame on systems that return the truncated byte count.
        let mut request: Zeroizing<[u8; REQUEST_BYTES + 1]> =
            Zeroizing::new([0; REQUEST_BYTES + 1]);
        let (length, sender): (usize, SocketAddr) = loop {
            let timeout: Duration = budget.poll(now())?;
            self.socket
                .set_read_timeout(Some(timeout))
                .map_err(|error| Failure::Io(error.kind()))?;
            budget.poll(now())?;
            match self.socket.recv_from(request.as_mut()) {
                Ok(received) => {
                    timing.capture(CapturePoint::ReceiveReturn)?;
                    break received;
                }
                Err(error)
                    if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
                #[cfg(windows)]
                Err(error) if error.raw_os_error() == Some(WSAEMSGSIZE) => {
                    return Err(Failure::Datagram(PacketFailure::Length));
                }
                Err(error) => return Err(Failure::Io(error.kind())),
            }
        };
        budget.poll(now())?;

        let SocketAddr::V4(sender) = sender else {
            return Err(Failure::Arguments);
        };
        if *sender.ip() != Ipv4Addr::LOCALHOST || sender.port() == 0 {
            return Err(Failure::Arguments);
        }
        if length != REQUEST_BYTES {
            return Err(Failure::Datagram(PacketFailure::Length));
        }
        #[cfg(windows)]
        timing.retain_ports(sender, self.port)?;

        Ok((request, sender))
    }

    /// Attempt one nonblocking send to the endpoint that supplied this request.
    ///
    /// # Errors
    /// Preserve an expired deadline, failed send, partial send or late outcome.
    fn send_reply(
        &self,
        budget: &Budget,
        now: &impl Fn() -> Instant,
        sender: SocketAddrV4,
        reply: &[u8],
        timing: &mut LegTiming,
    ) -> Result<(), Failure> {
        budget.poll(now())?;
        self.socket
            .set_nonblocking(true)
            .map_err(|error| Failure::Io(error.kind()))?;
        timing.capture(CapturePoint::PreSend)?;
        budget.poll(now())?;
        let sent: usize = self
            .socket
            .send_to(reply, sender)
            .map_err(|error| Failure::Io(error.kind()))?;
        if sent != reply.len() {
            return Err(Failure::Io(ErrorKind::WriteZero));
        }
        budget.poll(now())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;

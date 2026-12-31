// SPDX-License-Identifier: GPL-2.0-only
//! Source-prepared S3.3 file-backed consumer of the portable broker journal.
//!
//! This module exists only in the library test target. It has no clock-setting,
//! service, production directory or default-policy path. Its storage admission
//! requires an externally owned, isolated laboratory directory whose name and
//! contents cannot be replaced while the run owns them. An exclusive file lock
//! serializes cooperating writers; it does not establish a Windows DACL, prevent
//! hostile name replacement or detect rollback to a different intact file.
//!
//! The persistence model is a successful complete write followed by `sync_all`
//! on the same locked file. The process-cut cases exercise termination after
//! those boundaries; they make no power-loss, filesystem-metadata durability or
//! physical-sector atomicity claim. A reopened owner receives only persisted
//! journal bytes and independently acquired current authority. The separate
//! simulated-effect trace is an assertion oracle, never recovery input.
//!
//! The exact journal extent is 8,704 bytes: one 512-byte header slot and sixteen
//! 512-byte append-only record slots. Each operation requires two record slots.
//! Every slot has a two-byte big-endian JSON length and zero padding. Reopening
//! scans the complete fixed extent, including unused slots. There is no staging,
//! migration, compaction, retirement, repair or automatic reset. Writing zeros
//! fixes the logical extent; neither it nor `set_len` proves that future writes
//! cannot encounter external exhaustion. These are laboratory bounds, not
//! selected production limits.
//!
//! The admitted future parent run must select this module with one test thread.
//! A trace holds eight 16-byte steps or three 57-byte rates. A cut marker
//! uses at most 11 bytes and the healthy reply uses 10. With one journal,
//! one trace and at most one marker, the conservative per-case bound is
//! 8,886 logical file bytes (8,704 + 171 + 11). The malformed
//! extent neighbor deliberately grows its otherwise empty journal to 8,705
//! bytes. Filesystem allocation units and metadata are outside this byte count.

mod codec;
mod storage;
mod support;
mod tests;

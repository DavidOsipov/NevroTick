"""Pure parser/guard/collaborator controls. No Linux qualification at discovery.

These tests deliberately neither spawn bwrap nor claim pidfd/kernel semantics.
Actual four-case qualification is only namespace_retirement.py --qualify --json.
"""
from __future__ import annotations

from dataclasses import replace
from contextlib import ExitStack
import json
from pathlib import Path
from types import SimpleNamespace
import unittest
from unittest import mock

import namespace_retirement as subject


class InfoControls(unittest.TestCase):
    def test_literal_v090_namespace_record_and_bad_neighbors(self) -> None:
        # Shape emitted by ns_infos + namespace_ids_write in v0.9.0. Values
        # are independent illustrative inode numbers, not runtime evidence.
        raw: bytes = (b'{\n    "child-pid": 42,\n    "ipc-namespace": 4026533001,'
                      b'\n    "mnt-namespace": 4026533002,\n    "net-namespace": 4026533003,'
                      b'\n    "pid-namespace": 4026533004,\n    "uts-namespace": 4026533005\n}\n')
        self.assertEqual(subject.parse_info(raw), 42)
        self.assertEqual(subject.parse_info(b'{"child-pid":42,"cgroup-namespace":18446744073709551615}'), 42)
        bad: tuple[bytes, ...] = (
            raw.replace(b'"mnt-namespace"', b'"mount-namespace"'),
            raw.replace(b'"mnt-namespace"', b'"user-namespace"'),
            raw.replace(b'4026533002', b'0'),
            raw.replace(b'4026533002', b'-1'),
            raw.replace(b'4026533002', b'18446744073709551616'),
            raw.replace(b'4026533002', b'true'),
            raw.replace(b'4026533002', b'4026533002.0'),
            raw.replace(b'4026533002', b'null'),
            raw.replace(b'4026533002', b'"4026533002"'),
            raw.replace(b'4026533002', b'NaN'),
            raw.replace(b'"net-namespace"', b'"mnt-namespace"'),
        )
        for candidate in bad:
            with self.subTest(candidate=candidate):
                with self.assertRaises(subject.Refusal):
                    subject.parse_info(candidate)

    def test_valid_neighbor_and_exact_integer_maximum(self) -> None:
        self.assertEqual(subject.parse_info(b'{"child-pid":42}\n'), 42)
        self.assertEqual(subject.parse_info(b'{"child-pid":2147483647}'), 2147483647)

    def test_malformed_shape_duplicate_nonfinite_and_wrong_pid(self) -> None:
        invalid: tuple[bytes, ...] = (
            b'', b'[]', b'null', b'42', b'{}', b'{"child-pid":42,"extra":1}',
            b'{"child-pid":42,"child-pid":43}',
            b'{"child-pid":42,"child-\\u0070id":43}',
            b'{"child-pid":NaN}', b'{"child-pid":Infinity}',
            b'{"child-pid":-Infinity}', b'{"child-pid":true}',
            b'{"child-pid":42.0}', b'{"child-pid":"42"}',
            b'{"child-pid":null}', b'{"child-pid":0}', b'{"child-pid":1}',
            b'{"child-pid":-2}', b'{"child-pid":2147483648}',
            b'{"child-pid":42}{}', b'{"child-pid":42}\xff', b' ' * 4097,
        )
        for raw in invalid:
            with self.subTest(raw=raw[:80]):
                with self.assertRaises(subject.Refusal):
                    subject.parse_info(raw)

    def test_size_boundary_retains_valid_json(self) -> None:
        raw: bytes = b'{"child-pid":42}'
        self.assertEqual(subject.parse_info(raw + b' ' * (4096 - len(raw))), 42)
        with self.assertRaises(subject.Refusal):
            subject.parse_info(raw + b' ' * (4097 - len(raw)))


class ProcControls(unittest.TestCase):
    def test_independent_valid_status_and_identity(self) -> None:
        raw: bytes = b'Name:\tbwrap\nState:\tS (sleeping)\nPid:\t42\nPPid:\t41\nNSpid:\t42\t1\n'
        result: subject.ProcStatus = subject.parse_status(raw)
        self.assertEqual(result, subject.ProcStatus(42, 41, (42, 1), 'S'))
        self.assertTrue(subject.identity_matches(result, 42, 41, 1, 101, 100))

    def test_status_refuses_missing_duplicate_and_noninteger_fields(self) -> None:
        good: bytes = b'State:\tS (sleeping)\nPid:\t42\nPPid:\t41\nNSpid:\t42 1\n'
        invalid: tuple[bytes, ...] = (
            b'', good.replace(b'Pid:\t42\n', b''), good + b'Pid:\t42\n',
            good.replace(b'42 1', b'42 1.0'), good.replace(b'42 1', b'42 -1'),
            good.replace(b'Pid:\t42', b'Pid:\ttrue'),
            good.replace(b'42 1', b''), good.replace(b'S (sleeping)', b'?'),
            good.replace(b'41', b'2147483648'), good + b'broken\n',
            good + b'Name:\t\xff\n', b'x' * 16385,
        )
        for raw in invalid:
            with self.subTest(raw=raw[:80]):
                with self.assertRaises(subject.Refusal):
                    subject.parse_status(raw)

    def test_each_identity_assumption_has_a_counterexample(self) -> None:
        good: subject.ProcStatus = subject.ProcStatus(42, 41, (42, 1), 'S')
        wrong: tuple[subject.ProcStatus, ...] = (
            replace(good, pid=43), replace(good, parent=40),
            replace(good, namespace_pids=(43, 1)),
            replace(good, namespace_pids=(42, 2)),
            replace(good, namespace_pids=(42,)),
            replace(good, namespace_pids=(42, 3, 1)),
            replace(good, state='Z'), replace(good, state='X'),
        )
        for status in wrong:
            with self.subTest(status=status):
                self.assertFalse(subject.identity_matches(status, 42, 41, 1, 101, 100))
        self.assertFalse(subject.identity_matches(good, 42, 41, 1, 100, 100))


class EffectGuardControls(unittest.TestCase):
    def test_ready_barrier_requires_live_owners_on_both_sides(self) -> None:
        owner: subject.OwnedCase = subject.OwnedCase(Path('/inert'), monitor_fd=8, init_fd=9)
        with mock.patch.object(subject.time, 'monotonic', return_value=0.0), \
                mock.patch.object(subject, '_marker_equals', return_value=True), \
                mock.patch.object(subject, '_pidfd_ready', side_effect=[False] * 4) as ready:
            subject._observe_ready(owner, 1.0)
            self.assertEqual(ready.call_args_list, [mock.call(8), mock.call(9), mock.call(8), mock.call(9)])
        self.assertTrue(owner.detached_observed)

    def test_ready_file_cannot_mask_owner_exit_at_either_bookend(self) -> None:
        for readiness in ([True], [False, False, False, True]):
            with self.subTest(readiness=readiness):
                owner: subject.OwnedCase = subject.OwnedCase(Path('/inert'), monitor_fd=8, init_fd=9)
                with mock.patch.object(subject.time, 'monotonic', return_value=0.0), \
                        mock.patch.object(subject, '_marker_equals', return_value=True), \
                        mock.patch.object(subject, '_pidfd_ready', side_effect=readiness):
                    with self.assertRaises(subject.Refusal):
                        subject._observe_ready(owner, 1.0)
                self.assertFalse(owner.detached_observed)

    def test_flags_alone_cannot_publish_without_physical_ack(self) -> None:
        owner: subject.OwnedCase = subject.OwnedCase(
            Path('/inert'), init_fd=9, trusted_init=True, cleanup_ack=True,
            monitor_reaped=True, consumer_ack=True)
        with mock.patch.object(subject, '_pidfd_ready', return_value=False), \
                mock.patch.object(subject, '_write_marker') as write:
            with self.assertRaisesRegex(subject.Refusal, 'continuation-refused'):
                subject._publish_continuation(owner)
            write.assert_not_called()
        self.assertFalse(owner.continuation)

    def test_useful_continuation_requires_write_and_independent_readback(self) -> None:
        owner: subject.OwnedCase = subject.OwnedCase(
            Path('/inert'), init_fd=9, trusted_init=True, cleanup_ack=True,
            monitor_reaped=True, consumer_ack=True)
        with mock.patch.object(subject, '_pidfd_ready', return_value=True), \
                mock.patch.object(subject, '_write_marker') as write, \
                mock.patch.object(subject, '_marker_equals', return_value=True) as read:
            subject._publish_continuation(owner)
            write.assert_called_once_with(Path('/inert/continuation'), b'ACTUAL_CONTINUATION_V1\n')
            read.assert_called_once_with(Path('/inert/continuation'), b'ACTUAL_CONTINUATION_V1\n')
        self.assertTrue(owner.continuation)

    def test_withheld_consumer_ack_refuses_even_after_physical_cleanup(self) -> None:
        owner: subject.OwnedCase = subject.OwnedCase(
            Path('/inert'), init_fd=9, trusted_init=True, cleanup_ack=True,
            monitor_reaped=True, consumer_ack=False)
        with mock.patch.object(subject, '_pidfd_ready', return_value=True), \
                mock.patch.object(subject, '_write_marker') as write:
            with self.assertRaisesRegex(subject.Refusal, 'continuation-refused'):
                subject._publish_continuation(owner)
            write.assert_not_called()

    def test_failed_readback_is_not_a_continuation_pass(self) -> None:
        owner: subject.OwnedCase = subject.OwnedCase(
            Path('/inert'), init_fd=9, trusted_init=True, cleanup_ack=True,
            monitor_reaped=True, consumer_ack=True)
        with mock.patch.object(subject, '_pidfd_ready', return_value=True), \
                mock.patch.object(subject, '_write_marker'), \
                mock.patch.object(subject, '_marker_equals', return_value=False):
            with self.assertRaisesRegex(subject.Refusal, 'continuation-readback'):
                subject._publish_continuation(owner)


class CleanupControls(unittest.TestCase):
    def test_unbound_failure_closes_arm_before_monitor_kill_never_signals_init(self) -> None:
        owner: subject.OwnedCase = subject.OwnedCase(Path('/inert'), monitor_fd=8, init_fd=9)
        events: list[tuple[str, object]] = []
        with mock.patch.object(subject, '_close', side_effect=lambda _o, n: events.append(('close', n))), \
                mock.patch.object(subject, '_kill_pinned', side_effect=lambda fd: events.append(('kill', fd))):
            subject._cleanup(owner, 1.0)
        self.assertEqual(events, [('close', 'arm_write'), ('kill', 8), ('close', 'block_write')])
        self.assertFalse(owner.cleanup_ack)
        self.assertFalse(subject._remove_completed(owner))

    def test_bound_refusal_keeps_gates_until_original_init_ack(self) -> None:
        owner: subject.OwnedCase = subject.OwnedCase(
            Path('/inert'), monitor_fd=8, init_fd=9, trusted_init=True)
        events: list[tuple[str, object]] = []
        def ack(fd: int, _deadline: float) -> bool:
            events.append(('ack', fd))
            return True
        with mock.patch.object(subject, '_close', side_effect=lambda _o, n: events.append(('close', n))), \
                mock.patch.object(subject, '_kill_pinned', side_effect=lambda fd: events.append(('kill', fd))), \
                mock.patch.object(subject, '_await_retirement', side_effect=ack), \
                mock.patch.object(subject, '_reap_monitor', side_effect=lambda _o, _d: events.append(('reap', 8))):
            subject._cleanup(owner, 1.0)
        self.assertEqual(events, [('kill', 9), ('kill', 8), ('ack', 9), ('reap', 8),
                                  ('close', 'arm_write'), ('close', 'block_write')])
        self.assertTrue(owner.cleanup_ack)
        self.assertFalse(owner.consumer_ack)

    def test_unknown_retirement_keeps_directory_and_first_failure(self) -> None:
        owner: subject.OwnedCase = subject.OwnedCase(
            Path('/inert'), monitor_fd=8, init_fd=9, trusted_init=True,
            first_failure='original-failure')
        with mock.patch.object(subject, '_kill_pinned'), \
                mock.patch.object(subject, '_await_retirement', return_value=False), \
                mock.patch.object(subject, '_close') as close, \
                mock.patch.object(Path, 'unlink') as unlink, \
                mock.patch.object(Path, 'rmdir') as rmdir:
            subject._cleanup(owner, 1.0)
            self.assertFalse(subject._remove_completed(owner))
            close.assert_not_called()
            unlink.assert_not_called()
            rmdir.assert_not_called()
        self.assertEqual(owner.first_failure, 'original-failure')


class BindingControls(unittest.TestCase):
    def test_same_proc_directory_status_bookend_follows_pidfd_open(self) -> None:
        owner: subject.OwnedCase = subject.OwnedCase(
            Path('/inert'), monitor=mock.Mock(pid=41), monitor_fd=8)
        parent: subject.ProcStatus = subject.ProcStatus(10, 1, (10,), 'S')
        events: list[tuple[str, int]] = []
        def opened(_path: str, _flags: int) -> int:
            self.assertFalse(owner.trusted_init)
            events.append(('proc-directory', 60))
            return 60
        def pidfd(pid: int, _flags: int) -> int:
            self.assertFalse(owner.trusted_init)
            events.append(('pidfd', pid))
            return 61
        def status(directory: int, name: str, _limit: int) -> bytes:
            self.assertFalse(owner.trusted_init)
            self.assertEqual(name, 'status')
            events.append(('status-bookend', directory))
            return b'Pid:42\nPPid:41\nNSpid:42 1\nState:S (sleeping)\n'
        def namespace(_name: str, *, dir_fd: int) -> SimpleNamespace:
            self.assertFalse(owner.trusted_init)
            events.append(('namespace', dir_fd))
            return SimpleNamespace(st_ino=101)
        def ready(fd: int, _timeout: float = 0.0) -> bool:
            self.assertFalse(owner.trusted_init)
            events.append(('readiness', fd))
            return False
        with mock.patch.object(subject, '_read_info', return_value=b'{"child-pid":42}'), \
                mock.patch.multiple(subject.os, O_PATH=0, O_DIRECTORY=0, O_CLOEXEC=0, create=True), \
                mock.patch.object(subject.os, 'open', side_effect=opened), \
                mock.patch.object(subject.os, 'pidfd_open', side_effect=pidfd, create=True), \
                mock.patch.object(subject, '_read_at', side_effect=status), \
                mock.patch.object(subject.os, 'stat', side_effect=namespace), \
                mock.patch.object(subject, '_pidfd_ready', side_effect=ready):
            observed: tuple[subject.ProcStatus, int] = subject._bind_original_init(owner, 1.0, parent, 100)
        self.assertEqual(events, [('proc-directory', 60), ('pidfd', 42),
                                  ('status-bookend', 60), ('namespace', 60),
                                  ('readiness', 61), ('readiness', 8)])
        self.assertEqual(observed, (subject.ProcStatus(42, 41, (42, 1), 'S'), 101))
        self.assertTrue(owner.trusted_init)

    def test_stale_status_and_each_early_exit_cannot_establish_trust(self) -> None:
        parent: subject.ProcStatus = subject.ProcStatus(10, 1, (10,), 'S')
        controls: tuple[tuple[bytes, list[bool]], ...] = (
            (b'Pid:42\nPPid:40\nNSpid:42 1\nState:S\n', []),
            (b'Pid:42\nPPid:41\nNSpid:42 1\nState:S\n', [True]),
            (b'Pid:42\nPPid:41\nNSpid:42 1\nState:S\n', [False, True]),
        )
        for raw, readiness in controls:
            with self.subTest(raw=raw, readiness=readiness):
                owner: subject.OwnedCase = subject.OwnedCase(
                    Path('/inert'), monitor=mock.Mock(pid=41), monitor_fd=8)
                with mock.patch.object(subject, '_read_info', return_value=b'{"child-pid":42}'), \
                        mock.patch.multiple(subject.os, O_PATH=0, O_DIRECTORY=0, O_CLOEXEC=0, create=True), \
                        mock.patch.object(subject.os, 'open', return_value=60), \
                        mock.patch.object(subject.os, 'pidfd_open', return_value=61, create=True), \
                        mock.patch.object(subject, '_read_at', return_value=raw), \
                        mock.patch.object(subject.os, 'stat', return_value=SimpleNamespace(st_ino=101)), \
                        mock.patch.object(subject, '_pidfd_ready', side_effect=readiness), \
                        mock.patch.object(subject, '_write_marker') as write:
                    with self.assertRaises(subject.Refusal):
                        subject._bind_original_init(owner, 1.0, parent, 100)
                    self.assertFalse(owner.trusted_init)
                    write.assert_not_called()


class ReportingControls(unittest.TestCase):
    def test_qualify_stops_at_first_incomplete_without_admitting_next_case(self) -> None:
        incomplete: subject.CaseResult = subject.CaseResult(
            case='healthy', status='INCOMPLETE', failure='retirement-unknown',
            cleanup_ack=False, consumer_ack=False, monitor_reaped=False,
            detached_observed=False, release_done_observed=False, timeout_observed=False,
            identity_refusal_observed=False, consumer_refusal_observed=False,
            continuation=False, directory_removed=False, retained_directory='/inert/retained')
        stack: ExitStack = ExitStack()
        with stack:
            stack.enter_context(mock.patch.object(subject.sys, 'platform', 'linux'))
            stack.enter_context(mock.patch.object(subject.sys, 'version_info', (3, 12, 0)))
            stack.enter_context(mock.patch.object(subject.time, 'monotonic', return_value=10.0))
            stack.enter_context(mock.patch.object(subject.threading, 'active_count', return_value=1))
            stack.enter_context(mock.patch.object(subject.signal, 'SIGCHLD', 17, create=True))
            stack.enter_context(mock.patch.object(subject.signal, 'getsignal', return_value=subject.signal.SIG_DFL))
            stack.enter_context(mock.patch.object(subject.signal, 'pidfd_send_signal', create=True))
            for name in ('getuid', 'geteuid', 'getgid', 'getegid'):
                stack.enter_context(mock.patch.object(subject.os, name, return_value=1000, create=True))
            stack.enter_context(mock.patch.object(subject.os, 'pidfd_open', create=True))
            stack.enter_context(mock.patch.multiple(subject.os, O_PATH=0, O_DIRECTORY=0, O_CLOEXEC=0, create=True))
            stack.enter_context(mock.patch.object(subject.os, 'open', return_value=60))
            stack.enter_context(mock.patch.object(subject.os, 'close'))
            stack.enter_context(mock.patch.object(subject.os, 'stat', return_value=SimpleNamespace(st_ino=100)))
            stack.enter_context(mock.patch.object(subject.os, 'uname', return_value=SimpleNamespace(release='mock'), create=True))
            stack.enter_context(mock.patch.object(subject.shutil, 'which', return_value='/inert/bwrap'))
            stack.enter_context(mock.patch.object(Path, 'resolve', return_value=Path('/inert/input')))
            stack.enter_context(mock.patch.object(subject, '_file_hash', return_value='0' * 64))
            stack.enter_context(mock.patch.object(subject, '_read_at',
                return_value=b'Pid:10\nPPid:1\nNSpid:10\nState:S\n'))
            runner: mock.Mock = stack.enter_context(mock.patch.object(subject, '_run_case', return_value=incomplete))
            report: dict[str, object] = subject.qualify()
            runner.assert_called_once()
        self.assertEqual(report['status'], 'incomplete')
        self.assertEqual(report['first_failure'], 'retirement-unknown')
        self.assertEqual(report['cases'], [vars(incomplete)])

    def test_main_preserves_incomplete_report_and_returns_nonzero(self) -> None:
        report: dict[str, object] = {'schema_version': 1, 'status': 'incomplete',
                                     'cases': [], 'first_failure': 'retirement-unknown'}
        with mock.patch.object(subject, 'qualify', return_value=report), \
                mock.patch.object(subject, '_write_marker') as write:
            self.assertEqual(subject.main(['--qualify', '--json', '/inert/report.json']), 1)
            path: Path
            raw: bytes
            path, raw = write.call_args.args
            self.assertEqual(path, Path('/inert/report.json'))
            self.assertEqual(json.loads(raw), report)

    def test_main_qualified_exit_and_report_failure_are_distinct(self) -> None:
        report: dict[str, object] = {'schema_version': 1, 'status': 'qualified', 'cases': []}
        with mock.patch.object(subject, 'qualify', return_value=report), \
                mock.patch.object(subject, '_write_marker'):
            self.assertEqual(subject.main(['--qualify', '--json', '/inert/report.json']), 0)
        with mock.patch.object(subject, 'qualify', return_value=report), \
                mock.patch.object(subject, '_write_marker', side_effect=OSError), \
                mock.patch.object(subject.sys, 'stderr'):
            self.assertEqual(subject.main(['--qualify', '--json', '/inert/report.json']), 2)


if __name__ == '__main__':
    unittest.main()

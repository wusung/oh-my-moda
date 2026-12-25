"""watch_guard.py 單元測試（PROC-review-stall）。"""
import fcntl
import os
import sys
import tempfile
import time
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "py"))
import watch_guard as W  # noqa: E402


class LastLog(unittest.TestCase):
    def test_last_line_timestamp(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "patrol.log"
            p.write_text("2026-12-25 16:00:00 [a] x\n2026-12-25 16:31:02 [pump] y\n", encoding="utf-8")
            want = time.mktime(time.strptime("2026-12-25 16:31:02", "%Y-%m-%d %H:%M:%S"))
            self.assertEqual(W.last_log_epoch(p), want)

    def test_missing_or_garbage(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(W.last_log_epoch(Path(d) / "none.log"), 0.0)
            p = Path(d) / "patrol.log"
            p.write_text("no timestamp here\n", encoding="utf-8")
            self.assertEqual(W.last_log_epoch(p), 0.0)


class Decide(unittest.TestCase):
    def test_threshold_is_above_pump_fallback(self):
        self.assertGreater(W.STALE_SEC, 600, "閾值須大於 pump 定時備援 600 秒")

    def test_verdicts(self):
        self.assertEqual(W.decide(1000, 900, 900, False), "ok")
        self.assertEqual(W.decide(1800, 900, 900, False), "restart")
        self.assertEqual(W.decide(1800, 900, 900, True), "busy")


class PumpLock(unittest.TestCase):
    def test_held_lock_is_busy(self):
        with tempfile.TemporaryDirectory() as d:
            lock = Path(d) / ".pump.lock"
            self.assertFalse(W.pump_running(lock), "鎖檔不存在 → 未執行")
            lock.write_text("")
            with lock.open("a") as f:
                fcntl.flock(f.fileno(), fcntl.LOCK_EX)
                self.assertTrue(W.pump_running(lock))
            self.assertFalse(W.pump_running(lock))


class StopWatch(unittest.TestCase):
    def test_group_terminated_and_confirmed(self):
        sent = []
        alive_set = {111, 222}
        groups = {50}

        def kill(pid, sig):
            sent.append(("pid", pid, sig))
            alive_set.discard(pid)

        def killpg(g, sig):
            sent.append(("pg", g, sig))
            groups.discard(g)
            alive_set.difference_update({111, 222})

        def run(cmd):
            if cmd[:2] == ["pgrep", "-g"]:
                return (0, "111\n") if int(cmd[2]) in groups else (1, "")
            return (1, "")

        orig = W.alive
        W.alive = lambda pid: pid in alive_set
        try:
            left = W.stop_watch([111, 222], [50], run, kill, killpg, lambda s: None, wait=3)
        finally:
            W.alive = orig
        self.assertEqual(left, [])
        self.assertIn(("pg", 50, W.signal.SIGTERM), sent)

    def test_kill_when_term_ignored_and_residue_reported(self):
        sent = []

        def kill(pid, sig):
            sent.append(sig)

        def killpg(g, sig):
            sent.append(sig)

        def run(cmd):
            return (0, "333\n")

        orig = W.alive
        W.alive = lambda pid: True
        try:
            left = W.stop_watch([333], [333], run, kill, killpg, lambda s: None, wait=2)
        finally:
            W.alive = orig
        self.assertIn(W.signal.SIGKILL, sent)
        self.assertEqual(left, [333, 333])


class RaceSafe(unittest.TestCase):
    def test_signal_to_exited_process_is_ignored_and_restart_proceeds(self):
        def raising(*_a):
            raise ProcessLookupError()

        def run(cmd):
            return (1, "")  # pgrep -g 查無群組 → 已空
        orig = W.alive
        W.alive = lambda pid: False
        try:
            left = W.stop_watch([111], [50], run, raising, raising, lambda s: None, wait=1)
        finally:
            W.alive = orig
        self.assertEqual(left, [], "目標已結束時清理仍完成，回傳無殘留")

    def test_multiple_groups_all_get_kill_when_one_raises(self):
        sent = []

        def killpg(g, sig):
            if g == 1:
                raise ProcessLookupError()
            sent.append((g, sig))

        def run(cmd):
            return (0, "7\n")
        orig = W.alive
        W.alive = lambda pid: True
        try:
            left = W.stop_watch([], [1, 2], run, lambda p, s: None, killpg, lambda s: None, wait=1)
        finally:
            W.alive = orig
        self.assertIn((2, W.signal.SIGKILL), sent, "g1 拋例外不得中斷 g2 的 KILL")


class Herdr(unittest.TestCase):
    def test_cron_path_gets_herdr_dir(self):
        cap = {}
        orig = W.subprocess.run

        def fake(cmd, **kw):
            cap["path"] = kw["env"]["PATH"]
            raise FileNotFoundError("herdr")

        W.subprocess.run = fake
        try:
            rc, out = W.sh(["herdr", "tab", "list"])
        finally:
            W.subprocess.run = orig
        self.assertIn(W.HERDR_DIR, cap["path"])
        self.assertEqual((rc, out), (127, ""), "找不到執行檔不得拋例外")


class MainFlow(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.root = Path(self.d.name)
        (self.root / "docs" / "coordination").mkdir(parents=True)
        self.log = self.root / "docs" / "coordination" / "patrol.log"

    def tearDown(self):
        self.d.cleanup()

    def stale_log(self, now):
        self.log.write_text(time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(now - 2000)) + " [x]\n", encoding="utf-8")

    def tabs_run(self, pane_run_rc=0, calls=None):
        def run(cmd):
            if calls is not None:
                calls.append(cmd)
            if cmd[:3] == ["herdr", "tab", "list"]:
                return (0, '{"result":{"tabs":[{"tab_id":"wD:t2A","label":"watchdog"}]}}')
            if cmd[:3] == ["herdr", "pane", "list"]:
                return (0, '{"result":{"panes":[{"pane_id":"wD:p2H","tab_id":"wD:t2A"}]}}')
            if cmd[:3] == ["herdr", "pane", "run"]:
                return (pane_run_rc, "")
            return (1, "")
        return run

    def test_fresh_log_does_nothing(self):
        now = time.time()
        self.log.write_text(time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(now - 60)) + " [x]\n", encoding="utf-8")
        calls = []
        rc = W.main(["--root", str(self.root)], run=lambda c: calls.append(c) or (0, ""), now=lambda: now)
        self.assertEqual(rc, 0)
        self.assertEqual(calls, [], "未停住時不得呼叫任何外部指令")

    def test_dry_run_no_side_effects(self):
        now = time.time()
        self.stale_log(now)
        calls = []
        rc = W.main(["--root", str(self.root), "--dry-run"], run=self.tabs_run(calls=calls), now=lambda: now)
        self.assertEqual(rc, 0)
        self.assertFalse(any(c[:3] == ["herdr", "pane", "run"] for c in calls))
        self.assertEqual(self.log.read_text(encoding="utf-8").count("[watch-guard]"), 0)

    def test_pane_run_failure_is_not_success(self):
        now = time.time()
        self.stale_log(now)
        orig_pids = W.watch_pids
        W.watch_pids = lambda run: []
        try:
            rc = W.main(["--root", str(self.root)], run=self.tabs_run(pane_run_rc=1), now=lambda: now)
        finally:
            W.watch_pids = orig_pids
        self.assertEqual(rc, 1)
        text = self.log.read_text(encoding="utf-8")
        self.assertIn("herdr pane run 失敗", text)
        self.assertNotIn("已在 pane", text)


if __name__ == "__main__":
    unittest.main()

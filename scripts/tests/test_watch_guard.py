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
    def test_terminates_and_confirms(self):
        sent = []
        alive_set = {111, 222}

        def kill(pid, sig):
            sent.append((pid, sig))
            alive_set.discard(pid)

        def fake_alive(pid):
            return pid in alive_set

        orig = W.alive
        W.alive = fake_alive
        try:
            left = W.stop_watch([111, 222], kill, lambda s: None, wait=3)
        finally:
            W.alive = orig
        self.assertEqual(left, [])
        self.assertTrue(all(sig == W.signal.SIGTERM for _, sig in sent))

    def test_kill_when_term_ignored(self):
        sent = []

        def kill(pid, sig):
            sent.append(sig)

        orig = W.alive
        W.alive = lambda pid: True
        try:
            left = W.stop_watch([333], kill, lambda s: None, wait=2)
        finally:
            W.alive = orig
        self.assertIn(W.signal.SIGKILL, sent)
        self.assertEqual(left, [333])


class MainFlow(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.root = Path(self.d.name)
        (self.root / "docs" / "coordination").mkdir(parents=True)
        self.log = self.root / "docs" / "coordination" / "patrol.log"

    def tearDown(self):
        self.d.cleanup()

    def test_fresh_log_does_nothing(self):
        now = time.time()
        self.log.write_text(time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(now - 60)) + " [x]\n", encoding="utf-8")
        calls = []
        rc = W.main(["--root", str(self.root)], run=lambda c: calls.append(c) or "", now=lambda: now)
        self.assertEqual(rc, 0)
        self.assertEqual(calls, [], "未停住時不得呼叫任何外部指令")

    def test_dry_run_stale_no_side_effects(self):
        now = time.time()
        self.log.write_text(time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(now - 2000)) + " [x]\n", encoding="utf-8")
        calls = []

        def run(cmd):
            calls.append(cmd)
            if cmd[:3] == ["herdr", "tab", "list"]:
                return '{"result":{"tabs":[{"tab_id":"wD:t2A","label":"watchdog"}]}}'
            if cmd[:3] == ["herdr", "pane", "list"]:
                return '{"result":{"panes":[{"pane_id":"wD:p2H","tab_id":"wD:t2A"}]}}'
            return ""

        rc = W.main(["--root", str(self.root), "--dry-run"], run=run, now=lambda: now)
        self.assertEqual(rc, 0)
        self.assertFalse(any(c[:3] == ["herdr", "pane", "run"] for c in calls))
        self.assertEqual(self.log.read_text(encoding="utf-8").count("[watch-guard]"), 0)


if __name__ == "__main__":
    unittest.main()

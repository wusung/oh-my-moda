"""ommd_progress.py：停滯判定。herdr 全部以替身取代，git 用暫存 repo。"""
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "py"))
import ommd_progress  # noqa: E402


class ProgressTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name) / "root"
        self.wt = Path(tmp.name) / "task" / "wt"
        self.wt.mkdir(parents=True)
        for args in (["init", "-q"], ["config", "user.name", "t"], ["config", "user.email", "t@example.invalid"],
                     ["commit", "-q", "--allow-empty", "-m", "base"]):
            subprocess.run(["git", "-C", str(self.wt), *args], check=True)
        self.status = "working"
        self.right_status = "done"
        self.running = True
        self.calls = []
        real = ommd_progress.run

        def fake(cmd, stdin=None, timeout=60):
            if cmd[0] == "git":
                return real(cmd, stdin, timeout)
            if cmd[0] != "herdr":
                return self.status + "\n"
            self.calls.append(cmd)
            if cmd[1:3] == ["tab", "list"]:
                return json.dumps({"result": {"tabs": [{"tab_id": "t", "label": "swe-ommd"}]}})
            if cmd[1:3] == ["pane", "list"]:
                return json.dumps({"result": {"panes": [
                    {"pane_id": "L", "tab_id": "t", "cwd": str(self.wt)},
                    {"pane_id": "R", "tab_id": "t", "agent": "claude", "agent_status": self.right_status}]}})
            if cmd[1:3] == ["pane", "process-info"]:
                name = "ommd" if self.running else "zsh"
                return json.dumps({"result": {"process_info": {"foreground_processes": [{"name": name}]}}})
            return "screen"

        patcher = mock.patch.object(ommd_progress, "run", fake)
        patcher.start()
        self.addCleanup(patcher.stop)

    def check(self, now):
        return ommd_progress.check(self.root, now, 1800, 3600)

    def prompts(self):
        return [c for c in self.calls if c[1:3] == ["agent", "prompt"]]

    def test_stall_notifies_right_pane_once_per_window(self):
        self.assertEqual(self.check(1000), "OK")
        self.assertEqual(self.check(2000), "WAIT 1000")
        self.assertEqual(self.check(2800), "NOTIFIED 1800")
        self.assertEqual(self.check(3400), "STALLED 2400")
        self.assertEqual(self.check(6400), "NOTIFIED 5400")
        self.assertEqual([c[3] for c in self.prompts()], ["R", "R"])
        self.assertTrue(any(c[1:3] == ["notification", "show"] for c in self.calls))

    def test_file_change_resets_timer(self):
        self.check(1000)
        (self.wt / "a.txt").write_text("1")
        self.assertEqual(self.check(2800), "OK")
        self.assertEqual(self.prompts(), [])

    def test_commit_resets_timer(self):
        self.check(1000)
        subprocess.run(["git", "-C", str(self.wt), "commit", "-q", "--allow-empty", "-m", "x"], check=True)
        self.assertEqual(self.check(2800), "OK")

    def test_busy_right_pane_retries_next_round(self):
        self.check(1000)
        self.right_status = "working"
        self.assertEqual(self.check(2800), "STALLED 1800")
        self.right_status = "idle"
        self.assertEqual(self.check(3400), "NOTIFIED 2400")

    def test_idle_or_stopped_left_pane_is_skipped(self):
        self.check(1000)
        self.status = "idle"
        self.assertTrue(self.check(2800).startswith("SKIP"))
        self.status, self.running = "working", False
        self.assertTrue(self.check(3000).startswith("SKIP"))
        self.running = True
        self.assertEqual(self.check(3100), "OK")
        self.assertEqual(self.prompts(), [])


if __name__ == "__main__":
    unittest.main()

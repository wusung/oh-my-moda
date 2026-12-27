"""scripts/py/ommd_idle.py：推進器規則 2 swe-ommd 閒置計時（PUMP-ommd-idle-timer 驗收三案＋邊界）與 pump.sh 接線。"""
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SC = REPO / "scripts" / "py" / "ommd_idle.py"
NOW = 1_800_000_000


class OmmdIdle(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        d = Path(self.td.name)
        self.timer = d / ".pump" / "swe-ommd-idle"
        self.session = d / ".swe-ommd-session"
        self.timer.parent.mkdir()

    def tearDown(self):
        self.td.cleanup()

    def age(self, p, minutes):
        p.write_text("task=D-1\n")
        os.utime(p, (NOW - minutes * 60, NOW - minutes * 60))

    def run_sc(self, status="idle", min_s=600):
        r = subprocess.run([sys.executable, "-I", str(SC), "--timer", str(self.timer), "--session", str(self.session),
                            "--status", status, "--min", str(min_s), "--now", str(NOW)],
                           capture_output=True, text=True, timeout=30)
        self.assertEqual(r.returncode, 0, r.stderr)
        return r.stdout.strip().splitlines()[-1]

    def test_session_newer_resets(self):
        # 驗收 1：計時檔 20 分鐘前、session 檔 2 分鐘前、idle → 不推送
        self.age(self.timer, 20)
        self.age(self.session, 2)
        self.assertEqual(self.run_sc(), "OMMD-IDLE WAIT 120")

    def test_both_old_push_from_later(self):
        # 驗收 2：兩者都超過 10 分鐘、idle → 推送，分鐘數從較晚者起算
        self.age(self.timer, 30)
        self.age(self.session, 12)
        self.assertEqual(self.run_sc(), "OMMD-IDLE PUSH 720")
        self.age(self.timer, 11)
        self.age(self.session, 25)
        self.assertEqual(self.run_sc(), "OMMD-IDLE PUSH 660")

    def test_not_idle_removes_timer(self):
        # 驗收 3：狀態不是 idle → 仍刪除計時檔
        self.age(self.timer, 30)
        self.age(self.session, 30)
        for st in ("working", "blocked", "none", "done", ""):
            self.age(self.timer, 30)
            self.assertEqual(self.run_sc(status=st), "OMMD-IDLE BUSY 0")
            self.assertFalse(self.timer.exists())
        self.assertTrue(self.session.exists())

    def test_missing_timer_created_and_session_missing(self):
        # 計時檔不存在 → 建立；session 檔不存在 → 只看計時檔
        self.assertEqual(self.run_sc(), "OMMD-IDLE WAIT 0")
        self.assertTrue(self.timer.exists())
        os.utime(self.timer, (NOW - 700, NOW - 700))
        self.assertEqual(self.run_sc(), "OMMD-IDLE PUSH 700")

    def test_threshold_boundary(self):
        self.age(self.timer, 10)
        self.age(self.session, 60)
        self.assertEqual(self.run_sc(min_s=600), "OMMD-IDLE PUSH 600")
        self.assertEqual(self.run_sc(min_s=601), "OMMD-IDLE WAIT 600")

    def test_pump_wiring(self):
        src = (REPO / "scripts" / "pump.sh").read_text(encoding="utf-8")
        self.assertIn('scripts/py/ommd_idle.py" --timer "$f" --session "$COORD/.swe-ommd-session" --status "$st"', src)
        self.assertRegex(src, r'\[ "\$act" = PUSH \] && touch "\$f" && setsid flock -n \S+ python3 -I "\$ROOT/scripts/py/swe_ommd_dispatch.py" --root "\$ROOT" auto ')
        self.assertNotIn('idle_s=$(( $(date +%s) - $(stat -c %Y "$f") ))', src)


if __name__ == "__main__":
    unittest.main()

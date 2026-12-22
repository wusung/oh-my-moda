#!/usr/bin/env -S python3 -I
"""regress_ctl.py：回歸排序（最舊待正式線優先、暫緩不列）、被新 rc 取代自動停止、stop／hold／resume／status。
用暫存目錄與假的 regress-acceptance.sh（sleep＋trap EXIT），不碰真 repo、真鎖檔與正在跑的回歸。"""
import importlib.util
import io
import json
import subprocess
import tempfile
import time
import unittest
from contextlib import redirect_stdout
from pathlib import Path

ME = Path(__file__).resolve().parents[1] / "py" / "regress_ctl.py"
_spec = importlib.util.spec_from_file_location("regress_ctl", ME)
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)


class Ctl(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        self.t = Path(self.td.name)
        self.root = self.t / "repo"
        (self.root / "docs" / "coordination").mkdir(parents=True)
        self.procs = []

    def tearDown(self):
        for p in self.procs:
            if p.poll() is None:
                p.kill()
            p.wait()
        self.td.cleanup()

    def stamp(self, name, semver, h="abcdef123"):
        p = self.t / name
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(json.dumps({"hash": h, "semver": semver}))
        return str(p)

    def run_main(self, *a):
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = C.main(["--root", str(self.root), *a])
        return rc, buf.getvalue().strip()

    def fake_regress(self):
        """setsid 的假 regress-acceptance.sh：EXIT trap 寫檔；子行程 sleep 代表正在跑的驗收腳本。"""
        sh = self.t / "scripts" / "regress-acceptance.sh"
        sh.parent.mkdir(exist_ok=True)
        done = self.t / "exit-trap"
        sh.write_text(f"trap 'echo cleaned > {done}' EXIT\nsleep 60 & wait $!\n")
        p = subprocess.Popen(["bash", str(sh)], start_new_session=True)
        self.procs.append(p)
        for _ in range(50):
            if C.proc_ok(p.pid):
                break
            time.sleep(0.05)
        return p, done

    def wait_exit(self, p):
        try:
            return p.wait(timeout=10)
        except subprocess.TimeoutExpired:
            return None

    def test_order_oldest_line_first_and_hold(self):
        main = self.stamp("deployed.json", "0.10.0-rc.3")
        v8 = self.stamp("lines/v0.8.0/deployed.json", "0.8.0-rc.19")
        v9 = self.stamp("lines/v0.9.0/deployed.json", "0.9.0-rc.8")
        manual = self.stamp("manual.json", "")
        rc, out = self.run_main("order", main, v9, manual, v8, str(self.t / "none.json"))
        self.assertEqual(out.split("\n"), [v8, v9, main, manual])   # 主執行檔不再一律最先；不存在的略過
        self.assertEqual(self.run_main("hold", "v0.8.0", "PM", "要求")[1], "REGRESS-CTL OK hold 0.8.0")
        self.assertEqual(self.run_main("order", main, v9, v8)[1].split("\n"), [v9, main])
        self.assertIn("HOLD 0.8.0 ", self.run_main("status")[1])
        self.assertEqual(self.run_main("resume", "0.8.0")[1], "REGRESS-CTL OK resume 0.8.0")
        self.assertEqual(self.run_main("order", main, v9, v8)[1].split("\n"), [v8, v9, main])
        self.assertEqual(self.run_main("hold", "bogus")[0], 1)

    def test_supersede_stops_only_when_newer_rc_same_line(self):
        rc2 = self.stamp("deployed.json", "0.10.0-rc.2", "210630c58")
        p, done = self.fake_regress()
        self.run_main("started", str(p.pid), "210630c58", rc2)
        self.assertTrue(self.run_main("status")[1].startswith("RUNNING 0.10.0-rc.2 210630c58 pid="))
        other = self.stamp("lines/v0.9.0/deployed.json", "0.9.0-rc.9")
        self.assertEqual(self.run_main("supersede", rc2, other)[1], "")   # 別線的新 rc 不算
        self.assertIsNone(p.poll())
        self.stamp("deployed.json", "0.10.0-rc.3", "a10d154f3")      # 同線 rc.3 部署
        rc, out = self.run_main("supersede", rc2, other)
        self.assertEqual(out, "REGRESS-CTL STOP 0.10.0-rc.2 210630c58 已被 0.10.0-rc.3 取代")
        self.assertIsNotNone(self.wait_exit(p))
        self.assertEqual(done.read_text().strip(), "cleaned")           # SIGTERM 由腳本 EXIT 清理收尾
        self.assertIn("[regress] 停止 0.10.0-rc.2（210630c58）：已被 0.10.0-rc.3 取代",
                      (self.root / "docs" / "coordination" / "patrol.log").read_text())
        self.assertEqual(self.run_main("status")[1].split("\n")[0], "RUNNING -")
        self.assertEqual(self.run_main("supersede", rc2)[1], "")        # 已停：不再動作

    def test_stop_and_hold(self):
        st = self.stamp("lines/v0.9.0/deployed.json", "0.9.0-rc.8", "1234567ab")
        self.assertEqual(self.run_main("stop", "0.9.0")[1], "REGRESS-CTL NONE 0.9.0 沒有正在跑的回歸")
        p, done = self.fake_regress()
        self.run_main("started", str(p.pid), "1234567ab", st)
        self.assertEqual(self.run_main("stop", "0.8.0")[1], "REGRESS-CTL NONE 0.8.0 沒有正在跑的回歸")   # 別線不動
        self.assertIsNone(p.poll())
        rc, out = self.run_main("stop", "v0.9.0-rc.8", "--hold", "PM 要求")
        self.assertEqual(rc, 0)
        self.assertTrue(out.startswith("REGRESS-CTL OK stop 0.9.0 0.9.0-rc.8 1234567ab pid=") and out.endswith(" hold"), out)
        self.assertIsNotNone(self.wait_exit(p))
        self.assertTrue(done.is_file())
        self.assertEqual(self.run_main("order", st)[1], "")              # 暫緩中：不再排入

    def test_stale_pid_not_regress_is_ignored(self):
        st = self.stamp("deployed.json", "0.10.0-rc.2")
        p = subprocess.Popen(["sleep", "30"], start_new_session=True)   # pid 被重用成別的程式
        self.procs.append(p)
        self.run_main("started", str(p.pid), "x", st)
        self.stamp("deployed.json", "0.10.0-rc.3")
        self.assertEqual(self.run_main("supersede", st)[1], "")
        self.assertEqual(self.run_main("stop", "0.10.0")[1], "REGRESS-CTL NONE 0.10.0 沒有正在跑的回歸")
        self.assertIsNone(p.poll())


if __name__ == "__main__":
    unittest.main()

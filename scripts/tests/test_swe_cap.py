"""scripts/py/swe_cap.py：show／set／reset、範圍檢查、agent 工作階段拒絕、lib-roles.sh 讀同一設定檔。"""
import json
import os
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SC = REPO / "scripts" / "py" / "swe_cap.py"


class SweCap(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        self.root = Path(self.td.name)
        (self.root / "docs" / "coordination").mkdir(parents=True)

    def tearDown(self):
        self.td.cleanup()

    def run_sc(self, *a, agent=False):
        env = {k: v for k, v in os.environ.items() if k not in ("ANTHROPIC_BASE_URL", "OMMD_BASE_URL")}
        env["OMMD_TEST_ROOT"] = str(self.root)
        env["NIM_RATE_STATE"] = str(self.root / "nim-rate.json")
        if agent:
            env["OMMD_BASE_URL"] = "http://127.0.0.1:4000"
        r = subprocess.run([sys.executable, "-I", str(SC), *a], capture_output=True, text=True, env=env, timeout=30)
        return r.returncode, (r.stdout.strip().splitlines() or [""])[-1]

    def lib_cap(self):
        sh = f'COORD={self.root}/docs/coordination; ' + next(
            ln for ln in (REPO / "scripts" / "lib-roles.sh").read_text(encoding="utf-8").splitlines() if ln.startswith("CAP=")) + '\necho "$CAP"'
        return subprocess.run(["bash", "-c", sh], capture_output=True, text=True, timeout=30).stdout.strip()

    def test_show_default_set_reset(self):
        self.assertEqual(self.run_sc(), (0, "SWE-CAP 2（預設）"))
        self.assertEqual(self.lib_cap(), "2")
        self.assertEqual(self.run_sc("set", "3"), (0, "SWE-CAP SET 2→3"))
        self.assertEqual(self.run_sc("show"), (0, "SWE-CAP 3"))
        self.assertEqual(self.lib_cap(), "3", "lib-roles.sh 讀同一設定檔")
        self.assertIn("[swe-cap] swe 上限 2 → 3", (self.root / "docs" / "coordination" / "patrol.log").read_text(encoding="utf-8"))
        self.assertEqual(self.run_sc("reset"), (0, "SWE-CAP SET 3→2"))
        self.assertEqual(self.run_sc(), (0, "SWE-CAP 2（預設）"))

    def test_invalid_args_and_bad_file(self):
        for a in (("set",), ("set", "0"), ("set", "10"), ("set", "a"), ("bogus",)):
            self.assertEqual(self.run_sc(*a)[0], 2, a)
        p = self.root / "docs" / "coordination" / ".pump" / "swe-cap"
        p.parent.mkdir(parents=True)
        p.write_text("0\n")
        self.assertEqual(self.run_sc(), (0, "SWE-CAP 2（預設）"))
        self.assertEqual(self.lib_cap(), "2", "不合法內容 → 預設")

    def test_agent_session_refused(self):
        self.assertEqual(self.run_sc("set", "5", agent=True), (1, "SWE-CAP FAIL swe 上限屬使用者決策（資源上限），agent 工作階段不得修改"))
        self.assertEqual(self.run_sc(), (0, "SWE-CAP 2（預設）"))

    # --- 自動模式（使用者 2026-12-27） ---
    def rate(self, v, slow_ages=()):
        now = time.time()
        (self.root / "nim-rate.json").write_text(json.dumps({"rate": v, "slow": [now - a for a in slow_ages]}))

    def tick(self, agent=False):
        rc, out = self.run_sc("tick", "wD:pT", agent=agent)
        self.assertEqual(rc, 0)
        return out

    def age_calm(self, sec):
        p = self.root / "docs" / "coordination" / ".pump" / "swe-cap-auto-state"
        st = json.loads(p.read_text())
        st["calm_since"] = time.time() - sec
        p.write_text(json.dumps(st))

    def test_auto_down_then_up_after_hold(self):
        self.run_sc("set", "4")
        self.assertEqual(self.run_sc("auto", "2-4"), (0, "SWE-CAP AUTO 2-4"))
        self.rate(5, [10, 20, 30, 40, 700])
        self.assertEqual(self.tick(), "", "10 分鐘內只有 4 個慢請求不降；速率低但沒壅塞也不降")
        self.rate(35, [10, 20, 30, 40, 50])
        out = self.tick()
        self.assertEqual(self.run_sc(), (0, "SWE-CAP 2（自動 2-4）"))
        self.assertEqual(self.lib_cap(), "2")
        self.assertEqual(out.split("\t")[2], "wD:pT")
        self.assertIn("4 → 2", out)
        self.assertEqual(self.tick().split("\t")[0], out.split("\t")[0], "同一次調整 key 不變，push 只送一次")
        self.rate(31)
        self.tick()
        self.age_calm(1700)
        self.tick()
        self.assertEqual(self.lib_cap(), "2", "未滿 30 分鐘不升")
        self.rate(31, [60])
        self.tick()
        self.rate(31)
        self.tick()
        self.assertEqual(self.lib_cap(), "2", "中途又排隊過久要重新計時")
        self.age_calm(1801)
        self.rate(19)
        self.tick()
        self.assertEqual(self.lib_cap(), "2", "合計速率不足不升")
        self.rate(20)
        self.tick()
        self.age_calm(1801)
        self.assertIn("2 → 4", self.tick())
        self.assertEqual(self.lib_cap(), "4")

    def test_auto_off_or_bad_state_keeps_cap(self):
        self.run_sc("set", "4")
        self.rate(2, [1, 2, 3, 4, 5])
        self.assertEqual(self.tick(), "")
        self.assertEqual(self.lib_cap(), "4", "沒開自動不動")
        self.run_sc("auto", "2-4")
        for bad in ("", "{}", "[]", '{"rate": "x", "slow": []}', '{"rate": 2, "base": 40}', '{"rate": 2, "slow": 3}'):
            (self.root / "nim-rate.json").write_text(bad)
            self.assertEqual(self.tick(), "", bad)
        (self.root / "nim-rate.json").unlink()
        self.tick()
        self.assertEqual(self.lib_cap(), "4", "狀態檔不可用不動")

    def test_throttle_check_only_when_congested(self):
        self.run_sc("auto", "2-4")
        jam = [1, 2, 3, 4, 5]
        for rate, slow, cap, want in ((5, jam, "2", 0), (5, [], "2", 1), (40, jam[:4], "2", 1), (5, jam, "4", 1)):
            self.rate(rate, slow)
            self.assertEqual(self.run_sc("throttle-check", cap)[0], want, (rate, slow, cap))
        (self.root / "nim-rate.json").unlink()
        self.assertEqual(self.run_sc("throttle-check", "2")[0], 1, "狀態檔不可用照常派工")

    def test_manual_set_disables_auto_and_agent_cannot_enable(self):
        self.assertEqual(self.run_sc("auto", "2-9", agent=True)[0], 1)
        self.assertEqual(self.run_sc("auto", "4-2")[0], 2)
        self.run_sc("auto", "2-4")
        self.run_sc("set", "3")
        self.rate(2, [1, 2, 3, 4, 5])
        self.tick()
        self.assertEqual(self.run_sc(), (0, "SWE-CAP 3"))


if __name__ == "__main__":
    unittest.main()

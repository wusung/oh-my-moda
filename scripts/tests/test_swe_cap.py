"""scripts/py/swe_cap.py：show／set／reset、範圍檢查、agent 工作階段拒絕、lib-roles.sh 讀同一設定檔。"""
import os
import subprocess
import sys
import tempfile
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


if __name__ == "__main__":
    unittest.main()

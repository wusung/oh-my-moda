import os
import shutil
import subprocess
import tempfile
import time
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "..", "py", "release_hot.py")

LINES = "0.8.0 6dda6cdcc1111 e624086e2aaaa\n0.9.0 9999999bbbb\n0.10.0"


class T(unittest.TestCase):
    """RELEASE-empty-rc：只有未結案、屬本線的 REGRESS 單（或本線新的 RELEASE-fail 單）才不等候選版間隔。"""

    def setUp(self):
        self.d = tempfile.mkdtemp(prefix="relhot-")
        self.since = time.time() - 100

    def tearDown(self):
        shutil.rmtree(self.d, ignore_errors=True)

    def put(self, name, reply="", age=0):
        p = os.path.join(self.d, name)
        with open(p, "w", encoding="utf-8") as f:
            f.write(f"**Task ID:** {name}\n\n## Reply\n{reply}")
        t = time.time() - age
        os.utime(p, (t, t))
        return p

    def hot(self, ver, lines=LINES):
        p = subprocess.run(["python3", "-I", SCRIPT, "--dir", self.d, "--ver", ver, "--since", str(self.since),
                            "--lines", lines], capture_output=True, text=True)
        self.assertEqual(p.returncode, 0, p.stderr)
        return p.stdout.strip()

    def test_open_regress_of_line_bypasses(self):
        p = self.put("REGRESS-e624086e2-triage.md", "已派 /x/handoff/REGRESS-fix-swe-1.md\n")
        self.assertEqual(self.hot("0.8.0"), p)

    def test_closed_regress_does_not_bypass(self):
        self.put("REGRESS-e624086e2-triage.md", "**結案：** 回歸已修，rc.17 重跑 PASS\n")
        self.assertEqual(self.hot("0.8.0"), "")
        self.put("REGRESS-6dda6cd-triage.md", "**不需修：** 測試環境問題\n")
        self.assertEqual(self.hot("0.8.0"), "")
        self.put("REGRESS-6dda6cdcc-triage.md", "**Done：** ok\n")
        self.assertEqual(self.hot("0.8.0"), "")

    def test_marker_outside_reply_does_not_close(self):
        p = os.path.join(self.d, "REGRESS-e624086e2-triage.md")
        with open(p, "w", encoding="utf-8") as f:
            f.write("**結案：** 範本說明\n\n## Reply\n調查中\n")
        self.assertEqual(self.hot("0.8.0"), p)

    def test_other_line_regress_does_not_bypass(self):
        p = self.put("REGRESS-9999999-triage.md")
        self.assertEqual(self.hot("0.8.0"), "")
        self.assertEqual(self.hot("0.9.0"), p)

    def test_unknown_hash_belongs_to_oldest_line(self):
        p = self.put("REGRESS-abcdef0-triage.md")
        self.assertEqual(self.hot("0.8.0"), p)
        self.assertEqual(self.hot("0.9.0"), "")

    def test_old_ticket_ignored(self):
        self.put("REGRESS-e624086e2-triage.md", age=1000)
        self.assertEqual(self.hot("0.8.0"), "")

    def test_release_fail_of_line(self):
        p = self.put("RELEASE-fail-v0.9.0-rc.7-triage.md")
        self.assertEqual(self.hot("0.9.0"), p)
        self.assertEqual(self.hot("0.8.0"), "")
        self.put("RELEASE-fail-v0.10.0-rc.1-triage.md")
        self.assertEqual(self.hot("0.1.0"), "")   # 版號不是前綴比對


if __name__ == "__main__":
    unittest.main()

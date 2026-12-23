"""scripts/py/backport_ids.py：只由回移分支帶入的任務進報告「回移任務」與門檻 --ids（RELEASE-backport-ids Scope 1）。"""
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "..", "py", "backport_ids.py")
sys.path.append(os.path.join(HERE, "..", "py"))
import backport_ids as bi  # noqa: E402

IDS = {"D-100", "D-164", "D-180", "SA-1", "SA-060-swe-ommd-verify-fail"}
RC5 = "- cherry-pick：D-164-backport-v9.1.0（backport），365d70e4fa60-backport-v9.1.0（backport）\n- 任務：D-100 SA-1\n"
# 同 v0.10.0-rc.6：只有 D-180 的回移，「任務」沒有它
RC6 = "- cherry-pick：D-180-backport-v9.1.0（backport）\n- 任務：D-100 SA-1\n- 含前版任務：SA-060-swe-ommd-verify-fail\n"


class Parse(unittest.TestCase):
    def test_report_backports(self):
        self.assertEqual(bi.report_backports(RC5, IDS), ["D-164"])                                 # sha12 鍵不列
        self.assertEqual(bi.report_backports("- cherry-pick：abc1234 D-100，SA-060-swe-ommd-verify-fail-backport-v9.1.0（backport）\n", IDS),
                         ["SA-060-swe-ommd-verify-fail"])
        self.assertEqual(bi.report_backports("- 回移任務：D-180（只由回移分支帶入）\n", IDS), ["D-180"])

    def test_picks(self):
        picks = ["merge 1111111 D-100", "branch D-180-backport-v9.1.0 D-180 abcd 0", "branch 365d70e4fa60-backport-v9.1.0 365d70e4fa60 ef01",
                 "branch D-100-backport-v9.1.0 D-100 aaaa"]
        self.assertEqual(bi.picks_ids(picks, IDS, {"D-100"}), ["D-180"])
        self.assertEqual(bi.picks_ids([""], IDS), [])


class Gate(unittest.TestCase):
    def setUp(self):
        self.root = tempfile.mkdtemp(prefix="backport-ids-test.")
        self.addCleanup(shutil.rmtree, self.root)
        os.makedirs(os.path.join(self.root, "docs", "releases"))
        self.bl = os.path.join(self.root, "backlog.md")
        with open(self.bl, "w", encoding="utf-8") as f:
            f.write("| ID | T |\n|---|---|\n" + "".join(f"| {i} | x |\n" for i in sorted(IDS)))

    def rep(self, rc, text):
        with open(os.path.join(self.root, "docs", "releases", f"{rc}.md"), "w", encoding="utf-8") as f:
            f.write(text)

    def test_gate_adds_backport_only_tasks_cumulatively(self):
        self.rep("v9.1.0-rc.5", RC5)
        self.rep("v9.1.0-rc.6", RC6)
        self.rep("v9.1.0-rc.7", "- 任務：D-100 SA-1\n")                    # 下一個 rc 不再挑同一個 backport，仍要檢查
        self.rep("v9.0.0-rc.3", "- cherry-pick：SA-1-backport-v9.0.0（backport）\n- 任務：SA-1\n")   # 他線不算
        self.assertEqual(bi.gate_ids(self.root, "v9.1.0-rc.6", IDS), ["D-100", "SA-1", "D-164", "D-180"])
        self.assertEqual(bi.gate_ids(self.root, "v9.1.0-rc.5", IDS), ["D-100", "SA-1", "D-164"])
        self.assertEqual(bi.gate_ids(self.root, "v9.1.0-rc.7", IDS), ["D-100", "SA-1", "D-164", "D-180"])

    def test_prior_tasks_not_added(self):
        self.rep("v9.1.0-rc.1", "- cherry-pick：SA-060-swe-ommd-verify-fail-backport-v9.1.0（backport）\n- 任務：D-100\n"
                 "- 含前版任務：SA-060-swe-ommd-verify-fail\n")
        self.assertEqual(bi.gate_ids(self.root, "v9.1.0-rc.1", IDS), ["D-100"])

    def test_empty_task_field(self):
        """「- 任務：無」（release.sh 沒有任務時寫的）不是 Task ID：門檻空清單，不得印「無」。"""
        self.rep("v9.1.0-rc.1", "- 任務：無\n")
        self.assertEqual(bi.gate_ids(self.root, "v9.1.0-rc.1", IDS), [])
        self.assertEqual(bi.field("- 任務：無（沒有新合併）\n", "任務"), [])
        self.assertEqual(bi.field("- 任務：D-100 SA-1 D-100\n", "任務"), ["D-100", "SA-1"])

    def test_cli(self):
        self.rep("v9.1.0-rc.6", RC6)
        p = subprocess.run([sys.executable, "-I", SCRIPT, "--root", self.root, "--backlog", self.bl, "gate", "v9.1.0-rc.6"],
                           capture_output=True, text=True, check=True)
        self.assertEqual(p.stdout, "D-100 SA-1 D-180\n")
        p = subprocess.run([sys.executable, "-I", SCRIPT, "--backlog", self.bl, "picks", "--minus", "D-100 SA-1"],
                           input="branch D-180-backport-v9.1.0 D-180 abcd\nmerge 1 D-100\n", capture_output=True, text=True, check=True)
        self.assertEqual(p.stdout, "D-180\n")
        p = subprocess.run([sys.executable, "-I", SCRIPT, "--backlog", self.bl, "picks"], input="\n", capture_output=True, text=True, check=True)
        self.assertEqual(p.stdout, "")


if __name__ == "__main__":
    unittest.main()

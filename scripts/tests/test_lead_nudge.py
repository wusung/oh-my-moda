"""scripts/py/lead_nudge.py：swe 回報無變更待 lead 裁決時給 lead 的訊息（2026-12-14 SA-216）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import pr_lib as L  # noqa: E402
import lead_nudge as N  # noqa: E402


class LeadNudge(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name).resolve() / "repo"
        (self.root / "handoff").mkdir(parents=True)
        self.ctx = L.Ctx(self.root)

    def tearDown(self):
        self.tmp.cleanup()

    WAIT = ("## Reply\n\n## 退回第 7 次（head " + "a" * 40 + "）\n**來源：** 推進器：分支 `b` 的 PR #9 第 7 次退回：x\n"
            "**已達輪數上限 6：** 推進器不開 swe 修正，等 lead 對本 head 裁決\n")

    def f(self, name, age_s=0):
        p = self.root / "handoff" / name
        p.write_text(self.WAIT if name.endswith("-round-limit-lead.md") else "x\n")
        t = time.time() - age_s
        os.utime(p, (t, t))
        return p

    def test_queued_round_limit_and_waiting_fixes(self):
        self.f("SA-1-round-limit-lead.md", 300)
        self.f("SA-2-round-limit-lead.md", 100)
        self.f("SA-3-merge-platform.md", 500)
        self.f("SA-3-verify-fail.md", 50)      # 退回比 PR 紀錄新 → 等名額的修正
        self.f("SA-4-verify-fail.md", 500)
        self.f("SA-4-merge-platform.md", 50)   # PR 已重推（紀錄較新）→ 不算
        self.f("SA-5-verify-fail.md", 50)      # 沒有 PR 紀錄 → 不算
        self.assertEqual(N.queued(self.ctx), (["SA-1", "SA-2"], ["SA-3"]))
        (self.root / "handoff" / "SA-2-round-limit-lead.md").write_text("x\n\n## Reply\n**作廢：** 需求取消\n")
        self.assertEqual(N.queued(self.ctx)[0], ["SA-1"], "Reply 已作廢的輪數上限單不列")
        (self.root / "handoff" / "SA-1-round-limit-lead.md").write_text(self.WAIT + "**lead 裁決：** 續做\n")
        self.assertEqual(N.queued(self.ctx)[0], ["SA-1"], "不帶 head 的續做不算 → 仍等 lead")
        (self.root / "handoff" / "SA-1-round-limit-lead.md").write_text(self.WAIT + "**裁決：** " + "a" * 40 + " 續做\n")
        self.assertEqual(N.queued(self.ctx)[0], [], "lead 對本 head 續做後自動續做中 → 不列")
        self.f("SA-6-round-limit-lead.md").write_text("## Reply\n\n## 退回第 4 次（head " + "c" * 40 + "）\n**來源：** 推進器：分支 `b` 的 PR #9 第 4 次退回：x\n**自動續做：** 推進器已繼續派 swe\n")
        self.assertEqual(N.queued(self.ctx)[0], [], "第一次達上限自動續做中 → 不列")

    def test_decide_msg(self):
        self.f("SA-1-round-limit-lead.md")
        m = N.decide_msg(self.ctx, "swe-20261316", "SA-216", "4")
        for s in ("swe-20261316 回報 SA-216 無變更", "SA-216-swe-20261316.md", "herdr tab close 關 swe-20261316",
                  "輪數上限單：SA-1", "等名額的修正：無", "backlog Pending=4", "AGENTS.md", "不要請示"):
            self.assertIn(s, m)
        self.assertNotIn("\n", m)

    def test_cli(self):
        r = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "lead_nudge.py"), "--root", str(self.root), "decide", "swe-9", "SA-9"],
                           capture_output=True, text=True, timeout=30)
        self.assertEqual(r.returncode, 0)
        self.assertIn("swe-9 回報 SA-9 無變更", r.stdout)
        self.assertIn("backlog Pending=?", r.stdout)
        r = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "lead_nudge.py")], capture_output=True, text=True, timeout=30)
        self.assertEqual(r.returncode, 2)


if __name__ == "__main__":
    unittest.main()

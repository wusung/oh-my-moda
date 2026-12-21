import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "..", "py", "blocker_worked.py")
sys.path.append(os.path.join(HERE, "..", "py"))
import blocker_worked as bw  # noqa: E402

ENV = dict(os.environ, GIT_CONFIG_GLOBAL="/dev/null", GIT_CONFIG_NOSYSTEM="1")
BR = "D-060-backport-v0.8.0"
NO_HERDR = {"BLK_TABS_JSON": '{"result":{"tabs":[]}}', "BLK_PANES_JSON": '{"result":{"panes":[]}}'}


def git(root, *args):
    return subprocess.run(["git", "-C", root, *args], check=True, capture_output=True, text=True, env=ENV).stdout.strip()


class T(unittest.TestCase):
    """2026-12-21 D-060-backport：出版阻斷單 Task ID D-060-backport-v0.8.0；swe-fix-start.sh 的修正單 Task ID D-060、沿用同分支。"""

    def setUp(self):
        self.d = tempfile.mkdtemp(prefix="blkwk-")
        r = self.root = os.path.join(self.d, "repo")
        subprocess.run(["git", "init", "-q", "-b", "main", r], check=True, env=ENV)
        git(r, "config", "user.name", "t")
        git(r, "config", "user.email", "t@example.invalid")
        git(r, "commit", "-q", "--allow-empty", "-m", "base")
        self.wt = f"{r}-wt/{BR}"
        git(r, "worktree", "add", "-q", "-b", BR, self.wt, "main")
        self.hd = os.path.join(r, "handoff")
        os.makedirs(self.hd)
        self.blk = self.write(f"{BR}-swe-20262062.md",
                              f"**Task ID:** {BR}\n**To:** swe-20262062\n**Background:** cherry-pick 衝突，卡出版。\n"
                              f"**Artifact Location:** 工作樹 {self.wt}（oh-my-moda/ 內）\n")

    def tearDown(self):
        shutil.rmtree(self.d, ignore_errors=True)

    def write(self, name, body):
        p = os.path.join(self.hd, name)
        with open(p, "w", encoding="utf-8") as fh:
            fh.write(body)
        return p

    def slots(self, *rows):
        return "".join(f"{lbl}\tfix\tD-060\t?\t2\t1\t0\t{h}\n" for lbl, h in rows)

    def worked(self, slots, env=NO_HERDR):
        with mock.patch.dict(os.environ, env):
            return bw.worked(self.root, self.blk, slots)

    def fix_ticket(self, branch_line):
        return self.write("D-060-swe-20262091.md", f"**Task ID:** D-060（PR 檢查沒過，修正）\n**To:** swe-20262091\n{branch_line}\n")

    def test_same_branch_other_task_id_not_idle(self):
        h = self.fix_ticket(f"**分支／worktree（沿用，不另開）：** {BR} ／ {self.wt}")
        self.assertIn("分支／worktree 欄", self.worked(self.slots(("swe-20262091", h))) or "")

    def test_branch_only_line_not_idle(self):
        h = self.fix_ticket(f"**分支：** {BR}")
        self.assertIn(BR, self.worked(self.slots(("swe-20262091", h))) or "")

    def test_same_task_id_not_idle(self):
        h = self.write("X-swe-7.md", f"**Task ID:** {BR}\n**To:** swe-7\n")
        self.assertIn("Task ID", self.worked(self.slots(("swe-7", h))) or "")

    def test_pane_cwd_inside_worktree_not_idle(self):
        env = {"BLK_TABS_JSON": json.dumps({"result": {"tabs": [{"tab_id": "t9", "label": "swe-9"}]}}),
               "BLK_PANES_JSON": json.dumps({"result": {"panes": [{"tab_id": "t9", "cwd": f"{self.wt}/oh-my-moda"}]}})}
        self.assertIn("pane cwd", self.worked(self.slots(("swe-9", "-")), env) or "")

    def test_no_swe_idle(self):
        self.assertIsNone(self.worked(""))

    def test_other_branch_swe_idle(self):
        h = self.write("SA-1-swe-5.md", f"**Task ID:** SA-1\n**Worktree:** {self.root}-wt/SA-1-swe-5（分支 SA-1-swe-5，從 main 開）\n")
        env = {"BLK_TABS_JSON": json.dumps({"result": {"tabs": [{"tab_id": "t5", "label": "swe-5"}]}}),
               "BLK_PANES_JSON": json.dumps({"result": {"panes": [{"tab_id": "t5", "cwd": f"{self.root}-wt/SA-1-swe-5"}]}})}
        self.assertIsNone(self.worked(self.slots(("swe-5", h)), env))

    def test_main_not_shared_branch(self):
        self.write(os.path.basename(self.blk), f"**Task ID:** {BR}\n**Worktree:** {self.wt}（分支 {BR}，從 main 開）\n")
        h = self.write("SA-1-swe-5.md", "**Task ID:** SA-1\n**Worktree:** /x/SA-1-swe-5（分支 SA-1-swe-5，從 main 開）\n")
        self.assertIsNone(self.worked(self.slots(("swe-5", h))))

    def test_cli_exit_codes(self):
        h = self.fix_ticket(f"**分支／worktree（沿用，不另開）：** {BR} ／ {self.wt}")
        run = lambda s: subprocess.run([sys.executable, "-I", SCRIPT, "--root", self.root, "worked", self.blk],  # noqa: E731
                                       input=s, capture_output=True, text=True, env=dict(ENV, **NO_HERDR))
        self.assertEqual(run(self.slots(("swe-20262091", h))).returncode, 0)
        self.assertEqual(run("").returncode, 1)


class RelQueued(unittest.TestCase):
    """2026-12-21 SA-111-backport-v0.8.0-rel-swe-20262150：rel-swe 2/2 依設計排隊（roles.md 互不計入、互不搶佔），不得判閒置上報。"""

    def setUp(self):
        self.d = tempfile.mkdtemp(prefix="blkrq-")
        self.t = os.path.join(self.d, "SA-111-backport-v0.8.0-rel-swe-20262150.md")
        with open(self.t, "w", encoding="utf-8") as fh:
            fh.write("**Task ID:** SA-111-backport-v0.8.0\n**From:** rel-triage\n**To:** rel-swe-20262150\n")
        self.full = "rel-swe-20262098\tdev\tSA-210\t?\t2\t1\t1\t-\nrel-swe-20262144\tdev\tSA-100\t?\t2\t1\t1\t-\nswe-1\tdev\tSA-9\t?\t2\t1\t0\t-\n"

    def tearDown(self):
        shutil.rmtree(self.d, ignore_errors=True)

    def test_rel_slots_full_queued(self):
        m = bw.rel_queued(self.t, self.full, True)
        self.assertIn("rel-swe 名額 2/2", m or "")
        self.assertIn("SA-111-backport-v0.8.0", m)
        self.assertIn("不上報", m)

    def test_rel_slot_free_not_queued(self):
        self.assertIsNone(bw.rel_queued(self.t, self.full.split("\n", 1)[1], True))

    def test_rel_tabs_off_not_queued(self):
        self.assertIsNone(bw.rel_queued(self.t, self.full, False))

    def test_feature_blocker_not_queued(self):
        f = os.path.join(self.d, "FIX-1.md")
        with open(f, "w", encoding="utf-8") as fh:
            fh.write("**Task ID:** FIX-1\n**From:** triage\n**To:** swe-N\nINTEGRATE-fail-abcdef1 卡出版\n")
        self.assertIsNone(bw.rel_queued(f, self.full, True))

    def test_cli_relq(self):
        run = lambda env: subprocess.run([sys.executable, "-I", SCRIPT, "--root", self.d, "relq", self.t],  # noqa: E731
                                         input=self.full, capture_output=True, text=True, env=dict(ENV, **env))
        self.assertEqual(run({"REL_ON": "1"}).returncode, 0)
        self.assertEqual(run({"REL_ON": ""}).returncode, 1)

    def test_rel_fix_re_same_as_lib_roles(self):
        with open(os.path.join(HERE, "..", "lib-roles.sh"), encoding="utf-8") as fh:
            m = re.search(r"REL_FIX_RE='([^']*)'", fh.read())
        self.assertEqual(m.group(1), bw.REL_FIX_RE.pattern)


if __name__ == "__main__":
    unittest.main()

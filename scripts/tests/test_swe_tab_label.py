"""scripts/py/swe_tab_label.py：直接 herdr tab create 的 swe 編號撞號檢查（開著的 tab、其他 worktree 的分支）。"""
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SC = REPO / "scripts" / "py" / "swe_tab_label.py"
sys.path.insert(0, str(SC.parent))
import swe_tab_label as stl  # noqa: E402


def tabs_json(*labels):
    return json.dumps({"result": {"tabs": [{"tab_id": f"wD:t{i}", "label": lb} for i, lb in enumerate(labels)]}})


class Check(unittest.TestCase):
    def test_non_swe_label_allowed(self):
        for lb in ("swe-ommd", "lead", "rel-triage", "swe-foo", ""):
            self.assertIsNone(stl.check(lb, "", ["swe-ommd", "lead"], [], {}), lb)

    def test_open_tab_same_number_denied(self):
        r = stl.check("swe-20261768", "/x", ["lead", "swe-20261768"], [], {})
        self.assertIn("swe-20261768", r)
        self.assertIn("swe-fix-start.sh", r)

    def test_rel_and_plain_share_number(self):
        self.assertIsNotNone(stl.check("swe-7", "", ["rel-swe-7"], [], {}))
        self.assertIsNotNone(stl.check("rel-swe-7", "", ["swe-7"], [], {}))

    def test_unused_number_allowed(self):
        self.assertIsNone(stl.check("rel-swe-20261668", "/wt/SA-093-backport-v0.7.0/oh-my-moda",
                                    ["swe-20261768"], ["SA-089-swe-20261768", "SA-093-backport-v0.7.0"], {}))

    def test_branch_of_other_worktree_denied(self):
        # 2026-12-19 事故：SA-093 backport worktree 開 swe-20261768，該號已屬 SA-089 的分支
        wts = {"SA-089-swe-20261768": "/wt/SA-089-swe-20261768"}
        r = stl.check("swe-20261768", "/wt/SA-093-backport-v0.7.0/oh-my-moda", [], ["SA-089-swe-20261768"], wts)
        self.assertIn("SA-089-swe-20261768", r)

    def test_branch_remote_only_denied(self):
        self.assertIsNotNone(stl.check("swe-20261648", "/wt/x", [], ["D-023-swe-20261648"], {}))

    def test_branch_without_cwd_denied(self):
        r = stl.check("swe-9", "", [], ["T-1-swe-9"], {"T-1-swe-9": "/wt/T-1-swe-9"})
        self.assertIn("未指定 --cwd", r)

    def test_cwd_inside_own_worktree_allowed(self):
        wts = {"T-1-swe-9": "/wt/T-1-swe-9"}
        self.assertIsNone(stl.check("swe-9", "/wt/T-1-swe-9/oh-my-moda", [], ["T-1-swe-9"], wts))
        self.assertIsNone(stl.check("swe-9", "/wt/T-1-swe-9", [], ["T-1-swe-9"], wts))
        self.assertIsNotNone(stl.check("swe-9", "/wt/T-1-swe-90", [], ["T-1-swe-9"], wts))

    def test_number_suffix_must_match_exactly(self):
        self.assertIsNone(stl.check("swe-9", "", [], ["T-1-swe-90", "T-2-swe-19"], {}))

    def test_bad_tab_json(self):
        self.assertEqual(stl.open_tabs(""), [])
        self.assertEqual(stl.open_tabs("not json"), [])
        self.assertEqual(stl.open_tabs(tabs_json("lead", "swe-5")), ["lead", "swe-5"])


class Cli(unittest.TestCase):
    """真 git repo：分支、worktree、origin 遠端分支；stdin 給 tab 清單。"""

    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        t = Path(self.td.name)
        self.root, self.wt = t / "repo", t / "repo-wt"
        env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        env.update(GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=str(t / "gitconfig"), HOME=str(t))
        (t / "gitconfig").write_text("[user]\n\tname = t\n\temail = t@example.invalid\n[init]\n\tdefaultBranch = main\n")
        self.env = env
        self.root.mkdir()
        self.git("init", "-q")
        (self.root / "a").write_text("a\n")
        self.git("add", "a")
        self.git("commit", "-qm", "init")
        self.git("worktree", "add", "-q", "-b", "SA-089-swe-20261768", str(self.wt / "SA-089-swe-20261768"), "main")
        self.git("worktree", "add", "-q", "-b", "SA-093-backport-v0.7.0", str(self.wt / "SA-093-backport-v0.7.0"), "main")
        self.git("update-ref", "refs/remotes/origin/D-023-swe-20261648", "HEAD")

    def tearDown(self):
        self.td.cleanup()

    def git(self, *a):
        subprocess.run(["git", "-C", str(self.root), *a], check=True, capture_output=True, env=self.env, timeout=30)

    def run_sc(self, label, cwd="", tabs=""):
        r = subprocess.run([sys.executable, "-I", str(SC), "--root", str(self.root), label, *([cwd] if cwd else [])],
                           input=tabs, capture_output=True, text=True, env=self.env, timeout=30)
        return r.returncode, r.stdout.strip()

    def test_incident_denied(self):
        rc, out = self.run_sc("swe-20261768", str(self.wt / "SA-093-backport-v0.7.0" / "oh-my-moda"), tabs_json("lead"))
        self.assertEqual(rc, 1)
        self.assertIn("SA-089-swe-20261768", out)

    def test_open_tab_denied(self):
        rc, out = self.run_sc("rel-swe-20261770", "", tabs_json("lead", "swe-20261770"))
        self.assertEqual((rc, "swe-20261770" in out), (1, True))

    def test_remote_branch_denied(self):
        self.assertEqual(self.run_sc("swe-20261648", str(self.wt / "x"))[0], 1)

    def test_own_worktree_allowed(self):
        self.assertEqual(self.run_sc("swe-20261768", str(self.wt / "SA-089-swe-20261768" / "oh-my-moda"), tabs_json("lead")), (0, ""))

    def test_fresh_number_allowed(self):
        self.assertEqual(self.run_sc("rel-swe-20261771", str(self.wt / "SA-093-backport-v0.7.0" / "oh-my-moda"), ""), (0, ""))

    def test_non_swe_label_allowed(self):
        self.assertEqual(self.run_sc("swe-ommd"), (0, ""))


if __name__ == "__main__":
    unittest.main()

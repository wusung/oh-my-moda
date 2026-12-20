"""scripts/py/done_facts.py 的 unittest（每日 Done 稽核 ①／⑤；2026-12-20 DONE-AUDIT-criteria）。
git 用暫存 repo（main 分支），PR 合併以 `git merge --no-ff -m "Merge pull request #N from o/<branch>"` 模擬。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import contextlib
import io
import json
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import done_facts as D  # noqa: E402
import pr_lib as L  # noqa: E402


class DoneFacts(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name) / "repo"
        self.root.mkdir()
        self.git("init", "-q", "-b", "main")
        self.write("README", "x\n")
        self.commit("init")
        self.ctx = L.Ctx(self.root)
        self._stamp = D.STAMP
        D.STAMP = pathlib.Path(self.tmp.name) / "deployed.json"   # 不讀真實部署紀錄

    def tearDown(self):
        D.STAMP = self._stamp
        self.tmp.cleanup()

    def git(self, *a):
        env = {"GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@x", "GIT_COMMITTER_NAME": "t",
               "GIT_COMMITTER_EMAIL": "t@x", "PATH": "/usr/bin:/bin", "HOME": self.tmp.name}
        return subprocess.run(["git", "-C", str(self.root), *a], capture_output=True, text=True, env=env, check=True)

    def write(self, rel, text):
        p = self.root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")

    def commit(self, msg):
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", msg)

    def pr(self, branch, n, files, msg="fix things"):
        """在 branch 上 commit files（標題不帶 ID）、以 merge commit 合入 main → (head, merge)。"""
        self.git("checkout", "-q", "-b", branch, "main")
        for rel, text in files.items():
            self.write(rel, text)
        self.commit(msg)
        head = self.git("rev-parse", "HEAD").stdout.strip()
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "--no-ff", "-m", f"Merge pull request #{n} from o/{branch}", branch)
        return head, self.git("rev-parse", "HEAD").stdout.strip()

    def record(self, i, head, merged=None, archive=False, name=None, task=None):
        d = "handoff/archive" if archive else "handoff"
        body = f"**Task ID:** {task or i}\n**PR:** #1\n**Head：** {head}\n"
        if merged:
            body += f"\n**已合入：** PR #1 {merged}（pr_merge.py）\n"
        self.write(f"{d}/{name or i + '-merge-platform.md'}", body)

    # ── ⑤ ──
    def test_merged_record_passes(self):
        head, m = self.pr("SA-001-swe-1", 1, {"oh-my-moda/crates/a.rs": "a\n"})
        self.record("SA-001", head, merged=m)
        self.assertIn("已合入", D.merged_fact(self.ctx, "SA-001"))

    def test_head_ancestor_without_merged_line_passes(self):
        head, _ = self.pr("SA-002-swe-1", 2, {"oh-my-moda/crates/a.rs": "a\n"})
        self.record("SA-002", head)
        self.assertIn("已在 main", D.merged_fact(self.ctx, "SA-002"))

    def test_no_record_fails(self):
        self.write("oh-my-moda/crates/b.rs", "b\n")
        self.commit("unrelated")
        self.assertIsNone(D.merged_fact(self.ctx, "SA-003"))
        self.assertEqual(D.main(["--root", str(self.root), "merged", "SA-003"]), 1)

    def test_unmerged_record_fails(self):
        self.git("checkout", "-q", "-b", "SA-004-swe-1")
        self.write("oh-my-moda/crates/c.rs", "c\n")
        self.commit("wip")
        head = self.git("rev-parse", "HEAD").stdout.strip()
        self.git("checkout", "-q", "main")
        self.record("SA-004", head)
        self.assertIsNone(D.merged_fact(self.ctx, "SA-004"))

    def test_archived_record_passes(self):
        head, m = self.pr("SA-005-swe-1", 5, {"oh-my-moda/crates/d.rs": "d\n"})
        self.record("SA-005", head, merged=m, archive=True)
        self.assertIn("SA-005-merge-platform.md", D.merged_fact(self.ctx, "SA-005"))

    def test_other_task_id_record_ignored(self):
        head, m = self.pr("D-025-x-swe-1", 6, {"oh-my-moda/crates/e.rs": "e\n"})
        self.record("D-025", head, merged=m, name="D-025-x-merge-platform.md", task="D-025-x")
        self.assertIsNone(D.merged_fact(self.ctx, "D-025"))
        self.record("SA-07", head, merged=m, name="SA-073-merge-platform.md", task="SA-073")
        self.assertIsNone(D.merged_fact(self.ctx, "SA-07"))

    def test_rc_tag_contains_task_passes(self):
        self.pr("SA-008-swe-1", 8, {"oh-my-moda/crates/f.rs": "f\n"})
        self.assertIsNone(D.merged_fact(self.ctx, "SA-008"))
        self.git("tag", "v0.1.0-rc.1")
        self.assertIn("v0.1.0-rc.1", D.merged_fact(self.ctx, "SA-008"))

    # ── ① ──
    def test_code_pr_record_only(self):
        """commit 標題沒帶 ID，只有 PR 紀錄：合併改到 crates → 成立。"""
        head, m = self.pr("lead-sync", 9, {"oh-my-moda/crates/g.rs": "g\n"})
        self.record("SA-009", head, merged=m)
        self.assertIn("改到 crates", D.code_fact(self.ctx, "SA-009"))
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(D.main(["--root", str(self.root), "code", "SA-009"]), 0)
        self.assertIn("SA-009-merge-platform.md", out.getvalue())

    def test_code_pr_record_head_only(self):
        """紀錄沒有「已合入」行：以 main 上第二親代＝Head 的合併判斷。"""
        head, _ = self.pr("lead-sync2", 10, {"oh-my-moda/crates/h.rs": "h\n"})
        self.record("SA-010", head)
        self.assertIn("改到 crates", D.code_fact(self.ctx, "SA-010"))

    def test_code_docs_only_pr_fails(self):
        head, m = self.pr("SA-011-doc", 11, {"docs/x.md": "x\n"})
        self.record("SA-011", head, merged=m)
        self.assertIsNone(D.code_fact(self.ctx, "SA-011"))

    def test_code_deploy_record(self):
        self.write("DEPLOYMENTS.md", "x\n")
        self.commit("deploy: ommd @ abc1234 (SA-012 SA-0120)")
        self.assertIn("部署紀錄", D.code_fact(self.ctx, "SA-012"))
        self.assertIsNone(D.code_fact(self.ctx, "SA-01"))

    def test_code_deployed_json(self):
        D.STAMP.write_text(json.dumps({"hash": "x", "tasks": "SA-013 SA-014"}), encoding="utf-8")
        self.assertIn("deployed.json", D.code_fact(self.ctx, "SA-013"))
        self.assertIsNone(D.code_fact(self.ctx, "SA-015"))


if __name__ == "__main__":
    unittest.main()

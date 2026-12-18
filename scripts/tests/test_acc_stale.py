"""scripts/py/acc_stale.py 的 unittest（驗收檔過期判定；2026-12-18 rc.3 約 26 項以修正前的 FAIL 標 Redo）。
git 用暫存 repo（main 分支），PR 合併以 `git merge --no-ff -m "Merge pull request #N from o/<branch>"` 模擬。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS / "py"))
import acc_stale  # noqa: E402
import pr_lib as L  # noqa: E402

T0 = 1797000000


class AccStale(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name) / "repo"
        self.root.mkdir()
        self.git("init", "-q", "-b", "main")
        self.write("README", "x\n")
        self.commit("init", T0)
        self.ctx = L.Ctx(self.root)

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *a, ts=None):
        d = f"@{ts or T0} +0800"
        e = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t", "GIT_COMMITTER_NAME": "t",
             "GIT_COMMITTER_EMAIL": "t@t", "GIT_AUTHOR_DATE": d, "GIT_COMMITTER_DATE": d}
        return subprocess.run(["git", "-C", str(self.root), *a], check=True, capture_output=True, text=True, env=e)

    def write(self, rel, text, append=False):
        p = self.root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        with open(p, "a" if append else "w", encoding="utf-8") as f:
            f.write(text)

    def commit(self, msg, ts):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", msg, ts=ts)

    def acc(self, i, text, ts, append=False):
        self.write(f"oh-my-moda/docs/acceptance/{i}.md", text, append)
        self.commit(f"驗收 {i}", ts)

    def pr_merge(self, n, branch, ts, rel=None):
        """在 branch 上加一個 commit（預設只改筆記），再以 GitHub 樣式的 merge 標題併入 main。"""
        self.git("checkout", "-q", "-b", branch)
        self.write(rel or f"notes/{branch}.md", f"{branch}\n", append=True)
        self.commit(f"{branch}: 補筆記", ts - 10)
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "--no-ff", "-m", f"Merge pull request #{n} from o/{branch}", branch, ts=ts)

    def st(self, i):
        return acc_stale.check(self.ctx, i)[0]

    def cli(self, *a):
        p = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "acc_stale.py"), "--root", str(self.root), *a],
                           capture_output=True, text=True, check=False)
        return p.returncode, p.stdout.strip().splitlines()

    def test_no_acceptance(self):
        self.pr_merge(1, "SA-1-swe-1", T0 + 100)
        self.assertEqual(self.st("SA-1"), "none")
        self.assertEqual(self.cli("SA-1"), (1, ["ACC-NONE SA-1"]))

    def test_docs_only_task_pr_after_fail_is_stale(self):
        """FAIL 之後合入該任務 swe 分支的 PR（只補筆記，程式早已在 main、commit 標題沒帶 ID）→ 過期（SA-073 #228）。"""
        self.acc("SA-073", "QA 實測：FAIL\n## PM 判定\nACCEPTANCE FAIL\n", T0 + 100)
        self.assertEqual(self.st("SA-073"), "fresh")
        self.pr_merge(228, "SA-073-swe-20261527", T0 + 200)
        st, why = acc_stale.check(self.ctx, "SA-073")
        self.assertEqual(st, "stale")
        self.assertIn("PR #228", why)
        rc, out = self.cli("SA-073")
        self.assertEqual(rc, 0)
        self.assertRegex(out[-1], r"^ACC-STALE SA-073 PR #228")

    def test_merge_before_acceptance_not_stale(self):
        self.pr_merge(5, "SA-073-swe-1", T0 + 100)
        self.acc("SA-073", "QA 實測：FAIL\n", T0 + 200)
        self.assertEqual(self.st("SA-073"), "fresh")
        self.assertEqual(self.cli("SA-073"), (1, ["ACC-FRESH SA-073"]))

    def test_id_boundary(self):
        """SA-07 不配 SA-073-swe-…；SA-073 不配 SA-0730-swe-…、SA-07-swe-…；非 swe 分支（qa-acceptance）不算。"""
        self.acc("SA-07", "QA 實測：FAIL\n", T0 + 100)
        self.acc("SA-073", "QA 實測：FAIL\n", T0 + 110)
        self.pr_merge(1, "SA-0730-swe-1", T0 + 200)
        self.pr_merge(2, "SA-07x-swe-1", T0 + 210)
        self.pr_merge(3, "SA-073-qa-acceptance", T0 + 220)
        self.assertEqual(self.st("SA-073"), "fresh")
        self.assertEqual(self.st("SA-07"), "fresh")
        self.pr_merge(4, "SA-073-swe-2", T0 + 300)
        self.assertEqual(self.st("SA-073"), "stale")
        self.assertEqual(self.st("SA-07"), "fresh", "SA-073 的合併不得讓 SA-07 過期")
        self.pr_merge(5, "SA-07-swe-9", T0 + 400)
        self.assertEqual(self.st("SA-07"), "stale")

    def test_verdict_after_merge_uses_qa_run_time(self):
        """qa 實測在合併前、PM 判定 commit 在合併後 → 仍過期（以最後一輪 qa 實測為準）；合併後追加「## 重驗」→ 有效。"""
        self.acc("SA-9", "QA 實測：FAIL（待 PM 判定）\n", T0 + 100)
        self.pr_merge(7, "SA-9-swe-1", T0 + 200)
        self.acc("SA-9", "## PM 判定\nACCEPTANCE FAIL\n", T0 + 300, append=True)
        self.assertEqual(self.st("SA-9"), "stale")
        self.acc("SA-9", "## 重驗\nQA 實測：PASS（待 PM 判定）\n", T0 + 400, append=True)
        self.assertEqual(self.st("SA-9"), "fresh")
        self.acc("SA-9", "## PM 判定\nACCEPTANCE PASS\n", T0 + 500, append=True)
        self.assertEqual(self.st("SA-9"), "fresh")
        self.pr_merge(8, "SA-9-swe-2", T0 + 600)
        self.assertEqual(self.st("SA-9"), "stale", "第二輪重驗之後又合入 → 再過期")

    def test_merge_carrying_acceptance_not_stale(self):
        """swe 分支合併本身改到該驗收檔（驗收檔經 PR 交入）→ 不算驗收之後的改動。"""
        self.acc("SA-5", "QA 實測：FAIL\n", T0 + 100)
        self.pr_merge(9, "SA-5-swe-1", T0 + 200, rel="oh-my-moda/docs/acceptance/SA-5.md")
        self.assertEqual(self.st("SA-5"), "fresh")

    def test_legacy_code_commit_rule_kept(self):
        """舊條件：標題帶 ID 的非 merge crates commit 比驗收檔新 → 過期；標題帶 SA-50 不影響 SA-5。"""
        self.acc("SA-5", "QA 實測：FAIL\n", T0 + 100)
        self.write("oh-my-moda/crates/a.rs", "fn a(){}\n")
        self.commit("SA-50: other", T0 + 200)
        self.assertEqual(self.st("SA-5"), "fresh")
        self.write("oh-my-moda/crates/a.rs", "fn b(){}\n")
        self.commit("SA-5: Redo fix", T0 + 300)
        st, why = acc_stale.check(self.ctx, "SA-5")
        self.assertEqual(st, "stale")
        self.assertIn("程式 commit", why)

    def test_plan(self):
        self.acc("SA-1", "x\n", T0 + 100)
        self.acc("SA-2", "x\n", T0 + 110)
        self.pr_merge(1, "SA-1-swe-1", T0 + 200)
        rc, out = self.cli("plan", "SA-1", "SA-2", "SA-3")
        self.assertEqual(rc, 0)
        self.assertRegex(out[0], r"^ACC-STALE SA-1 ")
        self.assertEqual(out[1:], ["ACC-FRESH SA-2", "ACC-NONE SA-3", "ACC-PLAN 1/3"])


if __name__ == "__main__":
    unittest.main()

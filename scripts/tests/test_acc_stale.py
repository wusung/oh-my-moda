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
sys.path.append(str(SCRIPTS / "py"))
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
        self._stamp = acc_stale.STAMP
        acc_stale.STAMP = pathlib.Path(self.tmp.name) / "deployed.json"   # 不讀真實部署紀錄

    def tearDown(self):
        acc_stale.STAMP = self._stamp
        self.tmp.cleanup()

    def head(self, ref="HEAD"):
        return self.git("rev-parse", ref).stdout.strip()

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

    def release_line(self, ts):
        """模擬 SA-113：main 上 PR #396 合併（修正）；release 線從合併前切出、部署 T（不含修正），再 cherry-pick -x 該合併部署 D。"""
        base = self.head()
        self.pr_merge(396, "SA-113-swe-20261843", ts, rel="oh-my-moda/crates/a.rs")
        fix = self.head()
        self.git("checkout", "-q", "-b", "release/v0.8.0", base)
        self.write("oh-my-moda/crates/rel.rs", "rc\n")
        self.commit("rc.2", ts + 10)
        t = self.head()
        self.git("cherry-pick", "-x", "-m", "1", fix, ts=ts + 20)
        d = self.head()
        self.git("checkout", "-q", "main")
        return fix, t, d

    def test_deploy_hash_cherry_pick_stale(self):
        """c) qa 實測的部署不含修正、目前部署以 cherry-pick 帶入修正 → 過期，即使合併早於實測（2026-12-20 SA-113）。"""
        fix, t, d = self.release_line(T0 + 100)
        self.acc("SA-113", f"# 驗收實測 SA-113（部署 ommd @ {t[:9]}）\nQA 實測：FAIL\n## PM 判定\nACCEPTANCE FAIL\n", T0 + 300)
        self.assertEqual(self.st("SA-113"), "fresh", "沒有部署紀錄 → c) 不判")
        self.assertEqual(acc_stale.check(self.ctx, "SA-113", t)[0], "fresh", "部署＝實測部署")
        st, why = acc_stale.check(self.ctx, "SA-113", d[:9])
        self.assertEqual(st, "stale")
        self.assertIn(f"程式 commit {fix[:9]}", why)
        self.assertIn(f"實測的部署 {t[:9]} 不含", why)
        acc_stale.STAMP.write_text(f'{{"hash": "{d[:9]}"}}', encoding="utf-8")
        self.assertEqual(self.st("SA-113"), "stale", "預設讀 deployed.json")
        rc, out = self.cli("--deployed", d, "SA-113")
        self.assertEqual(rc, 0)
        self.assertRegex(out[-1], r"^ACC-STALE SA-113 部署 ")

    def test_deploy_hash_short_pick_note_stale(self):
        """c) release 線 pick 訊息是短 sha＋附註（D-062 58304c259「(cherry picked from commit b95407b98, notes excluded)」）
        → 仍認在部署內（PUMP-deployed-check-backport 2026-12-20；舊式只認 40 位緊接右括號）。"""
        base = self.head()
        self.pr_merge(472, "SA-114-swe-1", T0 + 100, rel="oh-my-moda/crates/a.rs")
        fix = self.head()
        self.git("checkout", "-q", "-b", "release/v0.8.0", base)
        self.write("oh-my-moda/crates/rel.rs", "rc\n")
        self.commit("rc.2", T0 + 110)
        t = self.head()
        self.git("cherry-pick", "-n", "-m", "1", fix, ts=T0 + 120)
        self.commit(f"D-062 backport: SA-114\n\n(cherry picked from commit {fix[:9]}, notes excluded)", T0 + 120)
        d = self.head()
        self.git("checkout", "-q", "main")
        self.acc("SA-114", f"# 驗收實測（部署 ommd @ {t[:9]}）\nQA 實測：FAIL\n## PM 判定\nACCEPTANCE FAIL\n", T0 + 300)
        st, why = acc_stale.check(self.ctx, "SA-114", d)
        self.assertEqual(st, "stale")
        self.assertIn(f"程式 commit {fix[:9]}", why)

    def test_deploy_hash_done_task_fresh(self):
        """backlog 為 Done → 不判 c)，仍 FRESH；改回 Deployed／Redo → 過期（coordinator 2026-12-20 PR #447）。"""
        _, t, d = self.release_line(T0 + 100)
        self.acc("SA-113", f"# 驗收實測（部署 ommd @ {t[:9]}）\nACCEPTANCE PASS\n", T0 + 300)
        bl = "oh-my-moda/docs/requirements/backlog.md"
        self.write(bl, "| ID | Owner | Title | Status |\n|---|---|---|---|\n| SA-113 | sa | x | Done |\n")
        self.assertEqual(acc_stale.check(self.ctx, "SA-113", d)[0], "fresh")
        self.assertEqual(self.cli("--deployed", d, "SA-113"), (1, ["ACC-FRESH SA-113"]))
        for st in ("Deployed", "Redo", "In Progress"):
            self.write(bl, f"| ID | Owner | Title | Status |\n|---|---|---|---|\n| SA-113 | sa | x | {st} |\n")
            self.assertEqual(acc_stale.check(self.ctx, "SA-113", d)[0], "stale", st)

    def test_deploy_hash_retest_on_fixed_deploy_fresh(self):
        """重驗段記的部署已含修正 → 之後換新部署（同樣含修正）不過期：只比 hash 不同不算。"""
        _, t, d = self.release_line(T0 + 100)
        self.acc("SA-113", f"# 驗收實測（部署 ommd @ {t[:9]}）\nACCEPTANCE FAIL\n", T0 + 300)
        self.acc("SA-113", f"## 重驗（部署 `ommd` @ `{d[:9]}`；qa）\nQA 實測：PASS\n", T0 + 400, append=True)
        self.git("checkout", "-q", "release/v0.8.0")
        self.write("oh-my-moda/crates/rel.rs", "rc.4\n")
        self.commit("rc.4", T0 + 500)
        d2 = self.head()
        self.git("checkout", "-q", "main")
        self.assertEqual(acc_stale.check(self.ctx, "SA-113", d)[0], "fresh")
        self.assertEqual(acc_stale.check(self.ctx, "SA-113", d2)[0], "fresh")

    def test_deploy_hash_ancestor_and_other_task(self):
        """修正以祖先方式進部署（main 上部署）→ 過期；別的任務（SA-11）不受影響；只補筆記的任務 PR 不算；記不到實測 hash → 不判。"""
        t = self.head()
        self.acc("SA-11", f"# 驗收（部署 ommd @ {t[:9]}）\nACCEPTANCE PASS\n", T0 + 50)
        self.acc("SA-12", "# 驗收（部署 ommd @ ~/.cargo/bin/ommd）\nACCEPTANCE FAIL\n", T0 + 60)
        self.pr_merge(1, "SA-113-swe-1", T0 + 70, rel="oh-my-moda/crates/a.rs")
        self.pr_merge(2, "SA-12-swe-1", T0 + 75, rel="oh-my-moda/crates/b.rs")
        self.pr_merge(3, "SA-14-swe-1", T0 + 76)   # 只補筆記
        self.acc("SA-113", f"# 驗收（部署 ommd @ {t[:9]}）\nACCEPTANCE FAIL\n", T0 + 80)
        self.acc("SA-14", f"# 驗收（部署 ommd @ {t[:9]}）\nACCEPTANCE FAIL\n", T0 + 85)
        d = self.head()
        self.assertEqual(acc_stale.check(self.ctx, "SA-113", d)[0], "stale")
        self.assertEqual(acc_stale.check(self.ctx, "SA-11", d)[0], "fresh")
        self.assertEqual(acc_stale.check(self.ctx, "SA-14", d)[0], "fresh", "任務 PR 只補筆記 → 不算程式 commit")
        self.assertEqual(acc_stale.check(self.ctx, "SA-12", d)[0], "stale", "b) 仍成立（合併比實測新）")
        self.assertEqual(acc_stale.check(self.ctx, "SA-113", "deadbeef")[0], "fresh", "部署 hash 解析不到 → 不判")

    def test_pending_retest_awaits_pm(self):
        """pending：最新「## 重驗」段沒有判定行 → 待 PM 判定（2026-12-20 SA-113 swe-20261898）。"""
        self.write("oh-my-moda/docs/acceptance/SA-113.md",
                   "# 驗收\nACCEPTANCE FAIL\n## 重驗（部署 ommd @ ea688b711）\nQA 實測：FAIL\n## PM 判定\n**釐清完成：** 不需重派\nACCEPTANCE FAIL\n")
        self.write("oh-my-moda/docs/acceptance/SA-2.md", "# 驗收\nQA 實測：FAIL（待 PM 判定）\n")
        self.assertEqual(self.cli("pending", "SA-113", "SA-2", "SA-404"), (1, []), "已判定；沒有重驗段不算；沒有檔案不算")
        self.write("oh-my-moda/docs/acceptance/SA-113.md", "## 重驗（部署 ommd @ c5ad76799）\nQA 實測：PASS（待 PM 判定）\n", append=True)
        self.assertEqual(self.cli("pending", "SA-113", "SA-2"), (0, ["SA-113"]))
        self.write("oh-my-moda/docs/acceptance/SA-113.md", "## PM 判定\nACCEPTANCE PASS（附註）\n", append=True)
        self.assertEqual(self.cli("pending", "SA-113"), (0, ["SA-113"]), "PASS 但 backlog 仍 Redo → 待 PM 改 Done，不派 dev")
        self.write("oh-my-moda/docs/acceptance/SA-113.md", "## PM 改判\nACCEPTANCE FAIL\n", append=True)
        self.assertEqual(self.cli("pending", "SA-113"), (1, []), "最新一輪 FAIL → 照常派 Redo dev")
        self.write("docs/acceptance/SA-3.md", "x\n## 重驗\nQA 實測：PASS\n")
        self.assertTrue(acc_stale.pending(self.ctx, "SA-3"), "repo 根目錄 docs/acceptance 也接受")

    def test_placeholder_retest_stale_not_pending(self):
        """「## 重驗（待 qa）」佔位（無 qa 實測結果行）→ 過期、不列 pending；有實測結果行無判定 → 不過期、列 pending（2026-12-20 SA-065）。"""
        self.acc("SA-065", "| # | 條件 |\n|---|---|\n| 1 | x |\nQA 實測：FAIL（待 PM 判定）\n## PM 判定\nACCEPTANCE FAIL\n", T0 + 100)
        self.assertEqual(self.st("SA-065"), "fresh")
        self.acc("SA-065", "\n## 重驗（待 qa）\n", T0 + 200, append=True)
        self.assertEqual(self.cli("SA-065"), (0, ["ACC-STALE SA-065 最新重驗段尚無 qa 實測"]))
        self.assertEqual(self.cli("pending", "SA-065"), (1, []))
        self.acc("SA-065", "| # | 條件 |\n|---|---|\n| 1 | x |\nQA 實測：PASS（待 PM 判定）\n", T0 + 300, append=True)
        self.assertEqual(self.st("SA-065"), "fresh")
        self.assertEqual(self.cli("pending", "SA-065"), (0, ["SA-065"]))
        self.acc("SA-1", "x\n## 重驗（2026-12-19）\n- 結果：AC-1 PASS\nQA 重驗：PASS（待 PM 判定）\n## PM 判定\nACCEPTANCE PASS\n", T0 + 400)
        self.assertEqual(self.st("SA-1"), "fresh", "舊格式「QA 重驗：」無表格亦算實測")

    def test_withdrawn_sa110(self):
        """SA-110（89a0096ca）：PASS → PM 撤回 WITHDRAWN → 過期排 qa、無判定；qa 新重驗 PASS → 待 PM 判定（ACC-WITHDRAWN 2026-12-20）。"""
        f = "oh-my-moda/docs/acceptance/SA-110.md"
        self.acc("SA-110", "# 驗收\nQA 實測：PASS（待 PM 判定）\n## PM 判定\n- qa 證據充分\nACCEPTANCE PASS\n", T0 + 100)
        self.assertEqual(self.st("SA-110"), "fresh")
        self.assertEqual(acc_stale.verdict((self.root / f).read_text()), "PASS")
        self.acc("SA-110", "## PM 撤回判定（2026-12-20）\n- 撤回理由：未黑箱實測\nACCEPTANCE WITHDRAWN\n", T0 + 200, append=True)
        self.assertIn("ACCEPTANCE PASS", (self.root / f).read_text(), "舊判定行保留")
        self.assertEqual(self.cli("SA-110"), (0, ["ACC-STALE SA-110 PM 撤回判定"]), "規則 6① 排 qa、不推 PM")
        self.assertIsNone(acc_stale.verdict((self.root / f).read_text()), "acc_verdict 無判定")
        self.assertEqual(self.cli("pending", "SA-110"), (1, []))
        p = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "acc_stale.py"), "verdict"],
                           input=(self.root / f).read_text(), capture_output=True, text=True, check=False)
        self.assertEqual((p.returncode, p.stdout), (0, ""))
        self.acc("SA-110", "## 重驗（部署 ommd @ abc1234）\n| 1 | x |\nQA 實測：PASS（待 PM 判定）\n", T0 + 300, append=True)
        self.assertEqual(self.st("SA-110"), "fresh", "重驗段在撤回之後 → 照常（推 pm-judge）")
        self.assertIsNone(acc_stale.verdict((self.root / f).read_text()), "重驗段尚無判定 → pm-judge")
        self.assertEqual(self.cli("pending", "SA-110"), (0, ["SA-110"]))
        self.acc("SA-110", "## PM 判定\nACCEPTANCE PASS\n", T0 + 400, append=True)
        self.assertEqual(acc_stale.verdict((self.root / f).read_text()), "PASS")
        self.acc("SA-110", "## PM 撤回判定（2026-12-21）\nACCEPTANCE WITHDRAWN\n", T0 + 500, append=True)
        self.assertEqual(self.st("SA-110"), "stale", "重驗段內撤回同樣過期")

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

"""scripts/py/done_line.py 的 unittest（Done 稽核 ①②③⑤⑥ 的出版線退路；2026-12-23 DONE-AUDIT-release-lines）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import contextlib
import io
import json
import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import done_repo  # noqa: E402
import done_line as D  # noqa: E402

SLUG = "RELEASE-v0.8.0-d164-d165"


class DoneLine(done_repo.Repo):
    def setUp(self):
        super().setUp()
        self.base = self.git("rev-parse", "HEAD").stdout.strip()
        self._bp = D.BACKPORTS
        D.BACKPORTS = pathlib.Path(self.tmp.name) / "backports"

    def tearDown(self):
        D.BACKPORTS = self._bp
        super().tearDown()

    def release_pr(self, merged=True, title="D-164、D-165: 限縮範圍"):
        """RELEASE 分支 PR：D-164、D-165 各一個 crates commit，另有標題中段提到 SA-210 的 commit。"""
        self.git("checkout", "-q", "-b", SLUG, "main")
        self.write("oh-my-moda/crates/a.rs", "a\n")
        self.commit("D-164: scratchpad 豁免")
        self.write("oh-my-moda/crates/b.rs", "b\n")
        self.commit("D-165: purge 不刪檔")
        self.write("oh-my-moda/crates/c.rs", "c\n")
        self.commit("D-122: 測試改等提示符（SA-210 已改名）")
        head = self.git("rev-parse", "HEAD").stdout.strip()
        self.git("checkout", "-q", "main")
        body = f"**Task ID:** {SLUG}\n**PR:** #656\n**Head：** {head}\n**標題：** {title}\n"
        if merged:
            self.git("merge", "-q", "--no-ff", "-m", f"Merge pull request #656 from o/{SLUG}", SLUG)
            body += f"\n**已合入：** PR #656 {self.git('rev-parse', 'HEAD').stdout.strip()}（pr_merge.py）\n"
        self.write(f"handoff/{SLUG}-merge-platform.md", body)
        self.write(f"docs/test-reports/{SLUG}.md", "t\n")
        self.write(f"oh-my-moda/docs/qa/{SLUG}.md", "q\n")
        self.commit("reports")
        return head

    def line_commit(self, msg, tag, branch=None):
        """release 線（基於 init，不在 main）上的 crates commit 並打 tag → sha。"""
        self.git("checkout", "-q", "-B", "release/v0.8.0", self.base)
        self.write("oh-my-moda/crates/line.rs", msg + "\n")
        c = self.commit(msg)
        self.git("tag", tag)
        if branch:
            self.git("branch", "-f", branch, c)
        self.git("checkout", "-q", "main")
        return c

    def test_lead_ids(self):
        self.assertEqual(D.lead_ids("D-164、D-165: x"), ["D-164", "D-165"])
        self.assertEqual(D.lead_ids("SA-100-backport-v0.8.0: backport"), ["SA-100"])
        self.assertEqual(D.lead_ids("D-060 backport v0.8.0: x"), ["D-060"])
        self.assertEqual(D.lead_ids("fix: D-164"), [])

    def test_release_pr_facts(self):
        self.release_pr()
        for i in ("D-164", "D-165"):
            self.assertIn("改到 crates", D.fact(self.ctx, "code", i))
            self.assertIn(f"docs/test-reports/{SLUG}.md", D.fact(self.ctx, "test", i))
            self.assertIn(f"docs/qa/{SLUG}.md", D.fact(self.ctx, "qa", i))
            self.assertIn("已合入", D.fact(self.ctx, "merged", i))
        self.assertIsNotNone(D.fact(self.ctx, "test", "D-122"))   # commit 標題開頭
        for c in ("code", "test", "qa", "merged"):
            self.assertIsNone(D.fact(self.ctx, c, "SA-210"))     # 只在標題中段
            self.assertIsNone(D.fact(self.ctx, c, "D-16"))

    def test_unmerged_release_pr_ignored(self):
        self.release_pr(merged=False)
        for c in ("code", "test", "qa", "merged"):
            self.assertIsNone(D.fact(self.ctx, c, "D-164"))

    def test_release_pr_title_only(self):
        """PR 內 commit 標題沒帶 ID 時，紀錄「標題：」開頭列的 ID 也算。"""
        self.release_pr(title="D-170: 另一項")
        self.assertIsNotNone(D.fact(self.ctx, "test", "D-170"))

    def test_deployed_via_backport_registry(self):
        self.release_pr()
        c = self.line_commit("D-164: backport", "v0.8.0-rc.1")
        self.assertIsNone(D.fact(self.ctx, "deployed", "D-164"))
        D.BACKPORTS.write_text(f"D-164-backport-v0.8.0 D-164 0.8.0 {c} {self.base} -\n", encoding="utf-8")
        self.write("docs/releases/v0.8.0-rc.1.md", f"- 部署：DEPLOY PASS {c[:9]}（來源：CI）\n")
        self.commit("release report")
        self.assertIn(f"在部署 {c[:9]}", D.fact(self.ctx, "deployed", "D-164"))

    def test_line_only_fix(self):
        """只修單一版本線（D-160）：查該線 rc tag，不查 main。"""
        self.assertIsNone(D.fact(self.ctx, "code", "D-160"))
        c = self.line_commit("D-160: 權限閘門", "v0.8.0-rc.2", branch="D-160-backport-v0.8.0")
        self.assertIn("v0.8.0-rc.2", D.fact(self.ctx, "code", "D-160"))
        self.assertIn(c[:9], D.fact(self.ctx, "merged", "D-160"))
        self.assertIsNone(D.fact(self.ctx, "test", "D-160"))
        self.assertIsNone(D.fact(self.ctx, "deployed", "D-160"))
        self.write("oh-my-moda/docs/acceptance/D-160.md", f"## 驗收（v0.8.0-rc.2，部署 {c[:9]}）\n\nACCEPTANCE PASS\n")
        self.commit("acc")
        self.assertIn(c[:9], D.fact(self.ctx, "deployed", "D-160"))

    def test_line_version_from_release_report(self):
        c = self.line_commit("D-161: 修正", "v0.8.0-rc.3")
        self.assertIsNone(D.fact(self.ctx, "code", "D-161"))   # 找不到版本線
        self.write("docs/releases/v0.8.0-rc.3.md", f"```\n{c[:9]} D-161: 修正\n```\n")
        self.commit("release report")
        self.assertIsNotNone(D.fact(self.ctx, "code", "D-161"))
        done_repo.done_facts.STAMP.write_text(json.dumps({"hash": c}), encoding="utf-8")
        self.assertIsNotNone(D.fact(self.ctx, "deployed", "D-161"))

    def test_untagged_line_commit_ignored(self):
        self.git("checkout", "-q", "-b", "D-162-backport-v0.8.0", self.base)
        self.write("oh-my-moda/crates/x.rs", "x\n")
        self.commit("D-162: 尚未進 rc")
        self.git("checkout", "-q", "main")
        self.assertIsNone(D.fact(self.ctx, "code", "D-162"))

    def test_main_exit_codes(self):
        self.release_pr()
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(D.main(["--root", str(self.root), "merged", "D-164"]), 0)
            self.assertEqual(D.main(["--root", str(self.root), "merged", "D-999"]), 1)
        self.assertEqual(len(out.getvalue().splitlines()), 1)


if __name__ == "__main__":
    unittest.main()

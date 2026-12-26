"""scripts/py/review_reuse.py 的 unittest（併 main 後沿用原 PASS 判定）。
拋棄式真 git repo（origin 為本機 bare repo）；不連 herdr。反例各對應一條檢查，拿掉該檢查時對應測試要失敗。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_review_reuse.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import pr_lib as L  # noqa: E402
import review_reuse as RU  # noqa: E402
import review_start as RS  # noqa: E402

N = "7"
ENV = {**os.environ, "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1",
       "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
       "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid"}


class Repo(unittest.TestCase):
    """歷史：main(base)→m1 ；pr/x：X(x.txt) → A(a.txt＋y.txt)，A 的判定 PASS。"""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        d = pathlib.Path(self.tmp.name)
        self.origin, self.w = d / "origin.git", d / "w"
        self.git_(d, "init", "-q", "--bare", "-b", "main", str(self.origin))
        self.w.mkdir()
        self.git_(self.w, "init", "-q", "-b", "main")
        self.git_(self.w, "remote", "add", "origin", str(self.origin))
        self.write("a.txt", "base\n")
        self.commit("base")
        self.git_(self.w, "push", "-q", "origin", "main")
        self.write("m1.txt", "m1\n")
        self.commit("m1")
        self.git_(self.w, "push", "-q", "origin", "main")
        self.git_(self.w, "checkout", "-q", "-b", "pr/x")
        self.write("x.txt", "x\n")
        self.commit("X")
        self.write("a.txt", "branch\n")
        self.write("y.txt", "y\n")
        self.commit("A")
        self.A = self.rev("HEAD")
        self.ctx = L.Ctx(self.w)
        self.ctx.coord.mkdir(parents=True)
        self.ctx.handoff.mkdir(parents=True)
        self.set_review(self.A, "PASS")

    def tearDown(self):
        self.tmp.cleanup()

    # --- helpers -------------------------------------------------------
    def git_(self, cwd, *args, check=True):
        p = subprocess.run(["git", "-C", str(cwd), *args], env=ENV, capture_output=True, text=True)
        if check and p.returncode:
            raise AssertionError(f"git {args}: {p.stderr}")
        return p

    def write(self, path, text):
        (self.w / path).write_text(text, encoding="utf-8")

    def commit(self, msg):
        self.git_(self.w, "add", "-A")
        self.git_(self.w, "commit", "-q", "--allow-empty", "-m", msg)

    def rev(self, ref):
        return self.git_(self.w, "rev-parse", ref).stdout.strip()

    def commit_main(self, path, text, msg):
        """在 main 上加一個 commit 並推到 origin，回到 pr/x。"""
        self.git_(self.w, "checkout", "-q", "main")
        self.write(path, text + "\n")
        self.commit(msg)
        self.git_(self.w, "push", "-q", "origin", "main")
        self.git_(self.w, "checkout", "-q", "pr/x")

    def set_review(self, head, verdict, extra=""):
        self.ctx.review_file(N).write_text(
            f"# PR\n\n## Reply（review 判定寫在此行之後）\n**Head：** {head}\n**Review：** {verdict}\n{extra}")
        L.record_verdict(self.ctx, N, head, verdict)

    def merge_main(self):
        self.git_(self.w, "merge", "-q", "--no-edit", "origin/main")
        return self.rev("HEAD")

    def check(self, new):
        return RU.check(self.ctx, N, new)


class Reuse(Repo):
    def test_clean_merge_reused(self):
        self.commit_main("m2.txt", "m2", "m2")
        B = self.merge_main()
        self.assertEqual(self.check(B), (self.A, ""))

    def test_condition_words_in_note_do_not_block_reuse(self):
        """備註內的「須處理」「合併前」不算附帶條件（④ 只看判定區）。"""
        self.set_review(self.A, "PASS", extra="\n**備註：**\n- 文件小錯，合併前須處理\n")
        self.commit_main("m2.txt", "m2", "m2")
        B = self.merge_main()
        self.assertEqual(self.check(B), (self.A, ""))

    def test_condition_words_outside_note_still_block_reuse(self):
        self.set_review(self.A, "PASS", extra="\n附帶條件：合併前須處理 x\n\n**備註：**\n- 無\n")
        self.commit_main("m2.txt", "m2", "m2")
        B = self.merge_main()
        old, why = self.check(B)
        self.assertEqual(old, "")
        self.assertIn("附帶條件", why)

    def test_batch_kind_never_reused(self):
        """PR-793 review：批次 PASS 覆蓋多任務逐任務 diff，沿用等效未定義 → 一律重審。"""
        self.commit_main("m2.txt", "m2", "m2")
        B = self.merge_main()
        self.assertEqual(RU.check(self.ctx, N, B, "batch")[0], "")
        self.assertEqual(RU.check(self.ctx, N, B, "task")[0], self.A)

    def test_apply_writes_record_verdict_and_log(self):
        self.commit_main("m2.txt", "m2", "m2")
        B = self.merge_main()
        RU.apply(self.ctx, N, B, self.A)
        self.assertEqual(L.review_verdict(self.ctx, N, B), "PASS")
        self.assertEqual(L.ticket_head_verdict(self.ctx, N), (self.A, "PASS"), "沿用行不得改變判定解析")
        self.assertIn(f"舊 head {self.A}", self.ctx.review_file(N).read_text(encoding="utf-8"))
        self.assertIn(f"新 head {B}", (self.ctx.coord / "patrol.log").read_text(encoding="utf-8"))

    def test_start_returns_reused_without_herdr(self):
        self.commit_main("m2.txt", "m2", "m2")
        B = self.merge_main()
        with mock.patch.object(RS, "herdr_json", side_effect=AssertionError("herdr 不應被呼叫")):
            out = RS.start(self.ctx, "pr/x", N, B)
        self.assertTrue(out.startswith(f"REVIEW REUSED PR #{N}"), out)
        self.assertEqual(L.review_verdict(self.ctx, N, B), "PASS")

    def test_conflict_resolved_merge_re_reviewed(self):
        self.commit_main("a.txt", "main\n", "main a")
        self.git_(self.w, "merge", "-q", "--no-edit", "origin/main", check=False)   # 衝突
        self.write("a.txt", "resolved\n")
        self.git_(self.w, "add", "a.txt")
        self.git_(self.w, "commit", "-q", "--no-edit")
        B = self.rev("HEAD")
        self.assertEqual(self.check(B)[0], "", "解過衝突的合併必須重審")

    def test_merge_plus_extra_change_re_reviewed(self):
        self.commit_main("m2.txt", "m2", "m2")
        self.git_(self.w, "merge", "-q", "--no-commit", "--no-ff", "origin/main")
        self.write("extra.txt", "夾帶改動\n")
        self.git_(self.w, "add", "-A")
        self.git_(self.w, "commit", "-q", "-m", "merge plus extra")
        B = self.rev("HEAD")
        self.assertEqual(self.check(B)[0], "", "合併夾帶改動（tree 與自動合併不同）必須重審")

    def test_extra_self_commit_re_reviewed(self):
        self.commit_main("m2.txt", "m2", "m2")
        self.merge_main()
        self.write("self.txt", "自寫\n")
        self.commit("self")
        C = self.rev("HEAD")
        self.assertEqual(self.check(C)[0], "", "另有自寫 commit 必須重審")

    def test_old_verdict_fail_re_reviewed(self):
        self.set_review(self.A, "FAIL")
        self.commit_main("m2.txt", "m2", "m2")
        B = self.merge_main()
        self.assertEqual(self.check(B)[0], "", "FAIL 不沿用")

    def test_force_push_rewrite_re_reviewed(self):
        """A 不是新 head 的祖先：X 之上以 commit-tree 重做成 merge(X, m1)（改寫歷史）。"""
        X = self.rev("HEAD~1")
        tree = self.rev("HEAD~1^{tree}")
        m1 = self.rev("origin/main")   # main 的 tip（m1 commit，X 的祖先）
        M = self.git_(self.w, "commit-tree", tree, "-p", X, "-p", m1, "-m", "rewrite").stdout.strip()
        self.assertEqual(self.check(M)[0], "", "舊 head 不是新 head 的祖先必須重審")

    def test_non_main_merge_re_reviewed(self):
        """M 以舊 head A 為第一親代、X（A~1，不在 origin/main 上）為第二親代，tree 取 A 的 tree。
        ②（A 是 M 的祖先）通過，故必須在 _merge_ok 的「恰有一個親代在 origin/main 上」檢查拒絕。"""
        tree = self.rev(f"{self.A}^{{tree}}")
        X = self.rev(f"{self.A}~1")
        M = self.git_(self.w, "commit-tree", tree, "-p", self.A, "-p", X, "-m", "non-main").stdout.strip()
        self.assertEqual(self.check(M)[0], "", "兩親代都不在 origin/main 上（非併入 main）必須重審")

    def test_condition_in_verdict_re_reviewed(self):
        self.set_review(self.A, "PASS", extra="合併前須處理：補測試\n")
        self.commit_main("m2.txt", "m2", "m2")
        B = self.merge_main()
        self.assertEqual(self.check(B)[0], "", "原判定附帶條件必須重審")

    def test_query_error_re_reviewed(self):
        """舊 head 物件不存在（查詢失敗）→ 重審。"""
        self.set_review("c" * 40, "PASS")
        self.commit_main("m2.txt", "m2", "m2")
        B = self.merge_main()
        self.assertEqual(self.check(B)[0], "", "查詢失敗必須重審")

    def test_fetch_failure_re_reviewed(self):
        self.commit_main("m2.txt", "m2", "m2")
        B = self.merge_main()
        self.git_(self.w, "remote", "set-url", "origin", str(self.w / "nope.git"))
        self.assertEqual(self.check(B)[0], "", "fetch origin main 失敗必須重審")


if __name__ == "__main__":
    unittest.main()

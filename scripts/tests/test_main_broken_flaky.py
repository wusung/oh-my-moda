"""main_broken.py fix-dispatch 的偶發標記（2026-12-24 PUMP-flaky-mainci-dispatch：MAIN-CI-fail-37b292303660 偶發測試，triage 裁決要修，
下一個 main run 剛好綠 → 推進器沒派 swe、patrol.log 也沒有略過原因）。
驗收：有「**偶發：**」、main 綠、有名額 → 派 swe（--no-overflow）；名額滿 → 排隊不超額；修正分支已合入 → 不再派；沒有標記、main 綠 → 不派，log 一行。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_main_broken*.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock

sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "py"))
sys.path.append(str(pathlib.Path(__file__).resolve().parent))
import main_broken as M  # noqa: E402
import pr_lib as L  # noqa: E402
from test_main_broken import RED, git, nongit, sh  # noqa: E402

REPO = pathlib.Path(__file__).resolve().parents[2]
GREEN = {"status": "pass", "sha": "f" * 40, "run": "950"}
STARTED = (0, "SWE-FIX STARTED swe-9 wD:p9\n", "")


class Flaky(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name) / "repo"
        (self.root / "handoff" / "archive").mkdir(parents=True)
        git(self.tmp.name, "init", "-q", "-b", "main", str(self.root))
        for k, v in (("user.name", "t"), ("user.email", "t@t")):
            git(self.root, "config", k, v)
        git(self.root, "commit", "-q", "--allow-empty", "-m", "壞掉的 commit（偶發測試）")
        self.bad = git(self.root, "rev-parse", "HEAD")
        git(self.root, "commit", "-q", "--allow-empty", "-m", "之後的 commit，CI 剛好綠")
        self.after = git(self.root, "rev-parse", "HEAD")
        self.tid = f"MAIN-CI-fail-{self.bad[:12]}"
        self.ctx = L.Ctx(self.root)
        self.ctx.pump_dir.mkdir(parents=True)
        (self.ctx.pump_dir / "main-red-check").touch()   # red_triage 節流中：只看 verify-fail 派工

    def tearDown(self):
        self.tmp.cleanup()

    def ticket(self, flaky=True, age=600):
        p = self.root / "handoff" / f"{self.tid}-verify-fail.md"
        p.write_text(f"**Task ID:** {self.tid}\n" + ("**偶發：** 跨 process 競態，偶爾失敗\n" if flaky else "") + "**分類：** 實作缺陷\n")
        t = time.time() - age
        os.utime(p, (t, t))

    def dispatch(self, st, rv=STARTED, runs=None):
        runs = [("951", self.after, "success")] if runs is None else runs   # bad 之後的綠 run（green_after 會判已修）
        (self.ctx.pump_dir / f"main-fix-try-{self.tid}").unlink(missing_ok=True)
        with mock.patch.object(M, "main_state", return_value=st), mock.patch.object(M, "_repo", return_value="me/r"), \
                mock.patch.object(M, "main_runs", return_value=runs), mock.patch.object(L, "run", side_effect=sh(rv)) as r, \
                mock.patch.object(M, "run_green", return_value=True):
            return M.fix_dispatch(self.ctx), nongit(r)

    def log_lines(self):
        f = self.ctx.log_file
        return f.read_text(encoding="utf-8").splitlines() if f.exists() else []

    def two_tickets(self):
        """較新的單沒有標記（另一個 commit），較舊的單有「**偶發：**」。"""
        self.ticket(flaky=True, age=1200)
        new = f"MAIN-CI-fail-{self.after[:12]}"
        p = self.root / "handoff" / f"{new}-verify-fail.md"
        p.write_text(f"**Task ID:** {new}\n**分類：** 實作缺陷\n")
        t = time.time() - 300
        os.utime(p, (t, t))
        return new

    def test_newer_unflagged_does_not_block_older_flaky(self):
        """PR #770 review：main 綠、新單無標記 → 不派新單（log 一行）、繼續派較舊的偶發單；300 秒內下一輪新單節流也不擋。"""
        new = self.two_tickets()
        out, calls = self.dispatch(GREEN)
        self.assertEqual(out, "MAINFIX SWE-FIX STARTED swe-9 wD:p9")
        self.assertEqual([c[-2:] for c in calls], [[self.tid, "--no-overflow"]])
        self.assertEqual(sum(f"{new}-verify-fail.md 不派 swe" in x for x in self.log_lines()), 1)
        self.assertTrue((self.ctx.pump_dir / f"main-fix-try-{new}").exists())
        out, calls = self.dispatch(GREEN)   # 新單仍在 300 秒節流內
        self.assertEqual([c[-2:] for c in calls], [[self.tid, "--no-overflow"]], out)
        self.assertEqual(sum(f"{new}-verify-fail.md 不派 swe" in x for x in self.log_lines()), 1, "同一單只記一次")

    def test_newer_unflagged_red_keeps_newest_only(self):
        """main 紅：維持只處理最新一張未修的單（CAP+1），較舊的偶發單不同時派。"""
        new = self.two_tickets()
        out, calls = self.dispatch(RED, runs=[])
        self.assertEqual([c[-1] for c in calls], [new], out)

    def test_newer_unflagged_with_pr_record_older_flaky_green(self):
        """新單已有 PR 紀錄（修正中）、main 綠 → 較舊的偶發單仍派。"""
        new = self.two_tickets()
        (self.root / "handoff" / f"{new}-merge-platform.md").write_text("x\n")
        out, calls = self.dispatch(GREEN)
        self.assertEqual([c[-2:] for c in calls], [[self.tid, "--no-overflow"]], out)

    def test_flaky_green_dispatches_normal_cap(self):
        self.ticket()
        self.assertEqual(M.flaky_reason(self.ctx, self.tid), "跨 process 競態，偶爾失敗")
        out, calls = self.dispatch(GREEN)
        self.assertEqual(out, "MAINFIX SWE-FIX STARTED swe-9 wD:p9", "main 綠、之後有綠 run 仍派")
        self.assertEqual(len(calls), 1)
        self.assertEqual(calls[0][-2:], [self.tid, "--no-overflow"], "一般 swe 上限，不超額")
        self.assertIn("偶發 main CI 失敗", self.log_lines()[-1])

    def test_flaky_green_cap_full_queues(self):
        self.ticket()
        out, calls = self.dispatch(GREEN, rv=(0, "SWE-FIX SKIP swe 已達上限 3/3，排隊\n", ""))
        self.assertEqual(out, "MAINFIX SWE-FIX SKIP swe 已達上限 3/3，排隊")
        self.assertEqual(calls[0][-1], "--no-overflow")

    def test_flaky_red_keeps_overflow(self):
        self.ticket()
        out, calls = self.dispatch(dict(RED, sha=self.after))
        self.assertEqual(out, "MAINFIX SWE-FIX STARTED swe-9 wD:p9")
        self.assertEqual(calls[0][-1], self.tid, "main 紅 → 照舊 CAP+1（不帶 --no-overflow）")

    def test_swe_fix_start_cap_line(self):
        """swe-fix-start.sh 名額行：MAIN-CI-fail 一般 CAP+1；帶 --no-overflow → CAP。"""
        line = [ln for ln in (REPO / "scripts" / "swe-fix-start.sh").read_text(encoding="utf-8").splitlines() if ln.startswith("c=$CAP;")]
        self.assertEqual(len(line), 1)
        pre = 'CAP=3; REL_CAP=1; rel=""; mf=1; role_count(){ echo 3; }\n'

        def run(*args):
            r = subprocess.run(["bash", "-c", pre + line[0] + "\necho OPEN", "x", self.tid, *args], capture_output=True, text=True)
            return r.stdout.strip().splitlines()[-1]
        self.assertEqual(run(), "OPEN", "3/4：main 紅的修正單可超額 1 個")
        self.assertEqual(run("--no-overflow"), "SWE-FIX SKIP swe 已達上限 3/3，排隊")

    def test_flaky_merged_fix_branch_not_dispatched(self):
        self.ticket(age=3600)
        git(self.root, "checkout", "-q", "-b", f"{self.tid}-swe-4")
        git(self.root, "commit", "-q", "--allow-empty", "-m", "fix flaky")
        git(self.root, "checkout", "-q", "main")
        git(self.root, "merge", "-q", "--no-ff", "-m", f"Merge pull request #800 from me/{self.tid}-swe-4", f"{self.tid}-swe-4")
        out, calls = self.dispatch(GREEN)
        self.assertTrue(out.startswith(f"MAINFIX SKIP {self.tid} 已修（已合併 "), out)
        self.assertEqual(calls, [])
        (self.root / "handoff" / "archive" / f"{self.tid}-merge-platform.md").write_text("x")
        self.assertIn("PR 紀錄已歸檔", self.dispatch(GREEN)[0])

    def test_unmarked_green_not_dispatched_logs_once(self):
        self.ticket(flaky=False)
        self.assertIsNone(M.flaky_reason(self.ctx, self.tid))
        for _ in range(3):
            out, calls = self.dispatch(GREEN)
            self.assertIn("main 不是紅的", out)
            self.assertEqual(calls, [])
        lines = self.log_lines()
        self.assertEqual(len(lines), 1, lines)
        self.assertIn(f"{self.tid}-verify-fail.md 不派 swe：main 不是紅的", lines[0])
        self.assertIn("**偶發：**", lines[0])

    def test_unmarked_red_green_after_still_resolved(self):
        """沒有標記：main 紅、之後綠過 → 照舊判已修（2026-12-17 重複派工），log 一行。"""
        self.ticket(flaky=False)
        for _ in range(2):
            out, calls = self.dispatch(dict(RED, sha=self.after), runs=[("952", self.after, "success")])
            self.assertEqual(out, f"MAINFIX SKIP {self.tid} 已修（main {self.after[:12]} 之後 CI 已綠，run 952）")
            self.assertEqual(calls, [])
        self.assertEqual(len(self.log_lines()), 1)

    def test_unknown_state_no_log(self):
        self.ticket(flaky=False)
        out, _ = self.dispatch({"status": "unknown", "why": "gh 失敗"})
        self.assertIn("main 不是紅的（unknown：gh 失敗）", out)
        self.assertEqual(self.log_lines(), [], "狀態查不到不算「main 已綠」")


if __name__ == "__main__":
    unittest.main()

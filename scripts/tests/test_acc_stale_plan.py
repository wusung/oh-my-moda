"""acc_stale.MemoCtx（plan／accept_facts.py 用）與逐 ID 判定等價（PUMP-perf 2026-12-24）。

沿用 test_acc_stale.AccStale 的全部情境：每次判定同時以 pr_lib.Ctx（原逐 ID 路徑）、MemoCtx（記憶化＋cat-file --batch）
與帶增量快取的 MemoCtx（快取檔跨判定保留，main 前進後走 path_log_cache 增量）各算一次，三者須完全相同。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import pathlib
import sys
import unittest

sys.path.append(str(pathlib.Path(__file__).resolve().parent))
sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "py"))
import acc_stale  # noqa: E402
import test_acc_stale as base  # noqa: E402


class AccStalePlanEquiv(base.AccStale):
    def st(self, i):
        want = acc_stale.check(self.ctx, i)
        self.assertEqual(acc_stale.check(acc_stale.MemoCtx(self.root), i), want)
        c = acc_stale.MemoCtx(self.root, str(pathlib.Path(self.tmp.name) / "acc-log-cache.json"))
        self.assertEqual(acc_stale.check(c, i), want)
        c.paths.save()
        return want[0]

    def test_memo_show_and_cat_file_match_git(self):
        self.acc("SA-1", "第一行\r\n第二行\n", base.T0 + 10)
        m = acc_stale.MemoCtx(self.root)
        for args in (("show", "main:oh-my-moda/docs/acceptance/SA-1.md"), ("show", "main:nope.md"),
                     ("cat-file", "-e", "main:oh-my-moda/docs/acceptance/SA-1.md"), ("cat-file", "-e", "main:nope.md"),
                     ("cat-file", "-e", "main:oh-my-moda")):
            got, want = m.git(*args), self.ctx.git(*args)
            self.assertEqual((got[0] == 0, got[1]), (want[0] == 0, want[1]), args)
        self.assertEqual(m.git("show", "main:oh-my-moda")[1], self.ctx.git("show", "main:oh-my-moda")[1])   # tree：退回 git show


if __name__ == "__main__":
    unittest.main()

"""審查佇列的 lead 優先清單（review_prio.py；REVIEW-PRIO-lead-list 2026-12-24）。
三級：擋出版 → lead 清單（docs/coordination/review-priority.txt，依檔案順序）→ 一般；清單不存在／空白／格式錯誤 → 舊排序；
關閉／合併的 PR 不在佇列，對應行自然失效。推進器 worker、review_queue、review_next 都經 review_prio.order。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import pathlib
import sys
import time
import unittest
from unittest import mock

sys.path.append(str(pathlib.Path(__file__).resolve().parent))
import test_review_next as T  # noqa: E402  只用 Base 與輔助函式，不繼承其測試
from test_review_next import H1, H2, H3, H4, L, N, P, Q, R  # noqa: E402

H5 = "e" * 40


class Lead(T.Base):
    def lead(self, text):
        self.ctx.coord.mkdir(parents=True, exist_ok=True)
        (self.ctx.coord / R.LEAD_LIST).write_text(text, encoding="utf-8")

    def items(self):
        # (開始等的時間, 編號 int, n, 分支, head)：數字越小等越久
        return [(10, 3, "3", "pr/foo", H1),                # 一般、等最久
                (20, 5, "5", "SA-1-swe-1", H2),            # 一般
                (300, 8, "8", "D-118-swe-20262002", H3),   # 出版阻斷單的任務
                (200, 731, "731", "D-217-swe-20262300", H4),
                (100, 737, "737", "D-200-swe-20262310", H5)]

    def order(self):
        return [x[2] for x in R.order(self.ctx, self.items())]

    def test_old_order(self):
        """沒有清單：擋出版 → 等最久者先審（舊行為）。"""
        self.blocker("D-118-swe-20262002.md", "D-118")
        want = ["8", "3", "5", "737", "731"]
        self.assertEqual(self.order(), want, "檔案不存在")
        for text in ("", "\n  \n", "# 只有註解\n", "???\nd-200\n-\nD200x!\n12a\n#\n"):
            with self.subTest(text=text):
                self.lead(text)
                self.assertEqual(R.lead_entries(self.ctx), [])
                self.assertEqual(self.order(), want)

    def test_unreadable_list_is_old_order(self):
        self.lead("D-200\n")
        with mock.patch.object(pathlib.Path, "read_text", side_effect=PermissionError("denied")):
            self.assertEqual(R.lead_entries(self.ctx), [])
        (self.ctx.coord / R.LEAD_LIST).unlink()
        (self.ctx.coord / R.LEAD_LIST).mkdir()   # 是目錄 → 讀不到
        self.assertEqual(R.lead_entries(self.ctx), [])
        self.assertEqual(self.order(), ["3", "5", "737", "731", "8"])

    def test_tiers_blocker_then_list_in_file_order_then_normal(self):
        self.blocker("D-118-swe-20262002.md", "D-118")
        self.lead("D-217\n737\nD-118\n")    # D-118 已是擋出版：清單不把它降級
        self.assertEqual(self.order(), ["8", "731", "737", "3", "5"])
        self.lead("D-200\nD-217\n")
        self.assertEqual(self.order(), ["8", "737", "731", "3", "5"])

    def test_task_id_and_pr_number_entries(self):
        self.lead("#5   v0.11.0 條件（行內註解）\n# 註解行\n\nD-200 使用者指定\nbad line!\n003\n")
        self.assertEqual(R.lead_entries(self.ctx), [("pr", "5"), ("tid", "D-200"), ("pr", "3")])
        self.assertEqual(self.order(), ["5", "737", "3", "731", "8"])
        self.assertEqual(R.lead_rank(self.ctx, 737, "D-200-swe-20262310", R.lead_entries(self.ctx)), 1)
        self.assertIsNone(R.lead_rank(self.ctx, 731, "D-217-swe-20262300", R.lead_entries(self.ctx)))
        self.assertIsNone(R.lead_rank(self.ctx, 9, "pr/D-200", R.lead_entries(self.ctx)), "pr/* 分支沒有 Task ID")

    def test_closed_or_merged_entries_ignored(self):
        """清單裡的 PR／任務已關閉或合併（不在佇列）→ 不影響其他 PR 的順序，也不需清理。"""
        self.lead("999\nD-194\nD-200\n")
        self.assertEqual(self.order(), ["737", "3", "5", "731", "8"])

    def test_review_queue_uses_lead_list(self):
        now = time.time()
        self.lead("D-217\n")
        self.rows(("5", "SA-1-swe-1", H1, 900), ("731", "D-217-swe-20262300", H2, 60), ("9", "pr/backport-unseal", H3, 30))
        rows = P.read_results(self.ctx)
        self.assertEqual(Q.waiting(self.ctx, rows, now), ["9", "731", "5"])
        self.assertEqual(Q.position(self.ctx, rows, "731", now), (2, 3))

    def test_reason(self):
        self.lead("D-217\n")
        self.assertEqual(R.reason(self.ctx, "731", "D-217-swe-20262300"), "lead 優先清單第 1 筆")
        self.assertEqual(R.reason(self.ctx, "9", "pr/backport-unseal"), "backport 分支")
        self.assertEqual(R.reason(self.ctx, "5", "SA-1-swe-1"), "")


class LeadNext(T.Base):
    """review_next 快速路徑：依清單開下一張；關閉的清單 PR 跳過；同一 head 600 秒最多試一次。"""

    def setUp(self):
        super().setUp()
        self.spawned = []
        p = mock.patch.object(P, "spawn", side_effect=lambda cmd, log: self.spawned.append(cmd))
        p.start()
        self.addCleanup(p.stop)
        T.Next.herdr(self, status="idle")

    def lead(self, text):
        self.ctx.coord.mkdir(parents=True, exist_ok=True)
        (self.ctx.coord / R.LEAD_LIST).write_text(text, encoding="utf-8")

    def test_starts_lead_list_first(self):
        self.lead("737\nD-217\n")
        self.ctx.review_rec.write_text(f"4 {H4} wD:pGONE {int(time.time()) - 900} pr/x\n")
        self.rows(("5", "SA-1-swe-1", H1, 900), ("731", "D-217-swe-20262300", H2, 60), ("737", "D-200-swe-20262310", H3, 30))
        T.Next.gh(self, {"5": ("OPEN", H1), "731": ("OPEN", H2), "737": ("MERGED", H3)})
        self.assertEqual(N.run(self.ctx), "STARTED #731 #5", "737 已合併 → 跳過；731 在清單 → 先於等較久的 5（上限 3，兩張都開）")
        self.assertEqual([c[4] for c in self.spawned if c[0] == "bash"], ["731", "5"])
        self.assertIn("lead 優先清單第 2 筆", self.ctx.log_file.read_text())
        self.assertTrue((self.ctx.pump_dir / f"review-try-731-{H2[:12]}").exists())
        self.assertFalse((self.ctx.pump_dir / f"review-try-737-{H3[:12]}").exists())


if __name__ == "__main__":
    unittest.main()

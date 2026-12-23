"""scripts/py/done_decided.py 的 unittest（Done 稽核：已裁決維持 Done 的同一組 ❌ 不再計入；2026-12-23）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import contextlib
import io
import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import done_repo  # noqa: E402
import done_decided as D  # noqa: E402

TS = "2026-12-23 10:00:34"
ROWS = {"D-122": "✅ ❌ ❌ ❌ ❌ ❌ ✅", "SA-064": "❌ ✅ ✅ ✅ ✅ ❌ ❌", "SA-203": "✅ ✅ ✅ ❌ ✅ ✅ ✅",
        "SA-067": "✅ ✅ ✅ ✅ ✅ ❌ ✅", "SA-221": "✅ ✅ ✅ ✅ ✅ ✅ ❌", "D-020": "✅ ✅ ✅ ❌ ✅ ✅ ✅"}
DECISION = f"""# Done 稽核裁決（lead）

對象：/x/docs/coordination/done-audit.md（{TS}，main e67bc36da），①～⑥ 不一致。

## 改回 In Progress

| ID | 事實 | 處置 |
|---|---|---|
| SA-067 | x | 改回 |

## 維持 Done

| 類別 | ID | 理由 |
|---|---|---|
| 出版分支（②③④⑤⑥） | D-122 SA-064(已改) ~~D-020~~ | 修正見 SA-203 的 PR |

SA-221 只有 ⑦ ❌，不在 30 項內：PM 已判定 v0.9.0 起 PASS，維持 Done。
"""


def audit(ts, rows):
    body = "".join(f"| {i} | {' | '.join(c.split())} |\n" for i, c in rows.items())
    return f"# Done 稽核（{ts}，main abc）\n\n| ID | ① | ② | ③ | ④ | ⑤ | ⑥ | ⑦ |\n|---|---|---|---|---|---|---|---|\n{body}"


class DoneDecided(done_repo.Repo):
    def setUp(self):
        super().setUp()
        self.write(D.AUDIT, audit(TS, ROWS))
        self.commit("audit 12-23")
        self.write(f"{D.DEC_DIR}/done-audit-decisions-20261223.md", DECISION)
        self.commit("decisions")
        self.write(D.AUDIT, audit("2026-12-24 10:00:00", {"D-122": "❌ ❌ ❌ ❌ ❌ ❌ ❌"}))
        self.commit("audit 12-24")   # 之後的報告不影響已裁決組合

    def test_decided_ids(self):
        self.assertEqual(D.decided_ids(DECISION), {"D-122", "SA-221"})

    def test_audit_rows_with_note(self):
        rows = D.audit_rows("| D-122（已裁決維持 Done（x.md）） | ✅ | ❌ | ✅ | ✅ | ✅ | ✅ | ❌ |\n| ID | ① | ② | ③ | ④ | ⑤ | ⑥ | ⑦ |\n")
        self.assertEqual(rows, {"D-122": {2, 7}})

    def test_subset_is_decided(self):
        self.assertEqual(D.check(self.ctx, "D-122", {2, 3, 4, 5, 6}), "done-audit-decisions-20261223.md")
        self.assertIsNotNone(D.check(self.ctx, "D-122", {2, 3}))       # ❌ 減少
        self.assertIsNotNone(D.check(self.ctx, "SA-221", {7}))

    def test_changed_combination_relisted(self):
        self.assertIsNone(D.check(self.ctx, "D-122", {1, 2}))           # 新增 ①
        self.assertIsNone(D.check(self.ctx, "D-122", set()))

    def test_not_decided_ids(self):
        for i in ("SA-064", "SA-067", "SA-203", "D-020"):
            self.assertIsNone(D.check(self.ctx, i, {4}), i)

    def test_fallback_to_audit_at_decision_commit(self):
        """裁決檔沒有「對象」行 → 用裁決檔首次 commit 時的 done-audit.md。"""
        self.write(D.AUDIT, audit("2026-12-25 10:00:00", {"D-200": "✅ ❌ ✅ ✅ ✅ ✅ ✅"}))
        self.commit("audit 12-25")
        self.write(f"{D.DEC_DIR}/done-audit-decisions-20261225.md",
                   "# 裁決\n\n| 類別 | ID | 理由 |\n|---|---|---|\n| 只改測試 | D-200 | x |\n")
        self.commit("decisions 12-25")
        self.assertEqual(D.check(self.ctx, "D-200", {2}), "done-audit-decisions-20261225.md")
        self.assertIsNone(D.check(self.ctx, "D-200", {3}))

    def test_main(self):
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(D.main(["--root", str(self.root), "D-122", "0", "1", "1", "0", "0", "0", "0"]), 0)
            self.assertEqual(D.main(["--root", str(self.root), "D-122", "1", "0", "0", "0", "0", "0", "0"]), 1)
            self.assertEqual(D.main(["--root", str(self.root), "D-122", "0", "0", "0", "0", "0", "0", "0"]), 1)
        self.assertEqual(out.getvalue(), "已裁決維持 Done（done-audit-decisions-20261223.md）\n")


if __name__ == "__main__":
    unittest.main()

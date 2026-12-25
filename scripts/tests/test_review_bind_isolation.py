"""review_slots.bind 只改自己 token 的紀錄（M4b 變異證明缺口的回歸測試）。

情境：同一 (PR, head) 有兩筆預留紀錄 A、B（token 不同，例如舊預留與新預留並存）。
bind(token A) 只能把 A 的 pane 換成實際 pane；B 的 pane 必須仍為 '-'。
變異（review_slots.bind 改成 `if (r.n, r.head) == (str(n), head)`）會同時改寫 A 與 B，本測試須失敗。

直接寫入狀態檔（review_state.write）建立兩筆同 (PR, head) 紀錄；reserve_tok 對同 (PR, head) 會回 dup，無法用它建立。
herdr 不連線；不呼叫 review-start.sh。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_review_bind_isolation.py'
"""
import pathlib
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import pr_lib as L  # noqa: E402
import review_slots as V  # noqa: E402
import review_state as S  # noqa: E402

H0 = "0" * 40
TOK_A = "t" + "a" * 16
TOK_B = "t" + "b" * 16


class BindIsolation(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.ctx = L.Ctx(pathlib.Path(self.tmp.name) / "repo")
        self.ctx.coord.mkdir(parents=True)

    def seed_two_same_pr_head(self):
        S.write(self.ctx.review_rec, [
            S.Rec("7", H0, "-", 1000, "pr/a", TOK_A),
            S.Rec("7", H0, "-", 1000, "pr/a", TOK_B),
        ])

    def panes(self):
        return [(r.tok, r.pane, r.epoch) for r in S.read(self.ctx.review_rec)]

    def test_bind_token_a_leaves_same_pr_head_token_b_unchanged(self):
        self.seed_two_same_pr_head()
        self.assertTrue(V.bind(self.ctx, 7, H0, "wD:pA", TOK_A))
        self.assertEqual(self.panes(), [(TOK_A, "wD:pA", 1000), (TOK_B, "-", 1000)],
                         "bind(A) 只改 A；B 仍為 '-' 且 epoch 不變")

    def test_bind_token_b_leaves_same_pr_head_token_a_unchanged(self):
        self.seed_two_same_pr_head()
        self.assertTrue(V.bind(self.ctx, 7, H0, "wD:pB", TOK_B))
        self.assertEqual(self.panes(), [(TOK_A, "-", 1000), (TOK_B, "wD:pB", 1000)],
                         "bind(B) 只改 B；A 仍為 '-'")

    def test_bind_with_unknown_token_changes_nothing(self):
        self.seed_two_same_pr_head()
        self.assertFalse(V.bind(self.ctx, 7, H0, "wD:pX", "t" + "c" * 16))
        self.assertEqual(self.panes(), [(TOK_A, "-", 1000), (TOK_B, "-", 1000)])


if __name__ == "__main__":
    unittest.main()

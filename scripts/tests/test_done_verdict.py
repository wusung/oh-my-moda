"""scripts/py/done_verdict.py 的 unittest（Done 稽核 ⑦：舊版本線 FAIL、後續版本 PASS；2026-12-23）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import contextlib
import io
import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import done_repo  # noqa: E402
import done_verdict as V  # noqa: E402

HEAD = "# 驗收 SA-091\n\nQA 實測：PASS\n\n## PM 判定（2026-12-17）\n\nACCEPTANCE PASS\n\n"
MULTI = ("## 重驗（v0.8.0-rc.18，部署 6dda6cdcc）\n\nQA 實測：FAIL（待 PM 判定）\n\n"
         "## PM 判定（2026-12-23，v0.8.0-rc.18 6dda6cdcc；v0.9.0-rc.8 a10d154f3）\n\n"
         "- **v0.9.0-rc.8 PASS：** 同一支腳本 5 條全部通過。\n- **v0.8.0 線 FAIL：** 修正沒有帶入該線。\n\nACCEPTANCE FAIL\n")


class DoneVerdict(done_repo.Repo):
    def acc(self, text, i="SA-091"):
        self.write(f"oh-my-moda/docs/acceptance/{i}.md", text)
        self.commit(f"acc {i}")

    def test_old_line_fail_later_pass(self):
        self.acc(HEAD + MULTI)
        v, why = V.verdict(self.ctx, "SA-091")
        self.assertEqual(v, "PASS")
        self.assertIn("v0.9.0", why)

    def test_plain_fail(self):
        self.acc(HEAD + "## 重驗（v0.9.0-rc.8）\n\nQA 實測：FAIL\n\n## PM 判定\n\n- v0.9.0-rc.8 FAIL：條件 #1。\n\nACCEPTANCE FAIL\n")
        self.assertEqual(V.verdict(self.ctx, "SA-091")[0], "FAIL")

    def test_newer_line_fail(self):
        """PASS 的版本比 FAIL 舊（新版退步）→ 仍 FAIL。"""
        self.acc(HEAD + MULTI.replace("v0.9.0-rc.8 PASS", "v0.7.0-rc.8 PASS"))
        self.assertEqual(V.verdict(self.ctx, "SA-091")[0], "FAIL")

    def test_fail_in_both_lines(self):
        self.acc(HEAD + MULTI + "- v0.9.0 FAIL：也壞了\n")
        self.assertEqual(V.verdict(self.ctx, "SA-091")[0], "FAIL")

    def test_pass_and_missing(self):
        self.acc(HEAD)
        self.assertEqual(V.verdict(self.ctx, "SA-091")[0], "PASS")
        self.assertIsNone(V.verdict(self.ctx, "SA-999")[0])

    def test_main_prints_only_verdict(self):
        self.acc(HEAD + MULTI)
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(V.main(["--root", str(self.root), "SA-091"]), 0)
        self.assertEqual(out.getvalue(), "PASS\n")
        with contextlib.redirect_stdout(io.StringIO()) as out:
            V.main(["--root", str(self.root), "SA-999"])
        self.assertEqual(out.getvalue(), "")


if __name__ == "__main__":
    unittest.main()

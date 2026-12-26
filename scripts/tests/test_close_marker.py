"""scripts/py/close_marker.py：交接單 Reply 結案標記單一定義（work_audit／rel_start／lead_nudge／lib-roles.sh blk_closed）。"""
import pathlib
import subprocess
import sys
import tempfile
import unittest

PY = pathlib.Path(__file__).resolve().parents[1] / "py"
sys.path.append(str(PY))
import close_marker as C  # noqa: E402
import lead_nudge  # noqa: E402
import rel_start  # noqa: E402
import work_audit as W  # noqa: E402


class CloseMarker(unittest.TestCase):
    def test_wancheng(self):
        """2026-12-20 USAGE-v0.9.0-rc.1-platform：**完成：** 18:37 未被認作結案，一直 STALE。"""
        for ln in ("**完成：** 18:37", "**完成:** ok", "**完成（platform）：** 18:51", "**完成**：PR #525", "  **完成：2026-12-10**"):
            self.assertTrue(C.CLOSE_RE.match(ln), ln)
            self.assertTrue(C.BASE_RE.match(ln), ln)
        for ln in ("**完成度：** 60%", "**完成標準：** 合入", "**完成證據：** x", "**完成狀況：**", "**完成後：** 寫路徑",
                   "> **完成：** 引用", "- 完成：18:37", "**完成", "**未完成：** x"):
            self.assertFalse(C.CLOSE_RE.match(ln), ln)
            self.assertFalse(C.BASE_RE.match(ln), ln)

    def test_sets(self):
        for ln in ("**Done：** x", "**結案：** x", "**作廢：** x", "**取消：** x", "**不需修：** x"):
            self.assertTrue(C.BASE_RE.match(ln) and C.CLOSE_RE.match(ln), ln)
        for ln in ("**規劃完成：** v0.9.0", "**裁決完成：** abc", "**釐清完成：** 重派", "**收尾完成：** 2026-12-21", "**收尾完成：2026-12-21 20:31:03**"):
            self.assertTrue(C.CLOSE_RE.match(ln), ln)
            self.assertFalse(C.BASE_RE.match(ln), "輪數上限單／blk_closed 不認程序標記：" + ln)

    def test_bullet_and_after_sentence(self):
        """2026-12-27：lead 寫在清單項目裡的結案不被認得，已結案的單每輪被判 STALE。"""
        for ln in ("- **Done：** D-293 結案", "  - **作廢：** x", "- 本單無 lead 待辦。**Done：** STALE 稽核確認完成"):
            self.assertTrue(C.BASE_RE.match(ln) and C.CLOSE_RE.match(ln), ln)
        for ln in ("- **完成：** 第 1 項", "- 已改。**完成：** 第 2 項", "> - **Done：** 引用", "> 前文。**Done：** 引用",
                   "- 完成後寫 **Done：** 摘要", "請寫 `**Done：**`"):
            self.assertFalse(C.BASE_RE.match(ln) or C.CLOSE_RE.match(ln), ln)

    def test_users_share_definition(self):
        self.assertIs(W.CLOSE_RE, C.CLOSE_RE)
        self.assertIs(rel_start.CLOSE_RE, C.CLOSE_RE)
        self.assertIs(lead_nudge.CLOSED_RE, C.BASE_RE)

    def test_reply_closed(self):
        hd = "/x/handoff/"
        self.assertTrue(W.reply_closed("# t\n## Reply\n- 已部署\n**完成：** 2026-12-20 18:37\n", hd, hd + "t.md"))
        self.assertFalse(W.reply_closed("# t\n## Reply\n**完成度：** 50%\n", hd, hd + "t.md"))
        self.assertFalse(W.reply_closed("# t\n**完成：** 在 Reply 之前\n## Reply\n進行中\n", hd, hd + "t.md"))

    def test_cli_and_blk_closed_line(self):
        """lib-roles.sh blk_closed 以 stdin 一行呼叫 `close_marker.py base`。"""
        run = lambda mode, s: subprocess.run([sys.executable, "-I", str(PY / "close_marker.py"), mode], input=s, text=True,
                                             capture_output=True, check=False).returncode
        self.assertEqual(run("base", "x\n**完成：** 18:37\n"), 0)
        self.assertEqual(run("base", "**完成度：** 50%\n"), 1)
        self.assertEqual(run("base", "**裁決完成：** abc\n"), 1)
        self.assertEqual(run("close", "**裁決完成：** abc\n"), 0)
        self.assertEqual(run("bogus", ""), 2)
        lib = (PY.parent / "lib-roles.sh").read_text(encoding="utf-8")
        # 2026-12-24 PUMP-perf 第二階段：先查 blocker_facts.py scan 的結果（BFM），沒有才走同一條管線；
        #   blocker_facts.py 的 M 欄以同一 BASE_RE 判定（tests/test_blocker_facts.py 比對此管線）
        self.assertIn('$(reply_section "$f" | python3 -I "$ROOT/scripts/py/close_marker.py" base && echo 1)}" = 1 ] && return 0', lib)
        self.assertIn("CM.BASE_RE.search", (PY / "blocker_facts.py").read_text(encoding="utf-8"))

    def test_blk_closed_shell(self):
        """實跑 bash：reply_section | close_marker.py base（同 blk_closed 該行）。"""
        root = PY.parents[1]
        with tempfile.TemporaryDirectory() as d:
            f = pathlib.Path(d) / "X-swe-1.md"
            for body, want in (("**完成：** 18:37\n", 0), ("**完成度：** 50%\n", 1)):
                f.write_text("# X\n## Reply\n" + body, encoding="utf-8")
                sh = ('reply_section() { awk \'/^## Reply/{buf=""; next} {buf=buf $0 "\\n"} END{printf "%s", buf}\' "$1"; }; '
                      'reply_section "$F" | python3 -I "$ROOT/scripts/py/close_marker.py" base')
                rc = subprocess.run(["bash", "-c", sh], env={"F": str(f), "ROOT": str(root), "PATH": "/usr/bin:/bin"},
                                    check=False).returncode
                self.assertEqual(rc, want, body)


if __name__ == "__main__":
    unittest.main()

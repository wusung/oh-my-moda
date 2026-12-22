"""scripts/py/ci_log_parse.py 的 unittest（2026-12-20 PR #505：gh 回整個 job log、步驟欄 UNKNOWN STEP → ci-result.sh 誤判「測試編譯失敗？」）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import contextlib
import io
import pathlib
import subprocess
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.append(str(HERE.parent / "py"))
import ci_log_parse as C  # noqa: E402

ST = "cargo test"
FIXES = [HERE / "fixtures" / f"ci-log-unknown-step-{r}.txt" for r in (50623227639, 50623906373)]   # PR #505 run、PR #522 的基準 run


def row(step, msg, ts="2026-12-20T12:13:07.9255020Z"):
    return f"build-test\t{step}\t{ts} {msg}"


def steps(text):
    return [line.split("\t", 2)[1] for line in text.split("\n") if line.count("\t") >= 2]


class Normalize(unittest.TestCase):
    def test_known_step_unchanged(self):
        """已有 cargo test 步驟欄（舊 gh 行為）→ 原樣輸出，UNKNOWN STEP 行也不動。"""
        t = "\n".join([row(ST, "ommd-ci: nextest"), row(C.UNKNOWN, "x"), row("Post", "y")])
        self.assertEqual(C.normalize(t, ST), t)

    def test_marker_scope_only(self):
        """只把 ommd-ci: nextest～end 段改成 cargo test；之前的 build 輸出與之後 grep 步驟重印的行不改。"""
        t = "\n".join([
            "\ufeff" + row(C.UNKNOWN, "Finished `dev` profile"),
            row(C.UNKNOWN, "ommd-ci: nextest"),
            row(C.UNKNOWN, "        FAIL [   0.043s] ( 720/1769) oh-my-moda-cli::d060_max_tokens a_cli_default_is_32000\r"),
            row(C.UNKNOWN, "ommd-ci: doctest"),
            row(C.UNKNOWN, "ommd-ci: end nextest=100 doctest=0"),
            row(C.UNKNOWN, "test a_cli_default_is_32000 ... FAILED"),
        ])
        self.assertEqual(steps(C.normalize(t, ST)), [C.UNKNOWN, ST, ST, ST, ST, C.UNKNOWN])

    def test_no_marker_relabels_all_unknown(self):
        """沒有標記（改版前 ci.yml）→ 所有 UNKNOWN STEP 行都當 cargo test；其他步驟名與非 log 行不動。"""
        t = "\n".join([row(C.UNKNOWN, "a"), row("Set up job", "b"), "garbage", row(C.UNKNOWN, "c")])
        out = C.normalize(t, ST)
        self.assertEqual(steps(out), [ST, "Set up job", ST])
        self.assertIn("\ngarbage\n", out)

    def test_real_fixtures(self):
        """真 log 節錄（PR run 50623227639、基準 run 50623906373）：標記段改為 cargo test，標記後的 grep 摘要步驟仍是 UNKNOWN STEP。"""
        for fix in FIXES:
            with self.subTest(fix=fix.name):
                r = subprocess.run([sys.executable, "-I", str(HERE.parent / "py" / "ci_log_parse.py"), ST],
                                   input=fix.read_bytes(), capture_output=True, check=True)
                out = r.stdout.decode()
                labeled = [line for line in out.split("\n") if line.startswith(f"build-test\t{ST}\t")]
                self.assertTrue(labeled[0].endswith(" ommd-ci: nextest"))
                self.assertTrue(labeled[-1].endswith(" ommd-ci: end nextest=100 doctest=0"))
                fails = [line for line in labeled if "        FAIL [" in line]
                self.assertEqual(len(fails), 10)   # 5 個執行中狀態行＋Summary 後 5 行；grep 步驟重印的 5 行不算
                self.assertEqual(len(out.split("\n")), len(fix.read_text().split("\n")))

    def test_from_api_raw_log(self):
        """jobs/<id>/logs API 的原始 log（無 job／步驟欄、首行 BOM）→ 補欄後只有標記段是 cargo test（2026-12-22 run 51045014782）。"""
        raw = "\n".join(["\ufeff2026-12-22T11:24:14.0524632Z Current runner version",
                         "2026-12-22T11:27:20.6355398Z \x1b[36;1mecho \"ommd-ci: nextest\"\x1b[0m",
                         "2026-12-22T11:27:20.6450969Z ommd-ci: nextest",
                         "2026-12-22T11:27:49.1650118Z         FAIL [   0.014s] ( 716/1488) oh-my-moda-cli::a b\tx",
                         "2026-12-22T11:28:00.0000000Z ommd-ci: end nextest=100 doctest=0",
                         "2026-12-22T11:28:01.0000000Z after", ""])
        out = C.normalize(C.from_api(raw), ST)
        self.assertEqual(steps(out), [C.UNKNOWN, C.UNKNOWN, ST, ST, ST, C.UNKNOWN])
        self.assertTrue(out.endswith("\n"))
        self.assertIn("a b\tx", out)   # 訊息內的 tab 原樣保留在第 3 欄

    def test_fetch_falls_back_to_api(self):
        """run view 失敗（run 還在跑）→ 改讀 jobs API；兩者都失敗 → 原因含兩邊 stderr。"""
        calls = []

        def fake(results):
            def gh(args):
                calls.append(args)
                return results.pop(0)
            return gh

        orig = C.gh
        try:
            C.gh = fake([(1, "", "run 1 is still in progress; logs will be available when it is complete"),
                         (0, "2026-12-22T11:27:20.6450969Z ommd-ci: nextest\n", "")])
            text, why = C.fetch("me/repo", "157", ST)
            self.assertIsNone(why)
            self.assertEqual(steps(text), [ST])
            self.assertEqual(calls[1], ["api", "--allow-escape-sequences", "repos/me/repo/actions/jobs/157/logs"])
            C.gh = fake([(1, "", "still in progress"), (1, "", "HTTP 404")])
            text, why = C.fetch("me/repo", "157", ST)
            self.assertIsNone(text)
            self.assertIn("still in progress", why)
            self.assertIn("HTTP 404", why)
            C.gh = fake([(0, row(ST, "x"), "")])
            self.assertEqual(C.fetch("me/repo", "157", ST), (row(ST, "x"), None))   # run view 成功就不打 API
        finally:
            C.gh = orig

    def test_fetch_rejects_bad_input(self):
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(C.main(["p", "fetch", "bad repo", ST]), 2)

    def test_usage(self):
        with contextlib.redirect_stderr(io.StringIO()) as err:
            self.assertEqual(C.main(["ci_log_parse.py"]), 2)
        self.assertIn("用法", err.getvalue())


if __name__ == "__main__":
    unittest.main()

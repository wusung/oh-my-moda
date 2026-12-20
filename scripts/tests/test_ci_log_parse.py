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

    def test_usage(self):
        with contextlib.redirect_stderr(io.StringIO()) as err:
            self.assertEqual(C.main(["ci_log_parse.py"]), 2)
        self.assertIn("用法", err.getvalue())


if __name__ == "__main__":
    unittest.main()

"""deploy_contains 批次化（PUMP-perf／PROC-pump-120s 2026-12-24）的 unittest。

1. MemoCtx：同一程序內相同 git 查詢只跑一次，結果與 L.Ctx 相同。
2. 批次與逐 ID 呼叫的輸出逐行相同（pump.sh 規則 6 改為一次判定全部 ID）。
3. 批次退出碼＝逐 ID 退出碼（pump.sh 依行首對應：MISSING 1、SLOT 3、SLOT-QA 4、其餘 0，見 rule6 批次測試）。
git 用暫存 repo，fixture 同 test_deploy_contains.py。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_deploy_contains_batch.py'
"""
import importlib.util
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
PY = SCRIPTS / "py" / "deploy_contains.py"
sys.path.append(str(SCRIPTS / "py"))   # 不放在 sys.path 最前（test_pr_policy 禁止）
import pr_lib as L  # noqa: E402

_spec = importlib.util.spec_from_file_location("deploy_contains", PY)
DC = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(DC)


class Fixture(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name) / "repo"
        self.state = pathlib.Path(self.tmp.name) / "state"
        self.root.mkdir()
        self.state.mkdir()
        self.git("init", "-q", "-b", "main")
        self.write("README", "x\n")
        self.commit("init")

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *a):
        e = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t", "GIT_COMMITTER_NAME": "t",
             "GIT_COMMITTER_EMAIL": "t@t"}
        return subprocess.run(["git", "-C", str(self.root), *a], check=True, capture_output=True, text=True,
                              env=e).stdout.strip()

    def write(self, rel, text):
        p = self.root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        with open(p, "a", encoding="utf-8") as f:
            f.write(text)

    def commit(self, msg):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", msg)
        return self.git("rev-parse", "HEAD")

    def pr_merge(self, n, branch, rel="oh-my-moda/crates/a.rs"):
        self.git("checkout", "-q", "-b", branch)
        self.write(rel, f"{branch}\n")
        self.commit(f"{branch}: 改 {rel}")
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "--no-ff", "-m", f"Merge pull request #{n} from o/{branch}", branch)
        return self.git("rev-parse", "HEAD")

    def deploy(self, h):
        (self.state / "deployed.json").write_text(json.dumps({"hash": h[:9], "semver": ""}), encoding="utf-8")

    def cli(self, *ids):
        p = subprocess.run([sys.executable, "-I", str(PY), "--root", str(self.root), "--state", str(self.state),
                            "--any-slot", "--handoff", str(self.root / "handoff"), *ids],
                           capture_output=True, text=True, check=False)
        return p.returncode, p.stdout.strip().splitlines()


class MemoCtxTest(Fixture):
    def test_same_query_runs_once_and_matches_plain_ctx(self):
        self.pr_merge(1, "SA-1-swe-1")
        memo = DC.MemoCtx(str(self.root))
        plain = L.Ctx(str(self.root))
        args = ("log", "main", "--no-merges", "--format=%H %s", "--", "oh-my-moda/")
        first = memo.git(*args)
        self.assertEqual(memo.git(*args), first)
        self.assertEqual(len(memo.memo), 1)
        self.assertEqual(first, plain.git(*args))

    def test_input_is_not_memoized(self):
        memo = DC.MemoCtx(str(self.root))
        memo.git("rev-parse", "HEAD")
        self.assertEqual(memo.memo, {("rev-parse", "HEAD"): memo.memo[("rev-parse", "HEAD")]})
        self.assertEqual(memo.git("rev-parse", "HEAD", input="x")[0], 0)
        self.assertEqual(len(memo.memo), 1)


class BatchParityTest(Fixture):
    def setUp(self):
        super().setUp()
        self.pr_merge(1, "SA-1-swe-1")
        self.pr_merge(2, "SA-2-swe-1")
        self.deploy(self.git("rev-parse", "HEAD"))
        self.pr_merge(3, "SA-3-swe-1")                       # 部署後才合入 → MISSING
        self.write("handoff/x.md", "")                       # 讓 handoff 目錄存在
        self.write("docs/a.md", "doc\n")
        self.git("checkout", "-q", "-b", "SA-4-swe-1")
        self.write("docs/a.md", "doc2\n")
        self.commit("SA-4: 文件")                             # 只改 docs/ → EXEMPT
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "--no-ff", "-m", "Merge pull request #4 from o/SA-4-swe-1", "SA-4-swe-1")

    def test_batch_lines_equal_per_id_lines(self):
        ids = ["SA-1", "SA-2", "SA-3", "SA-4", "SA-9"]
        rc_batch, batch = self.cli(*ids)
        per = {}
        for i in ids:
            rc, out = self.cli(i)
            self.assertEqual(len(out), 1, i)
            per[i] = (rc, out[0])
        by_id = {ln.split()[1]: ln for ln in batch}
        self.assertEqual(sorted(by_id), sorted(ids))
        for i in ids:
            self.assertEqual(by_id[i], per[i][1], i)

    def test_batch_exit_is_worst_and_per_id_exit_matches(self):
        """批次 exit＝最嚴重者（MISSING 1）；逐 ID exit 與該行 kind 對應（pump.sh rule6 批次的映射）。"""
        rc_batch, _ = self.cli("SA-1", "SA-3")
        self.assertEqual(rc_batch, 1)
        self.assertEqual(self.cli("SA-1")[0], 0)
        self.assertEqual(self.cli("SA-3")[0], 1)
        self.assertEqual(self.cli("SA-4")[0], 0)

    def test_memo_does_not_change_check_results(self):
        """PR-794 review：同一組 ID，MemoCtx 版 main() 與改回一般 L.Ctx 的輸出逐行相同（判定不變的實證）。"""
        import contextlib, io
        argv = ["--root", str(self.root), "--state", str(self.state), "--any-slot",
                "--handoff", str(self.root / "handoff"), "SA-1", "SA-2", "SA-3", "SA-4"]

        def run():
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                try:
                    DC.main(argv)
                except SystemExit:
                    pass
            return buf.getvalue().splitlines()

        memo_out = run()
        orig = DC.MemoCtx
        DC.MemoCtx = L.Ctx   # 一般 Ctx：每次都重跑 git
        try:
            plain_out = run()
        finally:
            DC.MemoCtx = orig
        self.assertTrue(memo_out)
        self.assertEqual(memo_out, plain_out)


if __name__ == "__main__":
    unittest.main()

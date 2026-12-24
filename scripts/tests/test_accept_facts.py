"""scripts/py/accept_facts.py（推進器規則 6 批次查詢；PUMP-perf 2026-12-24）。

① backlog 狀態與 lib-roles.sh backlog_status（rg）逐 ID 相同：重複列、狀態在第 2／3 欄、Notes 含狀態字、ID 前綴相同、表外文字、缺列。
② 驗收欄＝acc_stale 逐 ID 判定（fresh／stale／none），只對 Done／Deployed 計算；快取檔寫在 --cache。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import accept_facts as AF  # noqa: E402

BACKLOG = """# Backlog
SA-1 | Done | 表外文字不算
| ID | Title | Status | Priority | Notes |
|----|-------|--------|----------|-------|
| SA-1 | 第一 | Done | High | |
| SA-1 | 重複列 | Redo | High | |
| SA-10 | 前綴相同 | In Progress | Low | Done |
|  SA-2  | Deployed | x | Medium | 狀態緊接 ID 欄不算 |
| SA-12 | t |  Deployed  | Medium | |
| SA-3 | t | Pending-Impact | Low | |
| SA-4 | t | u | Pending | 隔兩欄仍算 |
| SA-14 | t | u | v | Done | 隔三欄不算 |
| D-5 | t | Verified | P1 | |
| SA-6|t|Done|High| |
| SA-7 | t | Done（附註） | High | |
| SA-8 | t | In Progress | High | |
"""
IDS = ["SA-1", "SA-10", "SA-2", "SA-12", "SA-3", "SA-4", "SA-14", "D-5", "SA-6", "SA-7", "SA-8", "SA-99"]


class AcceptFacts(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = pathlib.Path(self.tmp.name)
        self.bl = self.dir / "backlog.md"
        self.bl.write_text(BACKLOG, encoding="utf-8")

    def tearDown(self):
        self.tmp.cleanup()

    def rg_status(self, i):
        prog = f'. "{SCRIPTS}/lib-roles.sh"; BACKLOG="$1"; backlog_status "$2"'
        return subprocess.run(["bash", "-c", prog, "x", str(self.bl), i], capture_output=True, text=True, check=False).stdout.strip()

    def test_status_matches_backlog_status(self):
        got = AF.statuses(BACKLOG, IDS)
        self.assertEqual(got, {i: self.rg_status(i) for i in IDS})
        self.assertEqual([got[i] for i in ("SA-1", "SA-2", "SA-12", "SA-4", "SA-14", "SA-7", "SA-99")],
                         ["Done", "", "Deployed", "Pending", "", "", ""])

    def test_cli_acceptance_column(self):
        root = self.dir / "repo"
        root.mkdir()
        e = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t", "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@t"}
        g = lambda *a: subprocess.run(["git", "-C", str(root), *a], check=True, capture_output=True, env=e)  # noqa: E731
        g("init", "-q", "-b", "main")
        (root / "oh-my-moda" / "docs" / "acceptance").mkdir(parents=True)
        (root / "oh-my-moda" / "docs" / "acceptance" / "SA-1.md").write_text("QA 實測：PASS\nACCEPTANCE PASS\n", encoding="utf-8")
        (root / "oh-my-moda" / "docs" / "acceptance" / "SA-6.md").write_text("## 重驗（待 qa）\n", encoding="utf-8")
        g("add", "-A")
        g("commit", "-q", "-m", "acc")
        cache = self.dir / "c.json"
        p = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "accept_facts.py"), "--root", str(root), "--backlog", str(self.bl),
                            "--cache", str(cache), *IDS, "bad id"], capture_output=True, text=True, check=True)
        rows = dict((ln.split("\t")[0], ln.split("\t")[1:]) for ln in p.stdout.splitlines())
        self.assertEqual(rows["SA-1"], ["Done", "fresh"])
        self.assertEqual(rows["SA-12"], ["Deployed", "none"])
        self.assertEqual(rows["SA-2"], ["", ""])
        self.assertEqual(rows["SA-6"], ["Done", "stale"])   # 佔位重驗段
        self.assertEqual(rows["SA-8"], ["In Progress", ""])
        self.assertNotIn("bad id", rows)
        self.assertTrue(cache.exists())


if __name__ == "__main__":
    unittest.main()

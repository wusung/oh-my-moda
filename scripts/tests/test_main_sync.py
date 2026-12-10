"""scripts/py/main_sync.py（推進器規則 0：本機 main 同步 origin/main，2026-12-10）。

拋棄式 bare origin＋主 tree clone＋另一個 clone（模擬 GitHub 端合入）。以 subprocess 實跑腳本、驗最後一行契約、工作樹與 handoff。
執行：python3 -I -B -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import fcntl
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
SCRIPT = SCRIPTS / "py" / "main_sync.py"
sys.path.append(str(SCRIPTS / "py"))
import pr_pump  # noqa: E402
import pr_lib as L  # noqa: E402

ENV = {"GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
       "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid"}
HANDOFF = "handoff/MAIN-SYNC-FAIL-coordinator.md"


class MainSync(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = pathlib.Path(self.tmp.name).resolve()
        self.env = {**os.environ, **ENV, "MAIN_SYNC_LOCK_WAIT": "2"}
        self.origin, self.root, self.gh = t / "origin.git", t / "repo", t / "gh"
        self.g("init", "-q", "--bare", "-b", "main", str(self.origin), cwd=t)
        self.g("clone", "-q", str(self.origin), str(self.gh), cwd=t)
        self.write(self.gh, "a.txt", "a\n")
        self.write(self.gh, "scripts/x.sh", "old\n")
        self.write(self.gh, ".gitignore", "docs/coordination/\n")
        self.commit(self.gh, "base")
        self.g("push", "-q", "origin", "main", cwd=self.gh)
        self.g("clone", "-q", str(self.origin), str(self.root), cwd=t)
        (self.root / "handoff").mkdir()

    def tearDown(self):
        self.tmp.cleanup()

    def g(self, *a, cwd=None):
        return subprocess.run(["git", *a], cwd=cwd or self.root, env=self.env, capture_output=True, text=True, check=True).stdout.strip()

    def write(self, base, rel, text):
        p = pathlib.Path(base) / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")

    def commit(self, base, msg):
        self.g("add", "-A", cwd=base)
        self.g("commit", "-qm", msg, cwd=base)
        return self.g("rev-parse", "HEAD", cwd=base)

    def gh_merge(self, rel="scripts/x.sh", text="new\n"):
        """GitHub 端合入（另一個 clone commit 後推 origin）。"""
        self.write(self.gh, rel, text)
        c = self.commit(self.gh, f"Merge pull request: {rel}")
        self.g("push", "-q", "origin", "main", cwd=self.gh)
        return c

    def run_sync(self, *extra):
        r = subprocess.run([sys.executable, "-I", "-B", str(SCRIPT), "--root", str(self.root), *extra],
                           env=self.env, capture_output=True, text=True, timeout=120)
        return r.returncode, r.stdout.strip().splitlines()[-1]

    def status(self):
        """git status（不含本腳本寫的交接單）。"""
        return "\n".join(x for x in self.g("status", "--porcelain", "-uall").splitlines() if not x.endswith(HANDOFF))

    def test_up_to_date(self):
        self.assertEqual(self.run_sync(), (0, "MAIN-SYNC OK up-to-date"))

    def test_ff(self):
        c = self.gh_merge()
        rc, last = self.run_sync()
        self.assertEqual((rc, last), (0, f"MAIN-SYNC OK ff {c[:12]}"))
        self.assertEqual(self.g("rev-parse", "main"), c)
        self.assertEqual((self.root / "scripts/x.sh").read_text(), "new\n")
        self.assertIn("[main-sync]", (self.root / "docs/coordination/patrol.log").read_text())

    def test_diverged_merge_with_unrelated_dirty_file(self):
        self.write(self.root, "handoff/H.md", "h\n")
        local = self.commit(self.root, "handoff: 自動提交 1 張交接單（pump 規則 11）")
        self.write(self.root, "a.txt", "dirty\n")          # 與合併無關的未提交改動（tracked）
        self.write(self.root, "untracked.md", "u\n")       # 未追蹤檔
        c = self.gh_merge()
        rc, last = self.run_sync()
        tip = self.g("rev-parse", "main")
        self.assertEqual((rc, last), (0, f"MAIN-SYNC OK merged {tip[:12]}"))
        self.assertEqual(self.g("rev-list", "--parents", "-n1", tip).split()[1:], [local, c])
        self.assertEqual(self.g("log", "-1", "--format=%s", tip), "Merge origin/main into main（本機 main 同步，main_sync.py）")
        self.assertEqual((self.root / "a.txt").read_text(), "dirty\n", "未提交改動保留")
        self.assertEqual((self.root / "untracked.md").read_text(), "u\n")
        self.assertEqual((self.root / "scripts/x.sh").read_text(), "new\n")
        self.assertEqual(self.run_sync(), (0, "MAIN-SYNC OK up-to-date"), "冪等")
        self.assertIn("ahead 2", self.g("status", "-sb").splitlines()[0], "不推送：本機領先 origin")

    def test_conflict_fail_tree_unchanged_handoff_once(self):
        self.write(self.root, "scripts/x.sh", "local\n")
        local = self.commit(self.root, "local edit")
        self.write(self.root, "a.txt", "dirty\n")
        c = self.gh_merge()
        before = self.status()
        rc, last = self.run_sync()
        self.assertEqual(rc, 1)
        self.assertTrue(last.startswith("MAIN-SYNC FAIL ") and "衝突" in last, last)
        self.assertEqual(self.g("rev-parse", "main"), local)
        self.assertEqual(self.status(), before, "工作樹與 index 不動")
        self.assertFalse((self.root / ".git/MERGE_HEAD").exists())
        h = self.root / HANDOFF
        body = h.read_text()
        self.assertIn(c, body)
        self.assertIn("## Reply", body)
        h.write_text(body + "coordinator 回覆\n")
        self.assertEqual(self.run_sync()[0], 1)
        self.assertIn("coordinator 回覆", h.read_text(), "同一個 origin/main sha 不重寫")
        c2 = self.gh_merge("b.txt", "b\n")                 # origin/main 前進仍衝突 → 重寫
        self.assertEqual(self.run_sync()[0], 1)
        self.assertIn(c2, h.read_text())
        self.assertNotIn("coordinator 回覆", h.read_text())

    def test_dirty_overlap_fail_tree_unchanged(self):
        self.write(self.root, "handoff/H.md", "h\n")
        self.commit(self.root, "handoff")
        self.write(self.root, "scripts/x.sh", "agent wip\n")   # 未提交改動與 origin 改到同一檔
        self.gh_merge()
        before = self.status()
        rc, last = self.run_sync()
        self.assertEqual(rc, 1)
        self.assertIn("未提交改動擋住", last)
        self.assertEqual((self.root / "scripts/x.sh").read_text(), "agent wip\n")
        self.assertEqual(self.status(), before)
        self.assertTrue((self.root / HANDOFF).exists())

    def test_not_on_main(self):
        base = self.g("rev-parse", "main")
        self.gh_merge()
        self.g("checkout", "-q", "-b", "other")
        rc, last = self.run_sync()
        self.assertEqual(rc, 1)
        self.assertIn("不在 main", last)
        self.assertEqual([self.g("rev-parse", "main"), self.g("rev-parse", "origin/main")], [base, base], "沒有 fetch、沒有動 main")
        self.assertTrue((self.root / HANDOFF).exists())

    def test_lock_busy_is_error_and_throttle(self):
        self.gh_merge()
        coord = self.root / "docs/coordination"
        coord.mkdir(parents=True, exist_ok=True)
        with open(coord / ".pr-land.lock", "w") as f:
            fcntl.flock(f, fcntl.LOCK_EX)
            t = time.time()
            rc, last = self.run_sync()
            self.assertEqual(rc, 4)
            self.assertTrue(last.startswith("MAIN-SYNC ERROR 另一個"), last)
            self.assertGreaterEqual(time.time() - t, 1.5, "等鎖 MAIN_SYNC_LOCK_WAIT 秒")
        self.assertFalse((self.root / HANDOFF).exists(), "暫時性錯誤不寫交接單")
        self.assertEqual(self.run_sync("--every", "3600"), (0, "MAIN-SYNC SKIP throttled"))
        self.assertEqual(self.run_sync("--every", "0")[0], 0)

    def test_main_direct_ignores_sync_commit(self):
        """規則 7b ④：同步 commit 的第二親代來自 origin/main → 不算非經 PR 的程式碼變動。"""
        since = int(time.time()) - 5
        self.write(self.root, "handoff/H.md", "h\n")
        self.commit(self.root, "handoff")
        self.gh_merge("oh-my-moda/crates/x/src/lib.rs", "fn x() {}\n")
        self.assertEqual(self.run_sync()[0], 0)
        self.assertEqual(pr_pump.main_direct(L.Ctx(self.root), since), "")
        self.write(self.root, "oh-my-moda/crates/x/src/d.rs", "\n")
        d = self.commit(self.root, "direct")
        self.assertIn(d[:7], pr_pump.main_direct(L.Ctx(self.root), since))


if __name__ == "__main__":
    unittest.main()

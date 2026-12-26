"""scripts/py/wt_sweommd.py（wt-cleanup.sh 的 SWEOMMD 類別，lead 2026-12-20）的 unittest。
拋棄式 git repo＋worktree（tempfile）；herdr／gh／行程 cwd 以 mock 取代 collect_facts，不碰真 repo 的 worktree。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import contextlib
import io
import os
import pathlib
import subprocess
import sys
import tarfile
import tempfile
import time
import unittest
from unittest import mock

sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "py"))
import wt_sweommd as S  # noqa: E402
import proc_guard as PG  # noqa: E402
sys.path.append(str(pathlib.Path(__file__).resolve().parent))
import fake_proc as FP  # noqa: E402

DAY = 86400


class WtSweOmmd(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        t = pathlib.Path(self.td.name).resolve()
        self.root, self.wtd = t / "repo", t / "repo-wt"
        self.root.mkdir()
        self.wtd.mkdir()
        home = t / "home"
        home.mkdir()
        (home / ".gitconfig").write_text("[user]\n\tname = t\n\temail = t@example.invalid\n[init]\n\tdefaultBranch = main\n")
        self.env = mock.patch.dict(os.environ, {"HOME": str(home), "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": str(home / ".gitconfig")})
        self.env.start()
        self.genv = mock.patch.object(S, "GIT_ENV", {**os.environ, "GIT_OPTIONAL_LOCKS": "0"})
        self.genv.start()
        self.now = int(time.time())
        self.g(self.root, "init", "-q", ".")
        (self.root / ".gitignore").write_text("target\nhandoff/backup/\n")
        (self.root / "a.txt").write_text("base\n")
        self.g(self.root, "add", "-A")
        self.g(self.root, "commit", "-qm", "base", when=self.now - 10 * DAY)

    def tearDown(self):
        self.genv.stop()
        self.env.stop()
        self.td.cleanup()

    def g(self, cwd, *a, when=None):
        env = dict(os.environ)
        if when is not None:
            env.update(GIT_COMMITTER_DATE=f"{when} +0000", GIT_AUTHOR_DATE=f"{when} +0000")
        subprocess.run(["git", "-C", str(cwd), *a], check=True, capture_output=True, env=env)

    def mk(self, name, age_days, branch=None, commit=False, untracked=False, staged=False):
        w, when = self.wtd / name, self.now - int(age_days * DAY)
        self.g(self.root, "worktree", "add", "-q", "-b", branch or name, str(w), "main", when=when)
        if commit:
            (w / f"{name}.txt").write_text(name)
            self.g(w, "add", "-A")
            self.g(w, "commit", "-qm", f"{name} change", when=when)
        (w / "target").mkdir()
        (w / "target" / "blob").write_bytes(b"\0" * 1024)
        if untracked:
            (w / "new.txt").write_text("untracked content\n")
        if staged:
            (w / "a.txt").write_text("staged\n")
            self.g(w, "add", "a.txt")
        for d, _, fs in os.walk(w):
            for f in fs:
                if "/.git" not in d and f != ".git":
                    os.utime(os.path.join(d, f), (when, when))
        return w

    def facts(self, **kw):
        return S.Facts(**kw)

    def test_unreadable_ommd_exempts_only_its_worktree(self):
        """D-187：讀不到 cwd／exe 的同使用者 ommd（證據＝其 worktree 內路徑）→ 該 swe-ommd worktree EXEMPT（列 pid），其他照常。"""
        held, other = "/nonexistent/wt/A-1-swe-ommd", "/nonexistent/wt/B-2-swe-ommd"
        f = self.facts(unk=[PG.Unknown(301, "ommd", "", [held + "/oh-my-moda"], ommd=True)])
        ex = S.exempt_reason(pathlib.Path(held), "A-1-swe-ommd", f)
        self.assertEqual(ex[0], "EXEMPT")
        self.assertIn("301", ex[1])
        self.assertIsNone(S.exempt_reason(pathlib.Path(other), "B-2-swe-ommd", f))

    def test_collect_facts_reads_unreadable_ommd_from_proc_root(self):
        """collect_facts 經 WT_SWEOMMD_PROC 掃假 /proc：讀不到 cwd／exe 的 ommd 進 Facts.unk（herdr／gh 失敗不影響）。"""
        proc = pathlib.Path(self.root).parent / "fproc"
        FP.add(proc, 302, cmdline=("ommd",))
        with mock.patch.dict(os.environ, {"WT_SWEOMMD_PROC": str(proc)}), mock.patch.object(S, "run") as r:
            r.return_value = subprocess.CompletedProcess([], 1, "", "")
            f = S.collect_facts(pathlib.Path(self.root))
        self.assertEqual([u.pid for u in f.unk], [302])
        self.assertTrue(f.unk[0].covers("/anywhere"), "無證據的 ommd 涵蓋全部（不確定就不刪）")

    def test_collect_facts_uses_the_registry(self):
        """PR-834 review：cwd／exe／environ 都讀不到 → 依登記判斷；登記格式錯誤 → 涵蓋全部。"""
        t = pathlib.Path(self.root).parent
        FP.add(t / "fproc", 303, cmdline=("/home/u/.cargo/bin/ommd",), unreadable=("cwd", "exe", "environ"), start=77)
        reg = FP.register(t / "home", 303, 77, self.wtd / "A-1-swe-ommd")
        with mock.patch.dict(os.environ, {"WT_SWEOMMD_PROC": str(t / "fproc")}), mock.patch.object(S, "run") as r:
            r.return_value = subprocess.CompletedProcess([], 1, "", "")
            f = S.collect_facts(pathlib.Path(self.root))
            (reg / "303").write_text("broken\n")
            broken = S.collect_facts(pathlib.Path(self.root))
        self.assertEqual(S.exempt_reason(self.wtd / "A-1-swe-ommd", "A-1-swe-ommd", f)[0], "EXEMPT")
        self.assertIsNone(S.exempt_reason(self.wtd / "B-2-swe-ommd", "B-2-swe-ommd", f))
        self.assertEqual(S.exempt_reason(self.wtd / "B-2-swe-ommd", "B-2-swe-ommd", broken)[0], "EXEMPT")

    def run_main(self, *extra, facts=None, side=None):
        out = io.StringIO()
        fx = mock.patch.object(S, "collect_facts", side_effect=side or (lambda root: facts or self.facts()))
        with fx, contextlib.redirect_stdout(out):
            rc = S.main(["--root", str(self.root), "--wtd", str(self.wtd), "--now", str(self.now), *extra])
        return rc, out.getvalue()

    def act(self, out, name):
        for ln in out.splitlines():
            if ln.startswith(f"SWEOMMD {self.wtd / name} "):
                return ln.split(" ")[4]
        return None

    def scenario(self):
        tab = self.mk("A-1-swe-ommd", 9)
        pane = self.mk("A-2-swe-ommd", 9)
        self.mk("A-3-swe-ommd", 9)                                  # 分支有開著的 PR
        self.mk("A-4-swe-ommd", 1)                                  # 最近第 1
        self.mk("A-5-swe-ommd", 2, untracked=True)                  # 最近第 2（有改動也保留）
        self.mk("A-6-swe-ommd", 5)                                  # 乾淨 → REMOVE
        self.mk("A-7-swe-ommd", 6, untracked=True, staged=True)     # 有改動 → BACKUP
        self.mk("A-8-swe-ommd", 7, commit=True)                     # 領先 main → BACKUP
        self.mk("other", 9)                                         # 非 swe-ommd：不歸本類
        gone = self.mk("A-9-swe-ommd", 9)
        subprocess.run(["rm", "-rf", str(gone)], check=True)        # prunable：交 wt-cleanup.sh ORPHAN
        return self.facts(cwds={str(tab / "sub"), str(pane)}, tab_cwds={str(tab / "sub")}, open_prs={"A-3-swe-ommd"})

    def test_dry_run_classifies_and_changes_nothing(self):
        f = self.scenario()
        before = subprocess.run(["git", "-C", str(self.root), "worktree", "list"], capture_output=True, text=True).stdout
        rc, out = self.run_main(facts=f)
        self.assertEqual(rc, 0)
        want = {"A-1-swe-ommd": "KEEP", "A-2-swe-ommd": "EXEMPT", "A-3-swe-ommd": "EXEMPT", "A-4-swe-ommd": "KEEP",
                "A-5-swe-ommd": "KEEP", "A-6-swe-ommd": "REMOVE", "A-7-swe-ommd": "BACKUP", "A-8-swe-ommd": "BACKUP"}
        self.assertEqual({n: self.act(out, n) for n in want}, want)
        self.assertIsNone(self.act(out, "other"))
        self.assertIsNone(self.act(out, "A-9-swe-ommd"))
        self.assertIn("swe-ommd tab", out)
        self.assertRegex(out.splitlines()[-1], r"^SWEOMMD-TOTAL keep=3 exempt=2 backup=2 remove=1 skip=0 freed=[0-9.]+GB$")
        after = subprocess.run(["git", "-C", str(self.root), "worktree", "list"], capture_output=True, text=True).stdout
        self.assertEqual(before, after)
        self.assertFalse((self.root / "handoff" / "backup").exists())

    def test_apply_backs_up_then_removes(self):
        f = self.scenario()
        rc, out = self.run_main("--apply", facts=f)
        self.assertEqual(rc, 0, out)
        self.assertEqual(out.splitlines()[-1], "SWEOMMD-DONE removed=3 backup=2 skipped=0")
        for n in ("A-6-swe-ommd", "A-7-swe-ommd", "A-8-swe-ommd"):
            self.assertFalse((self.wtd / n).exists(), n)
            r = subprocess.run(["git", "-C", str(self.root), "rev-parse", "-q", "--verify", f"refs/heads/{n}"], capture_output=True)
            self.assertNotEqual(r.returncode, 0, f"分支 {n} 應已刪")
        for n in ("A-1-swe-ommd", "A-2-swe-ommd", "A-3-swe-ommd", "A-4-swe-ommd", "A-5-swe-ommd", "other"):
            self.assertTrue((self.wtd / n / "target").is_dir(), n)
        bk = self.root / "handoff" / "backup" / "swe-ommd"
        self.assertFalse((bk / "A-6-swe-ommd").exists(), "乾淨的不備份")
        b7 = bk / "A-7-swe-ommd"
        self.assertIn("staged", (b7 / "diff-cached.patch").read_text())
        self.assertEqual((b7 / "untracked.txt").read_text(), "new.txt\n")
        with tarfile.open(b7 / "untracked.tar") as tf:
            self.assertEqual(tf.extractfile("new.txt").read(), b"untracked content\n")
        self.assertTrue((b7 / "diff.patch").exists() and (b7 / "meta.txt").exists())
        patches = list((bk / "A-8-swe-ommd" / "format-patch").glob("*.patch"))
        self.assertEqual(len(patches), 1)
        self.assertIn("A-8-swe-ommd change", patches[0].read_text())
        self.assertIn("DO worktree remove --force", out)

    def test_apply_refuses_when_facts_fail(self):
        self.scenario()
        rc, out = self.run_main("--apply", facts=self.facts(err="herdr pane／tab list 失敗"))
        self.assertEqual(rc, 1)
        self.assertTrue(out.splitlines()[-1].startswith("SWEOMMD FAIL "))
        self.assertTrue((self.wtd / "A-6-swe-ommd").exists())

    def test_apply_recheck_in_use_skips(self):
        f = self.scenario()
        late = self.facts(cwds=f.cwds | {str(self.wtd / "A-6-swe-ommd")}, tab_cwds=f.tab_cwds, open_prs=f.open_prs)
        calls = iter([f] + [late] * 10)
        rc, out = self.run_main("--apply", side=lambda root: next(calls))
        self.assertEqual(rc, 1)
        self.assertIn(f"SKIP {self.wtd / 'A-6-swe-ommd'} 執行前重查變成 EXEMPT", out)
        self.assertTrue((self.wtd / "A-6-swe-ommd").exists())
        self.assertEqual(out.splitlines()[-1], "SWEOMMD-DONE removed=2 backup=2 skipped=1")

    def test_backup_failure_keeps_worktree(self):
        self.mk("B-1-swe-ommd", 1)
        self.mk("B-2-swe-ommd", 1)
        self.mk("B-3-swe-ommd", 5, untracked=True)
        with mock.patch.object(S, "UNTRACKED_MAX", 1):
            rc, out = self.run_main("--apply")
        self.assertEqual(rc, 1)
        self.assertIn("備份失敗", out)
        self.assertTrue((self.wtd / "B-3-swe-ommd" / "new.txt").exists())

    def test_non_sweommd_branch_kept_and_backup_dir_not_overwritten(self):
        self.mk("C-1-swe-ommd", 1)
        self.mk("C-2-swe-ommd", 1)
        self.mk("C-3-swe-ommd", 5, branch="SA-1-swe-1", commit=True)
        old = self.root / "handoff" / "backup" / "swe-ommd" / "C-3-swe-ommd"
        old.mkdir(parents=True)
        (old / "keep.txt").write_text("previous")
        rc, out = self.run_main("--apply")
        self.assertEqual(rc, 0, out)
        self.assertIn("WARN 分支 SA-1-swe-1 不是 *-swe-ommd，保留不刪", out)
        self.assertEqual(subprocess.run(["git", "-C", str(self.root), "rev-parse", "-q", "--verify", "refs/heads/SA-1-swe-1"], capture_output=True).returncode, 0)
        self.assertEqual((old / "keep.txt").read_text(), "previous")
        self.assertTrue((old.parent / f"C-3-swe-ommd.{self.now}" / "format-patch").is_dir())


if __name__ == "__main__":
    unittest.main()

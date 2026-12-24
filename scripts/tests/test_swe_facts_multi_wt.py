"""swe_facts.py／lib-roles.sh swe_wt：同 Task ID 多個 worktree 時選 swe 實際在用的那個（2026-12-20 SWEFACTS-stale-worktree）。
實例：swe-20261955 派工單指定 SA-104-swe-20261947，卻被報作廢舊分支 SA-104-swe-20261622（git worktree list 先出現）；
swe-20261967（SA-096-redo-swe-20261848 vs SA-096-swe-20261949）、swe-20261968（sa-210-fixed-bar vs SA-210-swe-20261952）同因。
順序：pane cwd（屬本任務或即派工單指定者）＞ 派工單分支／Worktree 欄 ＞ 名稱規則。拋棄式 git repo；不碰 herdr、gh。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
REAL = "/home/ubuntu/Workspace/oh-my-moda"
sys.path.append(str(SCRIPTS / "py"))
import pr_lib as L  # noqa: E402
import swe_facts  # noqa: E402

ENV = {"GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
       "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid"}


class MultiWorktree(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name).resolve() / "oh-my-moda"
        self.root.mkdir()
        self._env = {k: os.environ.get(k) for k in ENV}
        os.environ.update(ENV)
        L._CACHE.clear()
        self.git("init", "-q", "-b", "main")
        (self.root / "f").write_text("x\n")
        self.git("add", "f")
        self.git("commit", "-qm", "base")
        self.ctx = L.Ctx(self.root)
        self.ctx.handoff.mkdir()

    def tearDown(self):
        for k, v in self._env.items():
            if v is None:
                os.environ.pop(k, None)
            else:
                os.environ[k] = v
        L._CACHE.clear()
        self.tmp.cleanup()

    def git(self, *a, cwd=None):
        return subprocess.run(["git", "-C", str(cwd or self.root), *a], capture_output=True, text=True, check=True).stdout.strip()

    def wt(self, name, branch, commits):
        w = pathlib.Path(f"{self.root}-wt") / name
        self.git("worktree", "add", "-q", "-b", branch, str(w), "main")
        (w / "oh-my-moda").mkdir()
        for i in range(commits):
            (w / "oh-my-moda" / f"{name}-{i}.rs").write_text(f"{i}\n")
            self.git("add", "-A", cwd=w)
            self.git("commit", "-qm", f"{name}: {i}", cwd=w)
        return str(w)

    def pair(self, tid, old_name, old_branch, new_name):
        """舊（作廢）worktree 先建、名稱排在前；新 worktree 是派工單指定、swe 正在用的。"""
        old = self.wt(old_name, old_branch, 3)
        new = self.wt(new_name, new_name, 0)   # 尚無 commit → dev，訊息帶 worktree 與分支
        paths = [w for w, _ in L.worktree_list(self.ctx)]
        self.assertLess(paths.index(old), paths.index(new), "前提：舊 worktree 在 git worktree list 先出現（重現原 bug）")
        return old, new

    def ticket(self, name, body):
        p = self.ctx.handoff / name
        p.write_text(body)
        return p

    def dirty(self, w):
        (pathlib.Path(w) / "oh-my-moda" / "wip.rs").write_text("wip\n")
        self.git("add", "oh-my-moda/wip.rs", cwd=w)   # -uno 只看已追蹤檔

    # --- 實例 1：SA-104（派工單「**分支／worktree（沿用，不另開）：** 分支 ／ 路徑」） ---
    def sa104(self):
        old, new = self.pair("SA-104", "SA-104-swe-1622", "SA-104-swe-1622", "SA-104-swe-1947")
        self.ticket("SA-104-swe-1955.md", f"**Task ID:** SA-104（PR 檢查沒過，修正）\n**From:** lead\n"
                    f"**分支／worktree（沿用，不另開）：** SA-104-swe-1947 ／ {new}\n\n## Reply\n")
        return old, new

    def test_sa104_ticket_field_without_cwd(self):
        old, new = self.sa104()
        st, tid, msg = swe_facts.facts(self.ctx, "swe-1955")
        self.assertEqual((st, tid), ("dev", "SA-104"))
        self.assertIn(f"{new}（分支 SA-104-swe-1947）", msg)
        self.assertNotIn("1622", msg, "不得指向作廢舊分支")
        self.dirty(new)
        st, _, msg = swe_facts.facts(self.ctx, "swe-1955")
        self.assertEqual(st, "dev")
        self.assertIn(f"{new} 有 1 個未 commit", msg)

    def test_sa104_with_cwd(self):
        old, new = self.sa104()
        st, tid, msg = swe_facts.facts(self.ctx, "swe-1955", ("", f"{new}/oh-my-moda"))
        self.assertEqual((st, tid), ("dev", "SA-104"))
        self.assertIn(new, msg)
        self.assertNotIn("1622", msg)

    def test_sa104_open_pr_is_wait_not_old_branch_handoff(self):
        """PR 紀錄屬新分支且 head 一致、比派工單舊（修正單在 PR 之後才寫）→ wait；原 bug 報「SA-104-swe-1622 已有 3 個 commit 還沒開 task PR」。"""
        old, new = self.sa104()
        rec = self.ticket("SA-104-merge-platform.md", f"**Task ID:** SA-104\n**PR:** #481 u\n**分支：** SA-104-swe-1947\n**Worktree:** {new}\n"
                          f"**Head：** {self.git('rev-parse', 'HEAD', cwd=new)}\n")
        past = time.time() - 600
        os.utime(rec, (past, past))
        for cwds in ((), (f"{new}/oh-my-moda",)):
            st, tid, msg = swe_facts.facts(self.ctx, "swe-1955", cwds)
            self.assertEqual((st, tid), ("wait", "SA-104"), msg)
            self.assertNotIn("1622", msg)

    # --- 實例 2：SA-096（**Worktree:** 欄） ---
    def test_sa096_worktree_field_and_cwd(self):
        old, new = self.pair("SA-096", "SA-096-redo-swe-1848", "SA-096-redo-swe-1848", "SA-096-swe-1949")
        self.ticket("SA-096-swe-1967.md", f"**Task ID:** SA-096\n**Worktree:** {new}/oh-my-moda\n")
        for cwds in ((), (new,)):
            st, tid, msg = swe_facts.facts(self.ctx, "swe-1967", cwds)
            self.assertEqual((st, tid), ("dev", "SA-096"))
            self.assertIn("分支 SA-096-swe-1949", msg)
            self.assertNotIn("redo", msg)

    # --- 實例 3：SA-210（舊分支名與目錄名不同；派工單只在內文寫「（分支 X」） ---
    def test_sa210_paren_branch_and_cwd(self):
        old, new = self.pair("SA-210", "SA-210-fixed-bar-sa", "sa-210-fixed-bar", "SA-210-swe-1952")
        self.ticket("SA-210-swe-1968.md", "**Task ID:** SA-210\n\n1. 修正 PR 檢查（分支 SA-210-swe-1952，沿用）\n")
        for cwds in ((), (f"{new}/oh-my-moda",)):
            st, tid, msg = swe_facts.facts(self.ctx, "swe-1968", cwds)
            self.assertEqual((st, tid), ("dev", "SA-210"))
            self.assertIn("分支 SA-210-swe-1952", msg)
            self.assertNotIn("fixed-bar", msg)

    def test_cwd_beats_ticket_and_name_rules(self):
        """派工單沒寫分支欄：沒有 cwd → 名稱規則（舊）；有 cwd 在同任務的新 worktree → cwd 勝。派工單寫了別的 worktree，cwd 仍勝。"""
        old, new = self.pair("SA-104", "SA-104-swe-1622", "SA-104-swe-1622", "SA-104-swe-1947")
        h = self.ticket("SA-104-swe-1955.md", "**Task ID:** SA-104\n")
        self.assertIn("1622", swe_facts.facts(self.ctx, "swe-1955")[2], "無派工單欄、無 cwd → 既有名稱規則")
        self.assertIn(new, swe_facts.facts(self.ctx, "swe-1955", (f"{new}/oh-my-moda",))[2])
        h.write_text(f"**Task ID:** SA-104\n**Worktree:** {old}\n")
        self.assertIn(new, swe_facts.facts(self.ctx, "swe-1955", (new,))[2])

    def test_cwd_in_other_task_ignored(self):
        """cwd 落在別的任務 worktree（swe 只是去看別人的分支）→ 不採用，仍依派工單欄位。"""
        old, new = self.sa104()
        other = self.wt("SA-777-swe-1", "SA-777-swe-1", 1)
        msg = swe_facts.facts(self.ctx, "swe-1955", (other,))[2]
        self.assertIn(new, msg)
        self.assertNotIn("SA-777", msg)

    def test_cli_wt_mode(self):
        old, new = self.sa104()
        run = lambda lbl: subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "swe_facts.py"), "--root", str(self.root), "--wt", lbl],
                                         capture_output=True, text=True, check=True).stdout.strip()
        self.assertEqual(run("swe-1955"), new)
        self.assertEqual(run("swe-none"), "")

    def test_bash_swe_wt(self):
        """lib-roles.sh swe_wt 一行呼叫 swe_facts.py --wt：派工單指定者優先；沒有派工單 → 既有規則。"""
        old, new = self.sa104()
        (self.root / "scripts" / "py").mkdir(parents=True)
        for s in ("lib-roles.sh", "lib-batch.sh", "py/swe_facts.py", "py/pr_lib.py", "py/review_state.py", "py/blocker_backport.py", "py/task_ids.py"):
            (self.root / "scripts" / s).write_text((SCRIPTS / s).read_text().replace(REAL, str(self.root)))
        sh = f'source "{self.root}/scripts/lib-roles.sh" >/dev/null 2>&1; swe_wt swe-1955 SA-104; swe_wt swe-none SA-104'
        out = subprocess.run(["bash", "-c", sh], capture_output=True, text=True).stdout.split("\n")
        self.assertEqual(out[:2], [new, old])


if __name__ == "__main__":
    unittest.main()

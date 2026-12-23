import os
import shutil
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "..", "py", "rc_same_tree.py")
ENV = dict(os.environ, GIT_CONFIG_GLOBAL="/dev/null", GIT_CONFIG_NOSYSTEM="1")


def git(root, *args):
    return subprocess.run(["git", "-C", root, *args], check=True, capture_output=True, text=True, env=ENV).stdout.strip()


def run(args, stdin=""):
    return subprocess.run(["python3", "-I", SCRIPT, *args], input=stdin, capture_output=True, text=True, env=ENV)


class T(unittest.TestCase):
    """RELEASE-empty-rc：套用後 tree 與基底 rc 相同 → 不出 rc，合併記為已含在基底 rc。"""

    def setUp(self):
        self.d = tempfile.mkdtemp(prefix="rcsame-")
        r = self.root = os.path.join(self.d, "repo")
        subprocess.run(["git", "init", "-q", "-b", "main", r], check=True, env=ENV)
        git(r, "config", "user.name", "t")
        git(r, "config", "user.email", "t@example.invalid")
        with open(os.path.join(r, "a.rs"), "w") as f:
            f.write("A\n")
        git(r, "add", "-A")
        git(r, "commit", "-q", "-m", "rc base")
        self.base = git(r, "rev-parse", "HEAD")
        git(r, "branch", "rel")
        self.wt = os.path.join(self.d, "wt")
        git(r, "worktree", "add", "-q", self.wt, "rel")
        self.mani = os.path.join(self.d, "mani")
        os.makedirs(self.mani)
        with open(os.path.join(self.mani, "v0.8.0-rc.17.txt"), "w") as f:
            f.write(f"m000old {self.base}\n")
        self.ledger = os.path.join(self.d, "ledger")

    def tearDown(self):
        shutil.rmtree(self.d, ignore_errors=True)

    def absorb(self, stdin):
        return run(["absorb", "--wt", self.wt, "--base", self.base, "--tag", "v0.8.0-rc.17",
                    "--mani", self.mani, "--ledger", self.ledger], stdin)

    def manifest(self):
        with open(os.path.join(self.mani, "v0.8.0-rc.17.txt")) as f:
            return dict(ln.split() for ln in f if ln.strip())

    def test_identical_tree_absorbs_picks(self):
        git(self.wt, "commit", "-q", "--allow-empty", "-m", "cherry-pick (empty)")
        pick = git(self.wt, "rev-parse", "HEAD")
        p = self.absorb(f"m m000old {self.base}\nm m617aaaa {pick}\np merge m617aaaa RELEASE-v0.8.0\n")
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertIn("內容相同，不出 rc", p.stdout)
        self.assertIn("m617aaa", p.stdout)
        m = self.manifest()
        self.assertEqual(m["m617aaaa"], "same-tree:" + self.base)   # 找不到帶入它的 commit → 標記，不記基底 rc commit（PR #645 review）
        self.assertEqual(m["m000old"], self.base)
        self.assertIn("承載不明", p.stdout)
        self.assertFalse(os.path.exists(self.ledger))

    def test_different_tree_releases(self):
        with open(os.path.join(self.wt, "b.rs"), "w") as f:
            f.write("B\n")
        git(self.wt, "add", "-A")
        git(self.wt, "commit", "-q", "-m", "real change")
        before = self.manifest()
        p = self.absorb(f"m m617aaaa {git(self.wt, 'rev-parse', 'HEAD')}\np merge m617aaaa X\n")
        self.assertEqual(p.returncode, 1)
        self.assertEqual(p.stdout, "")
        self.assertEqual(self.manifest(), before)

    def test_mixed_empty_and_real_releases(self):
        git(self.wt, "commit", "-q", "--allow-empty", "-m", "empty pick")
        with open(os.path.join(self.wt, "b.rs"), "w") as f:
            f.write("B\n")
        git(self.wt, "add", "-A")
        git(self.wt, "commit", "-q", "-m", "real pick")
        p = self.absorb("p merge x X\np merge y Y\n")
        self.assertEqual(p.returncode, 1)

    def test_head_equals_base_not_absorbed(self):
        p = self.absorb("")
        self.assertEqual(p.returncode, 1)

    def test_sha_keyed_backport_without_diff(self):
        bp = os.path.join(self.d, "bp")
        git(self.root, "worktree", "add", "-q", "-b", "m628aaaaaaaa-backport-v0.8.0", bp, self.base)
        git(bp, "commit", "-q", "--allow-empty", "-m", "D-123: 維持 rc 現狀")
        head = git(bp, "rev-parse", "HEAD")
        git(self.wt, "merge", "-q", "--no-ff", "-m", "Merge backport", head)
        m = git(self.wt, "rev-parse", "HEAD")
        p = self.absorb(f"m m628aaaaaaaa {m}\np branch m628aaaaaaaa-backport-v0.8.0 m628aaaaaaaa {head} m628aaaaaaaa\n")
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertIn("backport m628aaaaaaaa-backport-v0.8.0", p.stdout)
        self.assertEqual(self.manifest()["m628aaaaaaaa"], "same-tree:" + self.base)
        q = run(["absorbed", "--root", self.root, "--ledger", self.ledger, "--base", self.base, "--head", head])
        self.assertEqual(q.returncode, 0)
        # 之後的 rc（基底的後代）仍視為已含
        git(self.root, "commit", "-q", "--allow-empty", "-m", "rc.18 later")
        later = git(self.root, "rev-parse", "HEAD")
        q = run(["absorbed", "--root", self.root, "--ledger", self.ledger, "--base", later, "--head", head])
        self.assertEqual(q.returncode, 0)
        # 別的 head、或基底不是登記基底的後代 → 不算
        q = run(["absorbed", "--root", self.root, "--ledger", self.ledger, "--base", self.base, "--head", "0" * 40])
        self.assertEqual(q.returncode, 1)
        git(self.root, "checkout", "-q", "--orphan", "other")
        git(self.root, "commit", "-q", "--allow-empty", "-m", "unrelated")
        other = git(self.root, "rev-parse", "HEAD")
        q = run(["absorbed", "--root", self.root, "--ledger", self.ledger, "--base", other, "--head", head])
        self.assertEqual(q.returncode, 1)

    def _main_merge(self, branch, fname, text):
        """main 上從 self.base 開分支、加檔、--no-ff 合併 → 合併 sha（main 的 first-parent diff＝該檔）。"""
        r = self.root
        git(r, "checkout", "-q", "-b", branch, self.base)
        with open(os.path.join(r, fname), "w") as f:
            f.write(text)
        git(r, "add", "-A")
        git(r, "commit", "-q", "-m", f"{branch} change")
        git(r, "checkout", "-q", "main")
        git(r, "merge", "-q", "--no-ff", "-m", f"Merge branch '{branch}'", branch)
        return git(r, "rev-parse", "HEAD")

    def _rc_with_backports(self):
        """rel 上依序合併兩個 backport（ZT-905、ZT-907）→ 新基底 rc；回傳 (基底, ZT-905 backport 合併, 切點)。"""
        cut = self.base
        bps = {}
        for t in ("ZT-905", "ZT-907"):
            bp = os.path.join(self.d, t)
            git(self.root, "worktree", "add", "-q", "-b", f"{t}-backport", bp, git(self.wt, "rev-parse", "HEAD"))
            with open(os.path.join(bp, f"{t}.rs"), "w") as f:
                f.write(f"fix {t}\n")
            git(bp, "add", "-A")
            git(bp, "commit", "-q", "-m", "fix")
            git(self.wt, "merge", "-q", "--no-ff", "-m", f"Merge backport {t}", f"{t}-backport")
            bps[t] = git(self.wt, "rev-parse", "HEAD")
        base = git(self.wt, "rev-parse", "HEAD")
        with open(os.path.join(self.mani, "v0.8.0-rc.18.txt"), "w") as f:
            f.write("")
        return base, bps["ZT-905"], cut

    def test_carrier_is_backport_merge_not_base(self):
        """ZT-905 的 forward-merge 記入：承載＝真正帶入它的 backport 合併，不是 rc 頂端（ZT-907 的合併）。"""
        base, b5, cut = self._rc_with_backports()
        m5 = self._main_merge("RELEASE-v0.8.0-zt905", "ZT-905.rs", "fix ZT-905\n")
        git(self.wt, "commit", "-q", "--allow-empty", "-m", f"(cherry picked from commit {m5})")
        pick = git(self.wt, "rev-parse", "HEAD")
        p = run(["absorb", "--wt", self.wt, "--base", base, "--tag", "v0.8.0-rc.18", "--mani", self.mani,
                 "--ledger", self.ledger, "--cut", cut], f"m {m5} {pick}\np merge {m5} RELEASE-v0.8.0\n")
        self.assertEqual(p.returncode, 0, p.stderr)
        with open(os.path.join(self.mani, "v0.8.0-rc.18.txt")) as f:
            m = dict(ln.split() for ln in f if ln.strip())
        self.assertEqual(m[m5], b5)
        self.assertNotEqual(m[m5], base)

    def test_reverted_candidate_not_used(self):
        """基底歷史裡被 revert 過的同內容 commit 不當承載：取之後重新帶入的那一個；兩個都在 → 不唯一 → 標記。"""
        base, b5, cut = self._rc_with_backports()
        git(self.wt, "revert", "--no-edit", "-m", "1", b5)
        git(self.wt, "cherry-pick", "-m", "1", b5)
        again = git(self.wt, "rev-parse", "HEAD")
        m5 = self._main_merge("RELEASE-v0.8.0-zt905", "ZT-905.rs", "fix ZT-905\n")

        def absorb_at(base):
            git(self.wt, "checkout", "-q", "--detach", base)
            git(self.wt, "commit", "-q", "--allow-empty", "-m", "pick")
            pick = git(self.wt, "rev-parse", "HEAD")
            p = run(["absorb", "--wt", self.wt, "--base", base, "--tag", "v0.8.0-rc.18", "--mani", self.mani,
                     "--ledger", self.ledger, "--cut", cut], f"m {m5} {pick}\n")
            self.assertEqual(p.returncode, 0, p.stderr)
            with open(os.path.join(self.mani, "v0.8.0-rc.18.txt")) as f:
                return dict(ln.split() for ln in f if ln.strip())[m5]
        self.assertEqual(absorb_at(again), again)
        os.remove(os.path.join(self.mani, "v0.8.0-rc.18.txt"))
        # 基底＝revert 之前的 rc：b5 唯一
        self.assertEqual(absorb_at(base), b5)

    def test_task_field_filled(self):
        base, b5, cut = self._rc_with_backports()
        m5 = self._main_merge("ZT-905-swe-1", "ZT-905.rs", "fix ZT-905\n")
        git(self.wt, "commit", "-q", "--allow-empty", "-m", "pick")
        pick = git(self.wt, "rev-parse", "HEAD")
        rep = os.path.join(self.d, "v0.8.0-rc.18.md")
        with open(rep, "w") as f:
            f.write("# 出版 v0.8.0-rc.18\n\n- 任務：ZT-901\n- 回移任務：ZT-777\n- 排除：無\n")
        args = ["absorb", "--wt", self.wt, "--base", base, "--tag", "v0.8.0-rc.18", "--mani", self.mani,
                "--ledger", self.ledger, "--cut", cut, "--ids", "ZT-901 ZT-905", "--report", rep]
        p = run(args, f"m {m5} {pick}\nt {m5} ZT-905\nt {b5} ZT-999\n")
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertIn("報告任務欄補 ZT-905", p.stdout)
        with open(rep) as f:
            text = f.read()
        self.assertIn("\n- 任務：ZT-901 ZT-905\n", text)
        self.assertIn("\n- 回移任務：ZT-777\n", text)
        self.assertIn("內容相同記入", text)
        # 不屬本線（不在 --ids）不補；「無」換掉；括號註記留在尾端
        with open(rep, "w") as f:
            f.write("- 任務：無（註）\n")
        os.remove(os.path.join(self.mani, "v0.8.0-rc.18.txt"))
        p = run(args[:-4] + ["--ids", "ZT-905", "--report", rep], f"m {m5} {pick}\nt {m5} ZT-905\n")
        with open(rep) as f:
            self.assertTrue(f.read().startswith("- 任務：ZT-905（註）\n"))
        os.remove(os.path.join(self.mani, "v0.8.0-rc.18.txt"))
        with open(rep, "w") as f:
            f.write("- 任務：ZT-901\n")
        p = run(args[:-4] + ["--ids", "ZT-901", "--report", rep], f"m {m5} {pick}\nt {m5} ZT-905\n")
        self.assertNotIn("報告任務欄補", p.stdout)
        with open(rep) as f:
            self.assertEqual(f.read(), "- 任務：ZT-901\n")

    def test_norevert(self):
        base = "b" * 40
        p = run(["norevert", "--ver", "0.8.0"],
                f"same-tree:{base} ZT-905 {'c' * 40} main已revert\n{'d' * 40} ZT-907 {'e' * 40} 計畫排除\n\n")
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertIn(f"ZT-905 的合併 {'c' * 12}（main已revert）要 revert", p.stdout)
        self.assertIn(f"backport-register.sh {'c' * 12} 0.8.0", p.stdout)
        self.assertIn(f"分支 {'c' * 12}-backport-v0.8.0——改以 TaskID 登記則 ZT-905-backport-v0.8.0——已存在時，先由 lead 刪除舊分支與 worktree", p.stdout)
        self.assertNotIn("ZT-907", p.stdout)
        self.assertEqual(run(["norevert", "--ver", "0.8.0"], "").stdout, "")

    def test_unknown_and_revs_wait(self):
        base, c, d = "b" * 40, "c" * 40, "d" * 40
        revs = f"same-tree:{base} ZT-905 {c} main已revert\n{d} ZT-907 {'e' * 40} 計畫排除\n\n"
        self.assertEqual(run(["unknown"], revs).stdout, f"same-tree:{base} ZT-905 {c} main已revert\n")
        w = run(["revs-wait", "--ver", "0.8.0"], f"R {d} ZT-907 {'e' * 40} 計畫排除\nU same-tree:{base} ZT-905 {c} main已revert\nU \n").stdout
        self.assertEqual(w, f"計畫排除的任務（ZT-907）與承載不明、須以 backport 取代 revert 的合併（ZT-905 {'c' * 12}（main已revert）；"
                            "backport-register.sh <main 合併 sha12> 0.8.0）\n")
        self.assertEqual(run(["revs-wait", "--ver", "0.8.0"], f"R {d} ZT-902 {c} main已revert\n").stdout, " main 已 revert 的合併（ZT-902）\n")
        self.assertEqual(run(["revs-wait", "--ver", "0.8.0"], "R \nU \n").stdout, "")

    def test_absorbed_missing_ledger(self):
        q = run(["absorbed", "--root", self.root, "--ledger", self.ledger, "--base", self.base, "--head", self.base])
        self.assertEqual(q.returncode, 1)


if __name__ == "__main__":
    unittest.main()

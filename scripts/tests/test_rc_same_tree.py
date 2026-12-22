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
        self.assertEqual(m["m617aaaa"], self.base)      # 承載改記基底 rc commit（丟棄的 cherry-pick 不留在清單）
        self.assertEqual(m["m000old"], self.base)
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
        self.assertEqual(self.manifest()["m628aaaaaaaa"], self.base)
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

    def test_absorbed_missing_ledger(self):
        q = run(["absorbed", "--root", self.root, "--ledger", self.ledger, "--base", self.base, "--head", self.base])
        self.assertEqual(q.returncode, 1)


if __name__ == "__main__":
    unittest.main()

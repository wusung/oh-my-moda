import os
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "..", "py", "backport_cover.py")
sys.path.append(os.path.join(HERE, "..", "py"))
import backport_cover as bc  # noqa: E402


ENV = dict(os.environ, GIT_CONFIG_GLOBAL="/dev/null", GIT_CONFIG_NOSYSTEM="1")


def git(root, *args):
    return subprocess.run(["git", "-C", root, *args], check=True, capture_output=True, text=True, env=ENV).stdout.strip()


class T(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.d = tempfile.mkdtemp(prefix="bpcover-")
        r = cls.root = os.path.join(cls.d, "repo")
        subprocess.run(["git", "init", "-q", "-b", "main", r], check=True, env=ENV)
        git(r, "config", "user.name", "t")
        git(r, "config", "user.email", "t@example.invalid")
        git(r, "commit", "-q", "--allow-empty", "-m", "base")
        git(r, "commit", "-q", "--allow-empty", "-m", "A merge stand-in")
        cls.a = git(r, "rev-parse", "HEAD")
        git(r, "commit", "-q", "--allow-empty", "-m", "B merge stand-in")
        cls.b = git(r, "rev-parse", "HEAD")
        cls.tip = cls.b
        git(r, "commit", "-q", "--allow-empty", "-m", "A later merge (after registration)")
        cls.a2 = git(r, "rev-parse", "HEAD")
        cls.revs = "\n".join([
            f"{cls.a2} SA-070 {cls.a2} 計畫排除",
            f"{cls.b} SA-071 {cls.b} 不屬本線",
            f"car0000 SA-070 {cls.a} 計畫排除",
            "",
        ])

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.d, ignore_errors=True)

    def run_cli(self, *args, stdin=""):
        return subprocess.run([sys.executable, "-I", SCRIPT, "--root", self.root, *args],
                              input=stdin, capture_output=True, text=True, timeout=30)

    def test_cover_task_key_only_merges_known_at_registration(self):
        self.assertEqual(bc.cover(self.root, "SA-070", self.tip, self.revs), ["-" + self.a])

    def test_cover_sha_key(self):
        self.assertEqual(bc.cover(self.root, self.b[:12], self.tip, self.revs), ["-" + self.b])

    def test_cover_other_key_empty(self):
        self.assertEqual(bc.cover(self.root, "SA-099", self.tip, self.revs), [])

    def test_cover_dedup(self):
        text = self.revs + f"\nx SA-070 {self.a} main已revert\n"
        self.assertEqual(bc.cover(self.root, "SA-070", self.tip, text), ["-" + self.a])

    def test_keep_drops_covered_preserves_order(self):
        kept = bc.keep(["-" + self.a], self.revs)
        self.assertEqual(kept, [f"{self.a2} SA-070 {self.a2} 計畫排除", f"{self.b} SA-071 {self.b} 不屬本線"])

    def test_keep_no_tokens_returns_all_nonblank(self):
        self.assertEqual(len(bc.keep([], self.revs)), 3)

    def test_cli_cover_and_keep(self):
        r = self.run_cli("cover", "SA-070", self.tip, stdin=self.revs)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(r.stdout, f"-{self.a}\n")
        r = self.run_cli("keep", "--", f"-{self.a}", stdin=self.revs)
        self.assertEqual(r.stdout.splitlines(), [f"{self.a2} SA-070 {self.a2} 計畫排除", f"{self.b} SA-071 {self.b} 不屬本線"])

    def test_cli_cover_empty_stdin(self):
        r = self.run_cli("cover", "SA-070", self.tip, stdin="\n")
        self.assertEqual((r.returncode, r.stdout), (0, "\n"))


    def test_picked_trailers_cover_pending_picks(self):
        """載具 backport 以 cherry-pick -x 帶進的合併（D-062 帶 481b607／b95407b）：只回在 PICKS 的、短 sha 也比對（2026-12-20）。"""
        r = self.root
        git(r, "checkout", "-q", "-b", "D-062-backport-v0.8.0", self.a)
        base = self.a
        git(r, "commit", "-q", "--allow-empty", "-m", f"x\n\n(cherry picked from commit {self.b})")
        git(r, "commit", "-q", "--allow-empty", "-m", f"y\n\n(cherry picked from commit {self.a2[:9]}, notes excluded)")
        head = git(r, "rev-parse", "HEAD")
        git(r, "checkout", "-q", "main")
        picks = f"merge {self.b} OMMD-UTF8-ERROR\nmerge {self.a2} OMMD-UTF8-ERROR\nmerge {'f' * 40} SA-001\nbranch X-backport-v0.8.0 X h\n"
        self.assertEqual(bc.picked(r, base, head, picks), [self.b, self.a2])
        self.assertEqual(bc.picked(r, base, head, f"merge {'f' * 40} SA-001\n"), [])
        cli = self.run_cli("picked", base, head, stdin=picks)
        self.assertEqual((cli.returncode, cli.stdout), (0, f"{self.b} {self.a2}\n"))
        self.assertEqual(self.run_cli("picked", base, base, stdin=picks).stdout, "\n")


if __name__ == "__main__":
    unittest.main()

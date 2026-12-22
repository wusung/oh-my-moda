"""backport_branch_guard.py：只看建立分支的 git 子指令與參數（2026-12-22 BACKPORT-pump-task-pr：--detach worktree＋merge backport 分支被 git-guard 誤擋）。
e2e（經 lib-hook.sh hook_lex）見 tests/hooks-test.sh「backport」案例。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import pathlib
import subprocess
import sys
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import backport_branch_guard as G  # noqa: E402

BP = "ZT-1-backport-v1.2.3"


def line(cmd):
    return f"0\x1e0\x1e{chr(0x1f).join(cmd.split())}\x1e"


class Creates(unittest.TestCase):
    def hit(self, cmd):
        return G.git_creates(cmd.split())

    def test_blocked(self):
        for cmd in (f"git worktree add -b {BP} /w/x main", f"git -C /r worktree add -B {BP} /w/x main", f"git worktree add -b{BP} /w/x",
                    f"git worktree add /w/{BP}", f"git worktree add /w/x {BP}", f"git checkout -b {BP}", f"git switch -c {BP} main",
                    f"git switch --create={BP}", f"git branch {BP} main", f"git branch -m old {BP}", f"git update-ref refs/heads/{BP} HEAD",
                    f"env A=1 /usr/bin/git checkout -B {BP}"):
            self.assertIsNotNone(self.hit(cmd), cmd)

    def test_allowed(self):
        for cmd in (f"git worktree add --detach /w/x {BP}", f"git worktree add -d /w/{BP}", f"git merge --no-edit {BP}", f"git log main..{BP}",
                    f"git branch --list *-backport-v1*", f"git branch -D {BP}", f"git checkout {BP}", f"git worktree add -b ZT-1-swe-5 /w/{BP} main",
                    f"git cherry-pick -x {BP}", f"bash scripts/backport-register.sh ZT-1 1.2.3", f"echo {BP}"):
            self.assertIsNone(self.hit(cmd), cmd)

    def test_cli_per_simple_command(self):
        def run(stdin):
            return subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "backport_branch_guard.py")], input=stdin, capture_output=True, text=True)
        ok = run(line("git worktree add --detach /w/stack ed81199") + "\n" + line(f"git -C /w/stack merge {BP}") + "\n")
        self.assertEqual(ok.returncode, 0, ok.stdout + ok.stderr)
        bad = run(line("git worktree add --detach /w/stack ed81199") + "\n" + line(f"git branch {BP}") + "\n")
        self.assertEqual((bad.returncode, bad.stdout.strip()), (1, f"BACKPORT-CREATE branch {BP}"))
        self.assertEqual(run("no-fields\n").returncode, 2, "格式錯誤 → fail-closed")


if __name__ == "__main__":
    unittest.main()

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


def guard(cmd):
    """真的經 lib-hook.sh hook_lex 切簡單指令（引號、export）再交給 backport_branch_guard.py → exit code。"""
    lex = subprocess.run(["bash", "-c", '. "$0"; hook_lex "$1"; printf "%s\\n" "${HCL[@]:1:HCN}"', str(SCRIPTS / "hooks" / "lib-hook.sh"), cmd],
                         capture_output=True, text=True, env={"HOOK_LIB_FULL": "1", "PATH": "/usr/bin:/bin"}, check=True)
    return subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "backport_branch_guard.py")], input=lex.stdout, capture_output=True, text=True).returncode


class ReviewFix(unittest.TestCase):
    """PR #610 review：分支名經變數傳入、合併短旗標不得漏擋（防護不得比舊規則寬）。"""

    def test_blocked(self):
        for cmd in (f'BR={BP}; git worktree add -b "$BR" /w/x main', f'BR={BP}; git checkout -b "$BR"', f'export BR="{BP}"; git switch -c "${{BR}}"',
                    f"export BR='{BP}' && git -C /r worktree add -B $BR /w/x", f'A=ZT-1 B="$A-backport-v1.2.3"; git branch "$B" main',
                    'BR=ZT-1-backport-v; git checkout -b "${BR}1.2.3"', f'git checkout -b "$UNSET"; echo {BP}', f'git checkout -b "$(echo {BP})"',
                    f'BR=x; BR={BP}; git checkout -b "$BR"', f'for b in {BP}; do git checkout -b "$b"; done', f'BR={BP}; git update-ref "refs/heads/$BR" HEAD',
                    f"git worktree add -fb {BP} /w/x main", f"git worktree add -fB{BP} /w/x", f"git checkout -qb {BP}", f"git checkout -qc {BP}",
                    f"git switch -qc {BP} main", f"git switch -fC {BP}", f"git checkout -b{BP}", f"git checkout -t -b {BP} origin/x"):
            self.assertEqual(guard(cmd), 1, cmd)

    def test_allowed(self):
        for cmd in (f"git -C /r worktree add --detach /w/stack ZT-0 && git -C /w/stack merge --no-edit {BP}", f"git worktree add -fd /w/x {BP}",
                    f'BR={BP}; git worktree add --detach /w/x "$BR"', f'BR={BP}; git merge --no-edit "$BR"', f'BR={BP}; git branch -D "$BR"',
                    'BR=ZT-1-swe-5; git worktree add -b "$BR" /w/x main', 'git checkout -qb "$BR"', "git switch -qc ZT-1-swe-5 main",
                    f"git worktree add -fb ZT-1-swe-5 /w/{BP} main"):
            self.assertEqual(guard(cmd), 0, cmd)


class ReviewFix3(unittest.TestCase):
    """PR #610 第 3 輪 review：保留字後的設定、+=、無法追蹤的改寫、xargs／parallel 提供的分支名都不得漏擋。"""

    def test_blocked(self):
        for cmd in (f'BR=""; for t in ZT-1; do BR=$t-backport-v1.2.3; git worktree add -b "$BR" /w/x main; done',
                    f'BR=ZT-1-swe-5; if true; then BR={BP}; fi; git checkout -b "$BR"', 'BR=ZT-1; BR+=-backport-v1.2.3; git checkout -b "$BR"',
                    f"echo {BP} | xargs git checkout -b", f"echo {BP} | xargs -I{{}} git worktree add -b {{}} /w/x main",
                    f"echo {BP} | xargs -I % git checkout -b %", f"echo {BP} | parallel git switch -c {{}}", f"echo {BP} | xargs git branch",
                    f"echo {BP} | xargs git worktree add /w/x", f'BR=ZT-1-swe-5; read BR <<< {BP}; git checkout -b "$BR"',
                    f'BR=ZT-1-swe-5; printf -v BR %s {BP}; git checkout -b "$BR"', f'BR=x; while read -r BR; do git checkout -b "$BR"; done <<< {BP}',
                    f'BR=x; {{ BR={BP}; }}; git checkout -b "$BR"', f'for i in 1 2; do git checkout -b "$BR"; BR={BP}; done',
                    f'f() {{ git checkout -b "$BR"; }}; BR={BP}; f', f'BR=x; eval BR={BP}; git checkout -b "$BR"',
                    f'BR=x; BR[0]={BP}; git checkout -b "$BR"', f'BR=x; mapfile -t BR <<< {BP}; git checkout -b "$BR"'):
            self.assertEqual(guard(cmd), 1, cmd)

    def test_allowed(self):
        for cmd in (f"git branch --list '*-backport-v1*' | xargs git branch -D", f"echo {BP} | xargs git merge --no-edit",
                    f"echo {BP} | xargs git worktree add --detach /w/x", 'BR=ZT-1; BR+=-swe-5; git checkout -b "$BR"',
                    "echo ZT-1-swe-5 | xargs git checkout -b", f'if true; then BR={BP}; fi; git merge --no-edit "$BR"'):
            self.assertEqual(guard(cmd), 0, cmd)


if __name__ == "__main__":
    unittest.main()

"""inner_docs_guard.py（REFAC-docs 批 0）：內層 oh-my-moda/docs/{notes,qa,test-reports,releases,batches}/ 不得新增檔案。
涵蓋 hook 模式（Write／Edit／Bash，主 tree 與 worktree）、git pre-commit（staged）與 task_guard 規則 6。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import inner_docs_guard as G  # noqa: E402
import task_guard  # noqa: E402

ENV = {"GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
       "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid"}


class Base(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.R = str(pathlib.Path(self.tmp.name).resolve() / "oh-my-moda")
        self.WT = self.R + "-wt/ZT-1-swe-3"
        for top in (self.R, self.WT):
            for d in ("notes/swe", "qa", "test-reports", "releases", "batches", "requirements", "acceptance", "bootstrap"):
                os.makedirs(f"{top}/oh-my-moda/docs/{d}")
                os.makedirs(f"{top}/docs/{d}", exist_ok=True)
        pathlib.Path(f"{self.R}/oh-my-moda/docs/notes/swe/OLD.md").write_text("x\n", encoding="utf-8")

    def tearDown(self):
        self.tmp.cleanup()

    def hook(self, tool, cwd=None, **ti):
        return G.hook(json.dumps({"tool_name": tool, "tool_input": ti, "cwd": cwd or self.R}), self.R)


class Hook(Base):
    def test_write_new_inner_notes_denied_with_outer_path(self):
        v = self.hook("Write", file_path=f"{self.R}/oh-my-moda/docs/notes/swe/SA-1.md", content="x")
        self.assertIsNotNone(v)
        self.assertIn(f"{self.R}/docs/notes/swe/SA-1.md", v)

    def test_worktree_paths_denied(self):
        for d in G.DIRS:
            v = self.hook("Write", file_path=f"{self.WT}/oh-my-moda/docs/{d}/SA-1.md", content="x")
            self.assertIn(f"{self.WT}/docs/{d}/SA-1.md", v or "", d)
        v = self.hook("Write", file_path=f"{self.R}/.claude/worktrees/a1/oh-my-moda/docs/qa/x.md", content="x")
        self.assertIn(f"{self.R}/.claude/worktrees/a1/docs/qa/x.md", v or "")

    def test_relative_path_from_inner_cwd_denied(self):
        v = self.hook("Write", cwd=f"{self.WT}/oh-my-moda", file_path="docs/notes/swe/SA-2.md", content="x")
        self.assertIn(f"{self.WT}/docs/notes/swe/SA-2.md", v or "")

    def test_edit_existing_inner_allowed(self):
        self.assertIsNone(self.hook("Edit", file_path=f"{self.R}/oh-my-moda/docs/notes/swe/OLD.md", old_string="x", new_string="y"))
        self.assertIsNone(self.hook("Write", file_path=f"{self.R}/oh-my-moda/docs/notes/swe/OLD.md", content="y"))

    def test_outer_and_other_inner_dirs_allowed(self):
        for p in (f"{self.R}/docs/notes/swe/SA-1.md", f"{self.WT}/docs/qa/SA-1.md", f"{self.R}/oh-my-moda/docs/requirements/sa/REQ-9.md",
                  f"{self.R}/oh-my-moda/docs/acceptance/SA-1.md", f"{self.WT}/oh-my-moda/docs/bootstrap/regress-x.md"):
            self.assertIsNone(self.hook("Write", file_path=p, content="x"), p)

    def test_bash_writes_denied(self):
        n = f"{self.R}/oh-my-moda/docs/notes/swe"
        for c in (f"echo x > {n}/A.md", f"echo x | tee -a {n}/A.md", f"cp /tmp/a.md {n}/", f"cp /tmp/a.md {n}/B.md",
                  f"touch {self.WT}/oh-my-moda/docs/qa/A.md", f"mkdir -p {self.R}/oh-my-moda/docs/releases/archive",
                  f"cd {self.WT}/oh-my-moda && cat > docs/test-reports/A.md <<'EOF'\nbody 'quote\nEOF",
                  f"python3 -c \"open('{n}/A.md', 'w').write('x')\"", f"git mv docs/qa/A.md {self.R}/oh-my-moda/docs/qa/A.md"):
            self.assertIsNotNone(self.hook("Bash", command=c), c)

    def test_bash_comment_and_fd_redirect_denied(self):
        """PR-750 review：首行註解、字中 #、帶 fd 的重導向不得讓後面的寫入漏擋。"""
        n = f"{self.R}/oh-my-moda/docs/notes/swe"
        for c in (f"# 寫筆記\necho x > {n}/A.md", f"echo PR#750; echo x > {n}/A.md", f"x=a; echo ${{x#a}}; touch {n}/A.md",
                  f"echo a # 註解 > {self.R}/docs/x.md\ncp /tmp/a.md {n}/B.md", f"cp /tmp/a.md {n}/B.md 2>/dev/null",
                  f"cp /tmp/a.md {n}/B.md 2>&1", f"mv /tmp/a.md {n}/B.md 2> /dev/null", f"echo x &> {n}/A.md",
                  f"echo x >| {n}/A.md", f"echo x &>> {n}/A.md", f"echo x 1>{n}/A.md", f"echo x >&{n}/A.md", f"ls\n# don't\ncp /tmp/a.md {n}/B.md", f"echo $((1<<n))\ntouch {n}/A.md"):
            self.assertIsNotNone(self.hook("Bash", command=c), c)

    def test_bash_line_continuation_denied(self):
        """PR-750 review 第 3 輪：引號外與雙引號內的 \\＋換行是續行，不得讓指令名或 cp／mv 目的地判錯；<<< 不是 heredoc。"""
        n = f"{self.R}/oh-my-moda/docs/notes/swe"
        for c in (f"cd {self.WT}/oh-my-moda && \\\n  cp /tmp/a.md docs/notes/swe/A.md", f"cp /tmp/a.md {n}/B.md \\\n  && ls",
                  f"cp /tmp/a.md {n}/B.md \\\n  2>/dev/null", f"touch \\\n  {n}/A.md", f"mkdir -p \\\n {self.R}/oh-my-moda/docs/releases/x",
                  f'echo "a\\\nb" > {n}/A.md', f"cat <<<abc\necho x > {n}/A.md", f'tr a b <<<"abc"\ntouch {n}/A.md'):
            self.assertIsNotNone(self.hook("Bash", command=c), c)

    def test_bash_line_continuation_allowed(self):
        n = f"{self.R}/oh-my-moda/docs/notes/swe"
        for c in (f"cp /tmp/a.md \\\n  {self.R}/docs/notes/swe/B.md 2>/dev/null", f"echo '{n}/A.md \\\n' > {self.R}/docs/x.md",
                  f"cat <<EOF > {self.R}/docs/x.md\n{n}/A.md \\\nEOF"):
            self.assertIsNone(self.hook("Bash", command=c), c)

    def test_bash_comment_only_allowed(self):
        n = f"{self.R}/oh-my-moda/docs/notes/swe"
        for c in (f"# echo x > {n}/A.md", f"ls # touch {n}/A.md", f"echo '#' > {self.R}/docs/x.md", f"cp /tmp/a.md {self.R}/docs/qa/B.md 2>&1",
                  f"echo x 2>&1 >{self.R}/docs/qa/B.md", f"echo '{n}/A.md # x' 2>/dev/null", f"ls\n# echo x > {n}/A.md", f"ls\n  # touch {n}/A.md\necho ok"):
            self.assertIsNone(self.hook("Bash", command=c), c)

    def test_bash_allowed(self):
        n = f"{self.R}/oh-my-moda/docs/notes/swe"
        for c in (f"cat {n}/OLD.md", f"echo y >> {n}/OLD.md", f"sed -i s/x/y/ {n}/OLD.md", f"rm {n}/OLD.md", f"git rm -q {n}/OLD.md",
                  f"git -C {self.R} mv oh-my-moda/docs/notes/swe/OLD.md docs/notes/swe/OLD.md", f"mv {n}/OLD.md {self.R}/docs/notes/swe/",
                  f"echo x > {self.R}/docs/notes/swe/N.md 2>&1", "ls docs/qa >/dev/null 2>&1", f"mkdir -p {n}",
                  f"echo x > {self.R}/oh-my-moda/docs/requirements/x.md"):
            self.assertIsNone(self.hook("Bash", command=c), c)

    def test_main_cli_exit_codes(self):
        j = json.dumps({"tool_name": "Write", "tool_input": {"file_path": f"{self.R}/oh-my-moda/docs/batches/b.md"}, "cwd": self.R})
        p = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "inner_docs_guard.py"), "hook", "--root", self.R],
                           input=j, capture_output=True, text=True, check=False)
        self.assertEqual(p.returncode, 1)
        self.assertIn(f"{self.R}/docs/batches/b.md", p.stdout)


class Git(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.r = str(pathlib.Path(self.tmp.name).resolve())
        self._env = {k: os.environ.get(k) for k in ENV}
        os.environ.update(ENV)
        self.git("init", "-q", "-b", "main")
        self.write("oh-my-moda/docs/notes/swe/OLD.md")
        self.write("oh-my-moda/crates/x/src/lib.rs")
        self.git("add", "-A")
        self.git("commit", "-qm", "base")

    def tearDown(self):
        for k, v in self._env.items():
            os.environ.pop(k, None) if v is None else os.environ.__setitem__(k, v)
        self.tmp.cleanup()

    def git(self, *a):
        return subprocess.run(["git", "-C", self.r, *a], capture_output=True, text=True, check=True).stdout.strip()

    def write(self, rel, text="x\n"):
        p = pathlib.Path(self.r, rel)
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")

    def test_staged_new_inner_denied(self):
        self.write("oh-my-moda/docs/qa/SA-1.md")
        self.write("docs/qa/SA-2.md")
        self.write("oh-my-moda/docs/acceptance/SA-1.md")
        self.write("oh-my-moda/docs/notes/swe/OLD.md", "y\n")
        self.git("add", "-A")
        self.assertEqual(G.staged(self.r), [("oh-my-moda/docs/qa/SA-1.md", "docs/qa/SA-1.md")])

    def test_staged_git_mv_out_allowed(self):
        os.makedirs(f"{self.r}/docs/notes/swe")
        self.git("mv", "oh-my-moda/docs/notes/swe/OLD.md", "docs/notes/swe/OLD.md")
        self.assertEqual(G.staged(self.r), [])

    def test_staged_merge_from_other_branch_not_new(self):
        self.git("checkout", "-qb", "side")
        self.write("oh-my-moda/docs/notes/swe/S.md")
        self.write("f.txt", "side\n")
        self.git("add", "-A")
        self.git("commit", "-qm", "side")
        self.git("checkout", "-q", "main")
        self.write("f.txt", "main\n")
        self.git("add", "-A")
        self.git("commit", "-qm", "main")
        subprocess.run(["git", "-C", self.r, "merge", "-q", "side"], capture_output=True, check=False)   # f.txt 衝突，停在合併中
        self.write("f.txt", "ok\n")
        self.git("add", "-A")
        self.assertEqual(G.staged(self.r), [])

    def test_task_guard_rule(self):
        self.git("checkout", "-qb", "ZT-1-swe-1")
        self.write("oh-my-moda/crates/x/src/lib.rs", "y\n")
        self.write("oh-my-moda/docs/notes/swe/ZT-1.md")
        self.write("oh-my-moda/docs/notes/swe/OLD.md", "z\n")
        self.git("add", "-A")
        self.git("commit", "-qm", "t")
        fails, _, _ = task_guard.check(self.r, "main", "ZT-1-swe-1", lint=False)
        self.assertEqual(len(fails), 1, fails)
        self.assertIn("oh-my-moda/docs/notes/swe/ZT-1.md → docs/notes/swe/ZT-1.md", fails[0])
        self.git("mv", "oh-my-moda/docs/notes/swe/ZT-1.md", "docs-tmp.md")
        os.makedirs(f"{self.r}/docs/notes/swe")
        self.git("mv", "docs-tmp.md", "docs/notes/swe/ZT-1.md")
        self.git("commit", "-qm", "move")
        self.assertEqual(task_guard.check(self.r, "main", "ZT-1-swe-1", lint=False)[0], [])


if __name__ == "__main__":
    unittest.main()

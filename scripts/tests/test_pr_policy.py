"""scripts/py/pr_policy.py 的 unittest（敏感路徑分級；拋棄式 git repo fixture 驗 merge-base、空 diff、改名）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

PY = pathlib.Path(__file__).resolve().parents[1] / "py"
sys.path.append(str(PY))
import pr_policy as P  # noqa: E402

ENV = {**os.environ, "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1",
       "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
       "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid"}


class Paths(unittest.TestCase):
    def cls(self, path, kind="pr"):
        return P.classify_paths([path], kind)[0]

    def test_each_sensitive_entry(self):
        for p in [".github/workflows/ci.yml", ".github/CODEOWNERS", "scripts/hooks/git-guard.sh", "scripts/git-hooks/commit-msg",
                  "scripts/pr-merge.sh", "scripts/py/pr_policy.py", "scripts/py/pr_merge.py", "scripts/py/pr_lib.py",
                  "scripts/review-start.sh", "scripts/py/review_start.py",
                  "scripts/push-remote.sh", "scripts/merge-guard.sh", "scripts/py/bash_lint.py",
                  ".claude/settings.json", ".claude/settings.local.json", "oh-my-moda/.claude/settings.json",
                  "AGENTS.md", "oh-my-moda/AGENTS.md", "tasks/coordinator.md",
                  # 2026-12-09 五方審查補漏：scripts/py/**、lib-*.sh、pr-*.sh、pump.sh、ci-result.sh、.claude/**、.gitattributes／.gitmodules、CLAUDE.md
                  "scripts/py/pr_pump.py", "scripts/py/swe_facts.py", "scripts/py/new_tool.py", "scripts/ci-result.sh", "scripts/pr-land.sh",
                  "scripts/pr-open.sh", "scripts/lib-roles.sh", "scripts/lib-release.sh", "scripts/pump.sh",
                  ".claude/skills/oh-my-moda-workflow/reference/lifecycle.md", ".claude/agents/x.md",
                  ".gitattributes", "oh-my-moda/.gitmodules", "CLAUDE.md", "oh-my-moda/CLAUDE.md"]:
            for kind in ("pr", "batch"):
                with self.subTest(p=p, kind=kind):
                    self.assertEqual(self.cls(p, kind), "user-merge")

    def test_rule_doc_reason_label(self):
        self.assertEqual(P.sensitive_reason("tasks/coordinator.md", "batch"), "規則文件")
        self.assertEqual(P.sensitive_reason("x/CLAUDE.md", "batch"), "規則文件")

    def test_readme_any_level_pr_only(self):
        for p in ["README.md", "scripts/README.md", "docs/a/b/README.md", "docs/readme.txt"]:
            with self.subTest(p=p):
                self.assertEqual(self.cls(p, "pr"), "user-merge")
                self.assertEqual(self.cls(p, "batch"), "auto")

    def test_secret_like_names(self):
        for p in ["docs/secret-notes.md", "scripts/Token_refresh.sh", "a/b/CREDENTIALS.txt", "x/api-key.md", "keys/apikey.txt",
                  "docs/monkey.md", "docs/KEYBOARD.md"]:   # key 不分大小寫子字串：寧可誤判也不漏
            with self.subTest(p=p):
                self.assertEqual(self.cls(p, "batch"), "user-merge")
        self.assertEqual(self.cls("keys/README", "batch"), "auto")   # 只看檔名，不看目錄名

    def test_auto_batch(self):
        for p in ["docs/usage.md", "scripts/foo.sh", "README.md",
                  "tasks/evidence-history.md", "handoff/PR-3-review.md", "scripts/hooksx/a.sh", ".githubx", "AGENTS.md.bak.txt",
                  "oh-my-moda/crates/x/src/main.rs"]:
            with self.subTest(p=p):
                self.assertEqual(self.cls(p, "batch"), "auto")

    def test_auto_pr_only_whitelist_minus_sensitive(self):
        for p in ["docs/usage.md", "tasks/evidence-history.md", "scripts/hooksx/a.sh", "scripts/foo.sh"]:
            with self.subTest(p=p):
                self.assertEqual(self.cls(p, "pr"), "auto")

    def test_pr_includes_pr_land_requires_user(self):
        """pr/* 的 user-merge＝pr-land.sh REQUIRES-USER（path_class）∪ 敏感清單。"""
        for p in ["scripts/release.sh", "handoff/PR-3-review.md", "README.md", "oh-my-moda/docs/x.md", "tools/x.sh"]:
            with self.subTest(p=p):
                self.assertEqual(self.cls(p, "pr"), "user-merge")
                self.assertEqual(self.cls(p, "batch"), "auto")

    def test_path_class_same_as_old_bash_case(self):
        """原 lib-roles.sh pr_path_class 的 case（glob * 可跨 /）逐列對照。"""
        table = {
            "oh-my-moda/crates/a/src/x.rs": "CODE", "crates/x": "CODE", "a/b/Cargo.toml": "CODE", "Cargo.lock": "CODE", "tools/build.rs": "CODE",
            "scripts/hooks/a.sh": "USER", "scripts/git-hooks/pre-push": "USER", ".github/workflows/ci.yml": "USER",
            "scripts/lib-roles.sh": "USER", "scripts/lib-hook.sh": "USER", "scripts/lib-batch.sh": "USER", "scripts/push-remote.sh": "USER",
            "scripts/pr-land.sh": "USER", "scripts/pr-merge.sh": "USER", "scripts/pump.sh": "USER", ".claude/settings.json": "USER",
            ".claude/settingsx/y.json": "USER", "scripts/cargo-limit.sh": "USER", "scripts/release.sh": "USER",
            "scripts/deploy-ommd.sh": "USER", "scripts/ci-rust-toolchain.sh": "USER", "oh-my-moda/rust-toolchain.toml": "USER",
            "scripts/foo.sh": None, "scripts/py/pr_policy.py": None, "scripts/tests/x.sh": None, ".claude/skills/s/SKILL.md": None,
            "tasks/a.md": None, "tasks/coordinator.md": None, "docs/x.md": None, "AGENTS.md": None,
            "README.md": "USER", "handoff/x.md": "USER", "oh-my-moda/AGENTS.md": "USER",
        }
        for p, want in table.items():
            with self.subTest(p=p):
                self.assertEqual(P.path_class(p), want)

    def test_path_class_cli_nul(self):
        out = subprocess.run([sys.executable, "-I", str(PY / "pr_policy.py"), "path-class"], input=b"docs/a.md\0my file.rs\0README\0",
                             capture_output=True, env=ENV).stdout.decode()
        self.assertEqual(out, "CODE\tmy file.rs\nUSER\tREADME\n")

    def test_code_only_sensitive_for_pr(self):
        for p in ["oh-my-moda/crates/x/src/main.rs", "oh-my-moda/Cargo.toml", "Cargo.lock", "tools/build.rs"]:
            with self.subTest(p=p):
                self.assertEqual(self.cls(p, "pr"), "user-merge")
                self.assertEqual(self.cls(p, "batch"), "auto")

    def test_hits_order_dedupe_and_summary(self):
        cls, hits = P.classify_paths(["docs/a.md", "AGENTS.md", ".github/x", "AGENTS.md", "scripts/hooks/a", "scripts/hooks/b"], "batch")
        self.assertEqual(cls, "user-merge")
        self.assertEqual(hits, ["AGENTS.md", ".github/x", "scripts/hooks/a", "scripts/hooks/b"])
        self.assertEqual(P.summary(hits), "AGENTS.md、.github/x、scripts/hooks/a…")

    def test_no_sys_path_insert_front(self):
        """防 stdlib 遮蔽：scripts/py 只能 append 到 sys.path，不得 insert(0, …)。"""
        import re
        bad = []
        for d in (PY, PY.parent / "tests"):
            for f in d.glob("*.py"):
                for i, line in enumerate(f.read_text(encoding="utf-8").splitlines(), 1):
                    if re.search(r"sys\.path\.insert\(\s*0", line):
                        bad.append(f"{f.name}:{i}")
        self.assertEqual(bad, [])

    def test_empty(self):
        self.assertEqual(P.classify_paths([], "pr"), ("auto", []))

    def test_bad_kind(self):
        with self.assertRaises(ValueError):
            P.classify_paths(["a"], "x")


class Repo(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.d = self.tmp.name
        self.git("init", "-q", "-b", "main")
        self.write("docs/a.md", "a\n")
        self.write("scripts/merge-guard.sh", "x\n")
        self.git("add", "-A")
        self.git("commit", "-qm", "base")

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *a):
        return subprocess.run(["git", "-C", self.d, *a], env=ENV, check=True, capture_output=True, text=True).stdout.strip()

    def write(self, p, s):
        f = pathlib.Path(self.d, p)
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text(s)

    def branch(self, name):
        self.git("checkout", "-q", "-b", name)

    def commit(self, msg):
        self.git("add", "-A")
        self.git("commit", "-qm", msg)
        return self.git("rev-parse", "HEAD")

    def test_empty_diff_auto(self):
        self.assertEqual(P.classify(self.d, "main", "main", "pr"), ("auto", []))

    def test_only_branch_changes_count(self):
        self.branch("pr/x")
        self.write("docs/b.md", "b\n")
        h = self.commit("b")
        self.git("checkout", "-q", "main")
        self.write("AGENTS.md", "main 上的改動不算 PR diff\n")
        self.commit("main")
        self.assertEqual(P.classify(self.d, "main", h, "pr"), ("auto", []))

    def test_rename_out_of_sensitive_path_counts_old_path(self):
        self.branch("pr/r")
        self.git("mv", "scripts/merge-guard.sh", "scripts/renamed.sh")
        h = self.commit("rename")
        self.assertEqual(P.classify(self.d, "main", h, "pr"), ("user-merge", ["scripts/merge-guard.sh"]))

    def test_rename_into_sensitive_path(self):
        self.branch("pr/r2")
        self.git("mv", "docs/a.md", "AGENTS.md")
        h = self.commit("rename")
        self.assertEqual(P.classify(self.d, "main", h, "batch"), ("user-merge", ["AGENTS.md"]))

    def test_symlink_added_or_changed_is_user_merge(self):
        self.branch("pr/l")
        os.symlink("a.md", os.path.join(self.d, "docs/link.md"))
        h = self.commit("link")
        for kind in ("pr", "batch"):
            self.assertEqual(P.classify(self.d, "main", h, kind), ("user-merge", ["docs/link.md"]))
        os.remove(os.path.join(self.d, "docs/link.md"))
        os.symlink("../scripts/merge-guard.sh", os.path.join(self.d, "docs/link.md"))
        h2 = self.commit("retarget")
        self.assertEqual(P.classify(self.d, h, h2, "batch"), ("user-merge", ["docs/link.md"]))
        self.git("rm", "-q", "docs/link.md")
        h3 = self.commit("rm")
        self.assertEqual(P.classify(self.d, h2, h3, "batch"), ("auto", []), "刪除符號連結不算")

    def test_git_failure_raises_not_empty(self):
        with self.assertRaises(P.PolicyError):
            P.diff_entries(self.d, "main", "0" * 40)

    def test_path_with_space_and_cli(self):
        self.branch("pr/s")
        self.write("docs/my secret plan.md", "x\n")
        h = self.commit("s")
        self.assertEqual(P.classify(self.d, "main", h, "pr"), ("user-merge", ["docs/my secret plan.md"]))
        out = subprocess.run([sys.executable, "-I", str(PY / "pr_policy.py"), "classify", "--kind", "pr", "--repo", self.d, "main", h],
                             capture_output=True, text=True, env=ENV)
        self.assertEqual(out.stdout.strip().splitlines()[-1], "POLICY user-merge 1 docs/my secret plan.md")
        bad = subprocess.run([sys.executable, "-I", str(PY / "pr_policy.py"), "classify", "--kind", "pr", "--repo", self.d, "main", "nope"],
                             capture_output=True, text=True, env=ENV)
        self.assertEqual(bad.returncode, 2)
        self.assertTrue(bad.stdout.strip().splitlines()[-1].startswith("POLICY ERROR "))


if __name__ == "__main__":
    unittest.main()

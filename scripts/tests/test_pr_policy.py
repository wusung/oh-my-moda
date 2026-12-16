"""scripts/py/pr_policy.py 的 unittest（user-merge 分級，2026-12-12 只剩資源類／策略面；拋棄式 git repo fixture 驗 merge-base、空 diff、改名）。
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

    KINDS = ("pr", "batch", "task", "fix")

    def test_each_policy_entry(self):
        """2026-12-12：user-merge 只剩資源類／策略面（所有類別）。"""
        for p in [".github/workflows/ci.yml", ".github/CODEOWNERS", "scripts/hooks/git-guard.sh", "scripts/git-hooks/commit-msg",
                  "scripts/py/pr_policy.py", "scripts/cargo-limit.sh", "oh-my-moda/.cargo/config.toml", "oh-my-moda/rust-toolchain.toml",
                  ".claude/settings.json", ".claude/settings.local.json", "oh-my-moda/.claude/settings.json",
                  "AGENTS.md", "oh-my-moda/AGENTS.md", "CLAUDE.md", "oh-my-moda/CLAUDE.md",
                  ".gitattributes", "oh-my-moda/.gitmodules", "scripts/py/token_refresh.py"]:
            for kind in self.KINDS + ("push",):
                with self.subTest(p=p, kind=kind):
                    auto = kind == "pr" and p.startswith((".github/", "scripts/hooks/", "scripts/git-hooks/", "scripts/py/pr_policy.py"))
                    self.assertEqual(self.cls(p, kind), "auto" if auto else "user-merge")   # 2026-12-16：pr/* 防護／CI、合併策略改流程自動合併

    def test_process_paths_now_auto(self):
        """2026-12-12「開放自動合併」：流程腳本、skill、tasks、handoff、docs、README 改 auto；push 類別仍須走 PR。"""
        push_only = ["scripts/pr-merge.sh", "scripts/py/pr_merge.py", "scripts/py/pr_lib.py", "scripts/py/pr_pump.py", "scripts/py/x.py",
                     "scripts/review-start.sh", "scripts/push-remote.sh", "scripts/merge-guard.sh", "scripts/ci-result.sh", "scripts/pr-land.sh",
                     "scripts/lib-roles.sh", "scripts/lib-release.sh", "scripts/pump.sh", "tasks/coordinator.md",
                     ".claude/skills/oh-my-moda-workflow/reference/lifecycle.md", ".claude/agents/x.md"]
        free = ["scripts/release.sh", "scripts/foo.sh", "handoff/x.md", "handoff/PR-3-review.md", "docs/usage.md", "tasks/evidence-history.md",
                "README.md", "docs/a/b/README.md", "tools/x.sh", "oh-my-moda/docs/x.md", "scripts/hooksx/a.sh", ".githubx", "AGENTS.md.bak.txt"]
        for p in push_only + free:
            for kind in self.KINDS:
                with self.subTest(p=p, kind=kind):
                    self.assertEqual(self.cls(p, kind), "auto")
        for p in push_only:
            with self.subTest(p=p, kind="push"):
                self.assertEqual(self.cls(p, "push"), "user-merge")
        for p in free:
            with self.subTest(p=p, kind="push"):
                self.assertEqual(self.cls(p, "push"), "auto")

    def test_reason_labels(self):
        self.assertEqual(P.sensitive_reason("x/CLAUDE.md", "batch"), "規則文件")
        self.assertEqual(P.sensitive_reason("scripts/cargo-limit.sh", "task"), "資源上限（cargo-limit.sh）")
        self.assertEqual(P.sensitive_reason("tasks/coordinator.md", "push"), "流程腳本／規則（須走 PR）")
        self.assertIsNone(P.sensitive_reason("tasks/coordinator.md", "batch"))

    def test_task_fix_release_docs(self):
        """task／fix：basename next.md／changelog.md 仍 user-merge（出版文件只由 PM 寫）；其他類別不套。"""
        for p in ["docs/releases/next.md", "oh-my-moda/docs/releases/next.md", "oh-my-moda/docs/changelog.md", "CHANGELOG.md"]:
            for kind in ("task", "fix"):
                with self.subTest(p=p, kind=kind):
                    self.assertEqual(self.cls(p, kind), "user-merge")
            self.assertEqual(self.cls(p, "batch"), "auto")
        cls, hits = P.classify_paths(["oh-my-moda/crates/x/src/main.rs", "scripts/py/x.py", "docs/releases/next.md"], "task")
        self.assertEqual((cls, hits), ("user-merge", ["docs/releases/next.md"]))

    def test_secret_like_names(self):
        for p in ["docs/secret-notes.md", "scripts/Token_refresh.sh", "a/b/CREDENTIALS.txt", "x/api-key.md", "keys/apikey.txt",
                  "docs/monkey.md", "docs/KEYBOARD.md"]:   # key 不分大小寫子字串：寧可誤判也不漏
            for kind in self.KINDS:
                with self.subTest(p=p, kind=kind):
                    self.assertEqual(self.cls(p, kind), "user-merge")
        self.assertEqual(self.cls("keys/README", "batch"), "auto")   # 只看檔名，不看目錄名
        for kind in ("task", "fix"):   # 2026-12-16 #164：task／fix 的 .rs 原始碼不看檔名（max_tokens.rs、keys.rs）
            self.assertEqual(self.cls("oh-my-moda/crates/c/src/max_tokens.rs", kind), "auto")
            self.assertEqual(self.cls("oh-my-moda/docs/requirements/sa/REQ-015-max-tokens.md", kind), "auto")
            self.assertEqual(self.cls("oh-my-moda/crates/c/src/token.json", kind), "user-merge", "非 .rs／.md 照擋")
        self.assertEqual(self.cls("oh-my-moda/crates/c/src/max_tokens.rs", "batch"), "user-merge", "其他類別照舊")

    def test_path_class(self):
        """2026-12-12：USER＝路徑型 user-merge 清單（pr-land REQUIRES-USER 與分級一致）；其他沒有輸出。"""
        table = {
            "oh-my-moda/crates/a/src/x.rs": "CODE", "crates/x": "CODE", "a/b/Cargo.toml": "CODE", "Cargo.lock": "CODE", "tools/build.rs": "CODE",
            "scripts/hooks/a.sh": None, "scripts/git-hooks/pre-push": None, ".github/workflows/ci.yml": None,   # 2026-12-16 pr/* 自動
            ".claude/settings.json": "USER", "x/.claude/settings.local.json": "USER", "scripts/cargo-limit.sh": "USER",
            "scripts/py/pr_policy.py": None, "oh-my-moda/rust-toolchain.toml": "USER", "oh-my-moda/.cargo/config.toml": "USER",
            "AGENTS.md": "USER", "oh-my-moda/AGENTS.md": "USER", "CLAUDE.md": "USER", ".gitmodules": "USER",
            "scripts/lib-roles.sh": None, "scripts/push-remote.sh": None, "scripts/pr-land.sh": None, "scripts/pump.sh": None,
            "scripts/release.sh": None, "scripts/deploy-ommd.sh": None, "scripts/foo.sh": None, "scripts/py/pr_merge.py": None,
            ".claude/settingsx/y.json": None, ".claude/skills/s/SKILL.md": None, "tasks/coordinator.md": None, "docs/x.md": None,
            "README.md": None, "handoff/x.md": None,
        }
        for p, want in table.items():
            with self.subTest(p=p):
                self.assertEqual(P.path_class(p), want)

    def test_path_class_cli_nul(self):
        out = subprocess.run([sys.executable, "-I", str(PY / "pr_policy.py"), "path-class"], input=b"docs/a.md\0my file.rs\0README\0AGENTS.md\0",
                             capture_output=True, env=ENV).stdout.decode()
        self.assertEqual(out, "CODE\tmy file.rs\nUSER\tAGENTS.md\n")

    def test_code_only_sensitive_for_pr(self):
        for p in ["oh-my-moda/crates/x/src/main.rs", "oh-my-moda/Cargo.toml", "Cargo.lock", "tools/build.rs"]:
            with self.subTest(p=p):
                self.assertEqual(self.cls(p, "pr"), "user-merge")
                for kind in ("batch", "task", "fix"):
                    self.assertEqual(self.cls(p, kind), "auto")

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
        self.write("scripts/cargo-limit.sh", "x\n")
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
        self.git("mv", "scripts/cargo-limit.sh", "scripts/renamed.sh")
        h = self.commit("rename")
        self.assertEqual(P.classify(self.d, "main", h, "pr"), ("user-merge", ["scripts/cargo-limit.sh"]))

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
        os.symlink("../scripts/cargo-limit.sh", os.path.join(self.d, "docs/link.md"))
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

import io
import os
import subprocess
import sys
import tempfile
import unittest

sys.path.append(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "py"))
import push_policy  # noqa: E402

GENV = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@example.invalid", GIT_COMMITTER_NAME="t",
            GIT_COMMITTER_EMAIL="t@example.invalid", GIT_CONFIG_GLOBAL="/dev/null", GIT_CONFIG_NOSYSTEM="1")


class PushPolicy(unittest.TestCase):
    """push-remote.sh 推 main 前的敏感路徑檢查（使用者 2026-12-09）。"""

    def setUp(self):
        self.r = tempfile.mkdtemp()
        self.g("init", "-q", "-b", "main")
        self.commit({"README.md": "r\n"}, "base")
        self.g("branch", "origin-main")   # 模擬 refs/remotes/origin/main

    def g(self, *a):
        return subprocess.run(["git", "-C", self.r, *a], env=GENV, check=True, capture_output=True, text=True).stdout.strip()

    def commit(self, files, msg):
        for p, s in files.items():
            os.makedirs(os.path.dirname(os.path.join(self.r, p)) or self.r, exist_ok=True)
            with open(os.path.join(self.r, p), "w") as f:
                f.write(s)
        self.g("add", "-A")
        self.g("commit", "-qm", msg)

    def go(self, base="origin-main", head="main"):
        o = io.StringIO()
        rc = push_policy.main(["--repo", self.r, base, head], out=o)
        return rc, o.getvalue().strip().splitlines()

    def test_routine_role_commits_pass(self):
        # 推進器規則 11 交接單、PM changelog／backlog／出版計畫、platform 批次報告與 QA、release 紀錄、REQ
        self.commit({"handoff/ZT-1-lead.md": "x\n", "handoff/PR-3-review.md": "x\n"}, "handoff: 自動提交")
        self.commit({"docs/changelog.md": "x\n", "oh-my-moda/docs/requirements/backlog.md": "x\n", "docs/releases/next.md": "x\n"}, "pm")
        self.commit({"docs/batches/20261209-1.md": "x\n", "docs/qa/SA-1.md": "x\n", "docs/test-reports/SA-1.md": "x\n"}, "platform")
        self.commit({"docs/releases/v0.4.0-rc.1.md": "x\n", "DEPLOYMENTS.md": "x\n", "docs/usage.md": "x\n"}, "release")
        self.commit({"oh-my-moda/docs/requirements/sa/REQ-1-x.md": "x\n", "docs/coordination/done-audit.md": "x\n",
                     "oh-my-moda/docs/requirements/sa/REQ-181-apikey-helper.md": "x\n", "handoff/SA-078-keybindings-lead.md": "x\n"}, "sa")
        rc, out = self.go()
        self.assertEqual((rc, out[-1]), (0, "PUSHPOLICY OK 15"))

    def test_doc_exempt_only_md_in_doc_trees(self):
        for p in ("docs/api-token.txt", "scripts/token.sh", "oh-my-moda/crates/x/secret.md", "README-keys.md",
                  "docs/AGENTS.md", "handoff/x/CLAUDE.md"):   # 文件樹 .md 只豁免檔名規則，規則文件照擋
            self.g("reset", "-q", "--hard", "origin-main")
            self.commit({p: "x\n"}, p)
            self.assertEqual(self.go()[0], 1, p)

    def test_sensitive_denied_with_files(self):
        self.commit({"handoff/a.md": "x\n", ".claude/skills/x/SKILL.md": "x\n", "scripts/py/mod_x.py": "x\n", "AGENTS.md": "x\n"}, "mix")
        rc, out = self.go()
        self.assertEqual(rc, 1)
        self.assertTrue(out[-1].startswith("PUSHPOLICY DENY 敏感路徑須走 PR，由使用者合併：3 個（"), out[-1])
        for p in (".claude/skills/x/SKILL.md", "scripts/py/mod_x.py", "AGENTS.md"):
            self.assertIn(p, out[-1])
        self.assertIn("SENSITIVE scripts/py/mod_x.py\t流程腳本／規則（須走 PR）", out)
        self.assertNotIn("handoff/a.md", out[-1])

    def test_each_sensitive_class(self):
        for p in (".github/workflows/ci.yml", "scripts/hooks/x.sh", "scripts/lib-roles.sh", "scripts/push-remote.sh",
                  "tasks/coordinator.md", "x/CLAUDE.md", "docs/.claude/settings.json"):
            self.g("reset", "-q", "--hard", "origin-main")
            self.commit({p: "x\n"}, p)
            self.assertEqual(self.go()[0], 1, p)

    def test_symlink_denied(self):
        os.symlink("README.md", os.path.join(self.r, "docs-link"))
        self.g("add", "-A")
        self.g("commit", "-qm", "link")
        rc, out = self.go()
        self.assertEqual(rc, 1)
        self.assertIn("符號連結", "\n".join(out))

    def test_rename_old_path_counts(self):
        self.commit({"scripts/py/a.py": "x = 1\n"}, "add")
        self.g("branch", "-f", "origin-main", "main")
        self.g("mv", "scripts/py/a.py", "a.py")
        self.g("commit", "-qm", "mv")
        rc, out = self.go()
        self.assertEqual(rc, 1)
        self.assertIn("scripts/py/a.py", out[-1])

    def test_commits_already_on_origin_excluded(self):
        # 使用者在 GitHub 合併敏感 PR → 本機同步（merge commit）後只推本機新增的交接單：不擋
        self.g("checkout", "-q", "-b", "gh", "origin-main")
        self.commit({".claude/skills/x.md": "x\n", "scripts/pump.sh": "x\n"}, "PR merged on GitHub")
        self.g("branch", "-f", "origin-main", "gh")
        self.g("checkout", "-q", "main")
        self.commit({"handoff/b.md": "x\n"}, "local handoff")
        self.g("merge", "-q", "--no-edit", "origin-main")
        rc, out = self.go()
        self.assertEqual((rc, out[-1]), (0, "PUSHPOLICY OK 1"))

    def test_acceptance_script_name_exempt(self):
        # 2026-12-23 PUSH-POLICY-acceptance-name：驗收腳本樹的 .sh／.py 不套「憑證相關檔名」
        self.commit({"oh-my-moda/tests/acceptance/SA-210-tokens.sh": "x\n", "oh-my-moda/tests/acceptance/sub/api_key_check.py": "x\n"}, "qa")
        rc, out = self.go()
        self.assertEqual((rc, out[-1]), (0, "PUSHPOLICY OK 2"))

    def test_acceptance_exempt_scope(self):
        for p in ("scripts/SA-210-tokens.sh", "SA-210-tokens.sh", "oh-my-moda/tests/SA-210-tokens.sh",
                  "oh-my-moda/tests/acceptance/tokens.txt", "oh-my-moda/tests/acceptance/tokens.json",
                  "x/oh-my-moda/tests/acceptance/tokens.sh", "oh-my-moda/tests/acceptance/AGENTS.md"):
            self.g("reset", "-q", "--hard", "origin-main")
            self.commit({p: "x\n"}, p)
            self.assertEqual(self.go()[0], 1, p)

    def test_acceptance_symlink_still_denied(self):
        os.makedirs(os.path.join(self.r, "oh-my-moda/tests/acceptance"))
        os.symlink("../../../README.md", os.path.join(self.r, "oh-my-moda/tests/acceptance/SA-1-tokens.sh"))
        self.g("add", "-A")
        self.g("commit", "-qm", "link")
        rc, out = self.go()
        self.assertEqual(rc, 1)
        self.assertIn("SENSITIVE oh-my-moda/tests/acceptance/SA-1-tokens.sh\t符號連結（mode 120000）", out)

    def test_git_error_is_error_not_empty(self):
        rc, out = self.go(base="no-such-ref")
        self.assertEqual(rc, 2)
        self.assertTrue(out[-1].startswith("PUSHPOLICY ERROR"), out[-1])


HOOK = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "git-hooks", "pre-commit")


class StagedPreCommit(unittest.TestCase):
    """pre-commit（--staged）：主 tree 在 main 上 commit 時先跑推送檢查（2026-12-23）。"""

    def setUp(self):
        self.r = tempfile.mkdtemp()
        self.g("init", "-q", "-b", "main")
        self.write({"README.md": "r\n", "scripts/pump.sh": "a\n"})
        self.g("add", "-A")
        self.g("commit", "-qm", "base")
        self.g("update-ref", "refs/remotes/origin/main", "HEAD")

    def g(self, *a, check=True):
        return subprocess.run(["git", "-C", self.r, *a], env=GENV, check=check, capture_output=True, text=True)

    def write(self, files):
        for p, s in files.items():
            os.makedirs(os.path.dirname(os.path.join(self.r, p)) or self.r, exist_ok=True)
            with open(os.path.join(self.r, p), "w") as f:
                f.write(s)

    def staged(self, files):
        self.write(files)
        self.g("add", "-A")
        o = io.StringIO()
        rc = push_policy.main(["--repo", self.r, "--staged"], out=o)
        return rc, o.getvalue().strip().splitlines()

    def test_acceptance_token_name_ok_silent(self):
        self.assertEqual(self.staged({"oh-my-moda/tests/acceptance/SA-210-tokens.sh": "x\n", "handoff/a.md": "x\n"}), (0, []))

    def test_sensitive_denied(self):
        rc, out = self.staged({"scripts/SA-210-tokens.sh": "x\n", "handoff/a.md": "x\n"})
        self.assertEqual(rc, 1)
        self.assertIn("SENSITIVE scripts/SA-210-tokens.sh\t憑證相關檔名", out)
        self.assertTrue(out[-1].startswith("PUSHPOLICY DENY 敏感路徑須走 PR"), out[-1])
        self.assertTrue(any(x.startswith("pre-commit:") for x in out))

    def test_not_main_branch_skipped(self):
        self.g("checkout", "-q", "-b", "pr/x")
        self.assertEqual(self.staged({"scripts/py/a.py": "x\n"}), (0, []))

    def test_no_origin_ref_skipped(self):
        self.g("update-ref", "-d", "refs/remotes/origin/main")
        self.assertEqual(self.staged({"scripts/py/a.py": "x\n"}), (0, []))

    def test_content_equal_to_origin_not_counted(self):
        # 同步 origin 解衝突時，帶進來的檔案與 origin/main 相同 → 不擋；只算這次 commit 的改動
        self.g("checkout", "-q", "-b", "gh")
        self.write({"scripts/pump.sh": "b\n"})
        self.g("commit", "-qam", "PR merged on GitHub")
        self.g("update-ref", "refs/remotes/origin/main", "HEAD")
        self.g("checkout", "-q", "main")
        self.assertEqual(self.staged({"scripts/pump.sh": "b\n", "handoff/c.md": "x\n"}), (0, []))

    def test_hook_blocks_commit(self):
        os.symlink(os.path.abspath(HOOK), os.path.join(self.r, ".git", "hooks", "pre-commit"))
        self.write({"scripts/SA-1-tokens.sh": "x\n"})
        self.g("add", "-A")
        p = self.g("commit", "-qm", "bad", check=False)
        self.assertNotEqual(p.returncode, 0)
        self.assertIn("PUSHPOLICY DENY", p.stderr)
        self.g("reset", "-q", "--hard", "HEAD")
        self.g("clean", "-qfd")
        self.write({"oh-my-moda/tests/acceptance/SA-1-tokens.py": "x = 1\n"})
        self.g("add", "-A")
        p = self.g("commit", "-qm", "ok", check=False)
        self.assertEqual(p.returncode, 0, p.stderr)


if __name__ == "__main__":
    unittest.main()

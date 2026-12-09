import io
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "py"))
import codemod  # noqa: E402
from codemod import Create, Replace, run  # noqa: E402


class T(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()
        self.w("a.py", "def f():\n    return 1\n")
        self.w("b.json", '{"x": 1}\n')

    def w(self, p, s):
        with open(os.path.join(self.d, p), "w", encoding="utf-8") as f:
            f.write(s)

    def r(self, p):
        return open(os.path.join(self.d, p), encoding="utf-8").read()

    def go(self, ops):
        o = io.StringIO()
        rc = run(ops, root=self.d, out=o)
        return rc, o.getvalue().strip().splitlines()[-1]

    def test_ok(self):
        rc, last = self.go([Replace("a.py", "return 1", "return 2"), Create("c.py", "x = 1\n")])
        self.assertEqual((rc, last), (0, "CODEMOD OK 2"))
        self.assertIn("return 2", self.r("a.py"))

    def test_anchor_count_mismatch_writes_nothing(self):
        rc, last = self.go([Replace("b.json", '"x": 1', '"x": 2'), Replace("a.py", "nope", "x")])
        self.assertEqual(rc, 1)
        self.assertTrue(last.startswith("CODEMOD FAIL a.py 錨點出現 0 次"))
        self.assertEqual(self.r("b.json"), '{"x": 1}\n')  # 全有或全無：前一個 Replace 也沒寫

    def test_duplicate_anchor_needs_count(self):
        self.w("d.py", "x = 1\nx = 1\n")
        self.assertEqual(self.go([Replace("d.py", "x = 1", "x = 2")])[0], 1)
        self.assertEqual(self.go([Replace("d.py", "x = 1", "x = 2", count=2)])[0], 0)

    def test_syntax_error_rolls_back_all(self):
        rc, last = self.go([Replace("b.json", '"x": 1', '"x": 2'), Replace("a.py", "return 1", "return (")])
        self.assertEqual(rc, 1)
        self.assertIn("語法錯誤", last)
        self.assertEqual(self.r("b.json"), '{"x": 1}\n')
        self.assertIn("return 1", self.r("a.py"))

    def test_create_existing_refused(self):
        self.assertEqual(self.go([Create("a.py", "x")])[0], 1)

    def test_create_rolled_back_on_failure(self):
        rc, _ = self.go([Create("new.json", "{bad")])
        self.assertEqual(rc, 1)
        self.assertFalse(os.path.exists(os.path.join(self.d, "new.json")))

    def _rustfmt_env(self, body, where):
        """暫時改 PATH／HOME／codemod.HOME；where＝path|home|main|none：假 rustfmt（內容 body）放哪裡。"""
        base = tempfile.mkdtemp()
        dirs = {"path": base + "/bin", "home": base + "/h/.cargo/bin", "main": base + "/u/.cargo/bin"}
        for d in dirs.values():
            os.makedirs(d)
        if where in dirs:
            with open(dirs[where] + "/rustfmt", "w") as f:
                f.write("#!/bin/sh\n" + body)
            os.chmod(dirs[where] + "/rustfmt", 0o755)
        saved = (os.environ.get("PATH"), os.environ.get("HOME"), codemod.HOME)
        os.environ["PATH"], os.environ["HOME"], codemod.HOME = dirs["path"] + ":/usr/bin:/bin", base + "/h", base + "/u"
        if where == "none" and shutil.which("rustfmt"):
            self.skipTest("系統 PATH 有 rustfmt")

        def restore():
            for k, v in (("PATH", saved[0]), ("HOME", saved[1])):
                if v is None:
                    os.environ.pop(k, None)
                else:
                    os.environ[k] = v
            codemod.HOME = saved[2]
        self.addCleanup(restore)

    def test_rs_without_rustfmt_fails(self):
        self._rustfmt_env("", "none")
        rc, last = self.go([Create("x.rs", "fn a() {}\n")])
        self.assertEqual(rc, 1)
        self.assertIn("找不到 rustfmt，無法檢查 .rs 語法", last)
        self.assertFalse(os.path.exists(os.path.join(self.d, "x.rs")))

    def test_rustfmt_search_order(self):
        for where in ("path", "home", "main"):
            self._rustfmt_env("exit 0\n", where)
            self.assertTrue(codemod.find_rustfmt().endswith("/rustfmt"), where)
            self.assertIn({"path": "/bin/", "home": "/h/.cargo/", "main": "/u/.cargo/"}[where], codemod.find_rustfmt())

    def test_rustfmt_error_fails(self):
        self._rustfmt_env("echo 'error: expected one of' >&2\nexit 1\n", "path")
        rc, last = self.go([Create("y.rs", "fn a( {\n")])
        self.assertEqual(rc, 1)
        self.assertIn("error: expected", last)
        self._rustfmt_env("exit 0\n", "path")
        self.assertEqual(self.go([Create("z.rs", "fn a() {}\n")])[0], 0)

    def test_sh_syntax(self):
        self.w("s.sh", "echo hi\n")
        self.assertEqual(self.go([Replace("s.sh", "echo hi", "if then")])[0], 1)
        self.assertEqual(self.r("s.sh"), "echo hi\n")

    def test_md_traps(self):
        self.w("u.md", "### 標題\n" + "說明文字。" * 100 + "\n")
        for bad in ["$(cat /tmp/x)", "第一行\\n第二行"]:
            rc, last = self.go([Replace("u.md", "### 標題", "### 標題 " + bad)])
            self.assertEqual(rc, 1, bad)
            self.assertIn("CODEMOD FAIL", last)
        self.assertNotIn("$(cat", self.r("u.md"))

    def test_md_wipe_detected(self):
        body = "說明文字。" * 100
        self.w("v.md", "### A\n" + body + "\n")
        rc, last = self.go([Replace("v.md", body, "x")])
        self.assertEqual(rc, 1)
        self.assertIn("疑似被清空", last)
        self.assertEqual(self.go([Create("v.md", "x\n", overwrite=True)])[0], 0)

    def test_sequential_replaces_see_previous(self):
        rc, _ = self.go([Replace("a.py", "return 1", "return 2"), Replace("a.py", "return 2", "return 3")])
        self.assertEqual(rc, 0)
        self.assertIn("return 3", self.r("a.py"))


AGENT = {"ANTHROPIC_BASE_URL": "http://127.0.0.1:4000"}
LIB_BATCH = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib-batch.sh")


class Guard(unittest.TestCase):
    """路徑防護（2026-12-09 審查）：HOME／MAIN 指向暫存目錄。"""

    def setUp(self):
        self.t = os.path.realpath(tempfile.mkdtemp())
        self.home, self.main = self.t + "/home", self.t + "/home/Workspace/oh-my-moda"
        self.wt = self.main + "-wt"
        os.makedirs(self.main)
        genv = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@example.invalid", GIT_COMMITTER_NAME="t",
                    GIT_COMMITTER_EMAIL="t@example.invalid", GIT_CONFIG_GLOBAL="/dev/null", GIT_CONFIG_NOSYSTEM="1")

        def g(*a, cwd=self.main):
            subprocess.run(["git", *a], cwd=cwd, env=genv, check=True, capture_output=True)
        g("init", "-q", "-b", "main")
        with open(self.main + "/README.md", "w") as f:
            f.write("r\n")
        g("add", "-A")
        g("commit", "-qm", "base")
        # 主 repo 的 worktree：oh-my-moda-wt 底下兩個、scratchpad 一個（wt-pr-x）；另一個無關 repo
        for name, path in (("changelog-abc", self.wt + "/changelog-abc"), ("ZT-1-swe-1", self.wt + "/ZT-1-swe-1"),
                           ("pr/x", self.t + "/scratch/wt-pr-x")):
            g("worktree", "add", "-q", "-b", name, path, "main")
        os.makedirs(self.t + "/other")
        g("init", "-q", "-b", "main", cwd=self.t + "/other")
        os.makedirs(self.main + "/handoff")
        self.saved = (codemod.HOME, codemod.MAIN)
        codemod.HOME, codemod.MAIN = self.home, self.main

    def tearDown(self):
        codemod.HOME, codemod.MAIN = self.saved
        for dp, dn, _ in os.walk(self.t):
            for d in dn:
                os.chmod(os.path.join(dp, d), 0o755)
        shutil.rmtree(self.t)

    def go(self, ops, root, env=None):
        o = io.StringIO()
        rc = run(ops, root=root, out=o, env={} if env is None else env)
        return rc, o.getvalue().strip().splitlines()[-1]

    def assertFail(self, ops, root, env=None, has=""):
        rc, last = self.go(ops, root, env)
        self.assertEqual(rc, 1, last)
        self.assertTrue(last.startswith("CODEMOD FAIL"), last)
        self.assertIn(has, last)

    def assertOk(self, ops, root, env=None):
        rc, last = self.go(ops, root, env)
        self.assertEqual((rc, last.split()[:2]), (0, ["CODEMOD", "OK"]), last)

    # ── 逃出 root ──
    def test_escape_dotdot(self):
        root = self.wt + "/ZT-1-swe-1"
        self.assertFail([Create("../out/esc.txt", "x")], root, has="不在 root")
        self.assertFalse(os.path.exists(self.wt + "/out"))

    def test_escape_absolute(self):
        self.assertFail([Create(self.t + "/abs.txt", "x")], self.wt + "/ZT-1-swe-1", has="不在 root")
        self.assertFalse(os.path.exists(self.t + "/abs.txt"))

    def test_escape_symlink(self):
        root = self.wt + "/ZT-1-swe-1"
        os.symlink(self.t, root + "/link")
        self.assertFail([Create("link/s.txt", "x")], root, has="不在 root")
        self.assertFalse(os.path.exists(self.t + "/s.txt"))

    def test_root_symlink_itself_ok(self):
        os.symlink(self.wt + "/ZT-1-swe-1", self.t + "/rootlink")
        self.assertOk([Create("ok.txt", "x\n")], self.t + "/rootlink")

    # ── 受保護路徑 ──
    def test_cred_always_refused(self):
        for p in (".config/gh/hosts.yml", ".config/claude-oauth/t.json", ".config/litellm-moda/master_key"):
            self.assertFail([Create(p, "x")], self.home, env={}, has="憑證")

    def test_guard_main_tree_all_sessions(self):
        for p in ("scripts/hooks/x.sh", "scripts/git-hooks/pre-push", ".github/workflows/ci.yml",
                  "oh-my-moda/rust-toolchain.toml", "oh-my-moda/.cargo/config.toml"):
            self.assertFail([Create(p, "x")], self.main, env=AGENT, has="防護與建置設定")
        self.assertFail([Create("scripts/hooks/x.txt", "x\n")], self.main, env={}, has="防護與建置設定")   # coordinator 也受限
        self.assertOk([Create("scripts/hooks/y.txt", "x\n")], self.wt + "/ZT-1-swe-1", env=AGENT)  # worktree 不受限

    def test_state_dirs(self):
        for s in ("pr-approved/PR-1", "release/hold"):
            self.assertFail([Create(".local/state/oh-my-moda/" + s, "x")], self.home, env=AGENT, has="只由腳本寫入")

    def test_main_tree_code(self):
        for p in ("oh-my-moda/crates/a/src/x.rs", "Cargo.toml", "tools/build.rs", "crates/z/README.md"):
            self.assertFail([Create(p, "x")], self.main, env=AGENT, has="主 tree 的程式碼")
        self.assertOk([Create("oh-my-moda/crates/a/src/lib.txt", "x\n")], self.wt + "/ZT-1-swe-1", env=AGENT)
        self.assertOk([Create("docs/a.md", "x\n")], self.main, env=AGENT)

    def test_changelog_pm_in_changelog_worktree_only(self):
        cl = self.wt + "/changelog-abc"
        self.assertOk([Create("docs/changelog.md", "x\n")], cl, env=dict(AGENT, OMMD_AGENT_ROLE="pm"))
        self.assertFail([Create("docs/changelog.md", "y\n", overwrite=True)], cl, env=dict(AGENT, OMMD_AGENT_ROLE="lead"), has="changelog")
        self.assertFail([Create("docs/changelog.md", "x\n")], self.main, env=dict(AGENT, OMMD_AGENT_ROLE="pm"), has="changelog")
        self.assertFail([Create("oh-my-moda/docs/CHANGELOG.md", "x\n")], self.wt + "/ZT-1-swe-1", env=AGENT, has="changelog")

    def test_next_md_pm_only(self):
        self.assertFail([Create("docs/releases/next.md", "x\n")], self.main, env=dict(AGENT, OMMD_AGENT_ROLE="lead"), has="出版計畫")
        self.assertOk([Create("docs/releases/next.md", "x\n")], self.main, env=dict(AGENT, OMMD_AGENT_ROLE="pm"))

    def test_review_files_review_only(self):
        for p in ("handoff/PR-3-review.md", "docs/coordination/.review-started"):
            self.assertFail([Create(p, "x\n")], self.main, env=AGENT, has="review")
            self.assertOk([Create(p, "x\n")], self.main, env=dict(AGENT, OMMD_AGENT_ROLE="review"))
        self.assertOk([Create("handoff/PR-3-other.md", "x\n")], self.main, env=AGENT)

    def test_worktree_outside_wt_dir_is_repo(self):
        sx = self.t + "/scratch/wt-pr-x"
        self.assertFail([Create("docs/changelog.md", "x\n")], sx, env=AGENT, has="changelog")
        self.assertFail([Create("new/dir/docs/releases/next.md", "x\n")], sx, env=AGENT, has="出版計畫")  # 目錄不存在 → 往上找
        self.assertOk([Create("oh-my-moda/crates/a/x.txt", "a\n")], sx, env=AGENT)   # worktree 不是主 tree，程式碼可改（不用 .rs：不依賴 rustfmt）

    def test_unrelated_repo_not_restricted(self):
        self.assertOk([Create("docs/changelog.md", "x\n"), Create("handoff/PR-1-review.md", "x\n")], self.t + "/other", env=AGENT)

    def test_main_git_dir_refused(self):
        self.assertFail([Create(".git/hooks/pre-commit", "x")], self.main, env=AGENT, has=".git")

    def test_string_concat_review_file(self):
        self.assertFail([Create("handoff/PR-5-" + "review.md", "x\n")], self.main, env=AGENT, has="只准 review")
        self.assertFail([Create("handoff/../handoff/./PR-5-review.md", "x\n")], self.main, env=AGENT, has="只准 review")

    def test_role_from_herdr_tab(self):
        b = self.t + "/bin"
        os.makedirs(b)
        with open(b + "/herdr", "w") as f:
            f.write('#!/bin/sh\necho \'{"result":{"tabs":[{"tab_id":"wD:t2","label":"pm"},{"tab_id":"wD:t1","label":"lead"}]}}\'\n')
        os.chmod(b + "/herdr", 0o755)
        old = os.environ.get("PATH", "")
        os.environ["PATH"] = b + ":" + old
        try:
            self.assertEqual(codemod.agent_role({"HERDR_TAB_ID": "wD:t2"}), "pm")
            self.assertEqual(codemod.agent_role({"HERDR_TAB_ID": "wD:t9"}), "")
            self.assertEqual(codemod.agent_role({"HERDR_TAB_ID": "wD:t2", "OMMD_AGENT_ROLE": "review"}), "review")
            self.assertOk([Create("docs/releases/next.md", "x\n")], self.main, env=dict(AGENT, HERDR_TAB_ID="wD:t2"))
            self.assertFail([Create("handoff/PR-1-review.md", "x\n")], self.main, env=dict(AGENT, HERDR_TAB_ID="wD:t1"))
        finally:
            os.environ["PATH"] = old

    def test_coordinator_session_enforced(self):
        """非 agent 工作階段（coordinator）：主 tree 程式碼／防護、角色限制檔一律拒寫；交接單與 worktree 照常可寫（使用者 2026-12-09）。"""
        coord = {"ANTHROPIC_BASE_URL": "https://api.anthropic.com"}
        self.assertFail([Create("Cargo.lock", "x")], self.main, env=coord, has="程式碼")
        self.assertFail([Create("docs/changelog.md", "x\n")], self.wt + "/changelog-abc", env=coord, has="changelog 只准 PM")
        self.assertFail([Create("docs/releases/next.md", "x\n")], self.main, env=coord, has="出版計畫")
        self.assertFail([Create("handoff/PR-9-review.md", "x\n")], self.main, env=coord, has="只准 review")
        self.assertFail([Create(".local/state/oh-my-moda/release/hold", "x")], self.home, env=coord, has="只由腳本寫入")
        self.assertOk([Create("handoff/X-1-lead.md", "x\n")], self.main, env=coord)
        self.assertOk([Create("oh-my-moda/crates/a/y.txt", "x\n")], self.wt + "/ZT-1-swe-1", env=coord)
        self.assertOk([Create("docs/changelog.md", "x\n")], self.wt + "/changelog-abc", env=dict(coord, OMMD_AGENT_ROLE="pm"))


class Robust(unittest.TestCase):
    """寫入可靠性（2026-12-09 審查）。"""
    setUp, w, r, go = T.setUp, T.w, T.r, T.go

    def test_same_file_two_spellings_merge(self):
        rc, _ = self.go([Replace("a.py", "return 1", "return 2"), Replace("./a.py", "return 2", "return 3")])
        self.assertEqual(rc, 0)
        self.assertIn("return 3", self.r("a.py"))

    def test_oserror_rolls_back(self):
        os.makedirs(os.path.join(self.d, "ro"))
        self.w("ro/z.txt", "z\n")
        os.chmod(os.path.join(self.d, "ro"), 0o555)
        try:
            rc, last = self.go([Replace("a.py", "return 1", "return 2"), Replace("ro/z.txt", "z", "y")])
        finally:
            os.chmod(os.path.join(self.d, "ro"), 0o755)
        self.assertEqual(rc, 1)
        self.assertTrue(last.startswith("CODEMOD FAIL"), last)
        self.assertIn("return 1", self.r("a.py"))
        self.assertEqual(self.r("ro/z.txt"), "z\n")

    def test_crlf_preserved(self):
        p = os.path.join(self.d, "c.txt")
        with open(p, "wb") as f:
            f.write(b"a\r\nb\r\n")
        self.assertEqual(self.go([Replace("c.txt", "a\r\n", "c\r\n")])[0], 0)
        with open(p, "rb") as f:
            self.assertEqual(f.read(), b"c\r\nb\r\n")

    def test_mode_kept_and_no_temp_left(self):
        self.w("s.sh", "echo hi\n")
        os.chmod(os.path.join(self.d, "s.sh"), 0o755)
        self.assertEqual(self.go([Replace("s.sh", "hi", "yo"), Create("n.txt", "x\n")])[0], 0)
        self.assertEqual(os.stat(os.path.join(self.d, "s.sh")).st_mode & 0o777, 0o755)
        um = os.umask(0)
        os.umask(um)
        self.assertEqual(os.stat(os.path.join(self.d, "n.txt")).st_mode & 0o777, 0o666 & ~um)
        self.assertEqual([f for f in os.listdir(self.d) if f.startswith(".codemod-")], [])

    def test_rollback_removes_new_dirs(self):
        rc, _ = self.go([Create("nd/sub/x.json", "{bad")])
        self.assertEqual(rc, 1)
        self.assertFalse(os.path.exists(os.path.join(self.d, "nd")))

    def test_binary_file_fails_cleanly(self):
        with open(os.path.join(self.d, "bin.dat"), "wb") as f:
            f.write(b"\xff\xfe\x00\x81")
        rc, last = self.go([Replace("bin.dat", "x", "y")])
        self.assertEqual(rc, 1)
        self.assertIn("不是 UTF-8", last)


class CodePathParity(unittest.TestCase):
    """codemod.is_code_path 與 lib-batch.sh is_code_path 必須一致（兩張 PR 合入後收斂到 pr_policy.is_code_path）。"""

    def test_parity_with_bash(self):
        paths = ["crates/a/x.txt", "oh-my-moda/crates/a/src/main.rs", "oh-my-moda-skills/crates/y/a.txt", "Cargo.toml", "Cargo.lock",
                 "oh-my-moda/Cargo.lock", "tools/build.rs", "scripts/x.rs", "docs/x.md", "scripts/hooks/a.sh", "mycrates/a.txt",
                 "crates", "a/crates", "Cargo.toml.bak", "x.rsx", "README.md", "oh-my-moda/docs/requirements/backlog.md", "xCargo.toml"]
        script = '. "$1"; shift; for p in "$@"; do if is_code_path "$p"; then echo 1; else echo 0; fi; done'
        out = subprocess.run(["bash", "-c", script, "_", LIB_BATCH, *paths], capture_output=True, text=True, check=True).stdout.split()
        self.assertEqual(out, ["1" if codemod.is_code_path(p) else "0" for p in paths])


if __name__ == "__main__":
    unittest.main()

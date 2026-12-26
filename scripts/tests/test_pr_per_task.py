"""PR-PER-TASK（swe 的 task／fix PR）單元測試：分級（白名單）、merge-guard（task_guard.py，含 fix 規則 4）、本機 main 同步、衝突路由與收尾推送（pr_pump.scan）、
task_pr.py 開 PR（body-file 位置、同 head 重推、B10 不覆寫、遠端重建等舊 PR 關閉）、積存合併單轉換（migrate_merge_tickets.py）、
main 上的任務合併分類（main_merges.py）。gh、herdr、gitleaks、push-remote.sh、ci-result.sh 一律用假的。pr_merge.py 的 task 流程見 test_task_merge.py。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import contextlib
import io
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import main_merges  # noqa: E402
import migrate_merge_tickets as MG  # noqa: E402
import pr_lib as L  # noqa: E402
import pr_policy as P  # noqa: E402
import pr_pump  # noqa: E402
import task_guard as G  # noqa: E402
import task_pr  # noqa: E402

ENV = {"GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
       "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid"}
H1 = "a" * 40
H2 = "b" * 40


class Repo(unittest.TestCase):
    """拋棄式 git repo（main 一個 commit：oh-my-moda/crates/x/src/lib.rs 200 行）。"""
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name).resolve() / "repo"
        self.root.mkdir()
        self._env = {k: os.environ.get(k) for k in [*ENV, "PATH", L.TEST_ROOT_ENV, "PR_GH_LOGIN", "PRLAND_REPO", "TASKPR_CLOSE_WAIT", "CI_STUB",
                                                     "HERDR_PANE_ID", "ANTHROPIC_BASE_URL", "OMMD_BASE_URL"]}
        os.environ.update(ENV)
        for k in ("HERDR_PANE_ID", "ANTHROPIC_BASE_URL", "OMMD_BASE_URL", L.TEST_ROOT_ENV):
            os.environ.pop(k, None)
        L._CACHE.clear()
        self.git("init", "-q", "-b", "main")
        self.write("oh-my-moda/crates/x/src/lib.rs", "".join(f"// {i}\n" for i in range(200)))
        self.write(".gitignore", "docs/coordination/\n")
        self.commit("base")
        self.ctx = L.Ctx(self.root)
        self.ctx.handoff.mkdir(exist_ok=True)
        self.ctx.coord.mkdir(parents=True, exist_ok=True)

    def tearDown(self):
        for k, v in self._env.items():
            if v is None:
                os.environ.pop(k, None)
            else:
                os.environ[k] = v
        L._CACHE.clear()
        self.tmp.cleanup()

    def git(self, *a, cwd=None):
        return subprocess.run(["git", "-C", str(cwd or self.root), *a], capture_output=True, text=True, check=True).stdout.strip()

    def write(self, rel, text, base=None):
        p = pathlib.Path(base or self.root) / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")
        return p

    def commit(self, msg, cwd=None):
        self.git("add", "-A", cwd=cwd)
        self.git("commit", "-qm", msg, cwd=cwd)
        return self.git("rev-parse", "HEAD", cwd=cwd)

    def branch(self, name, files, msg=None):
        """從 main 開分支（worktree 在 <tmp>/wt/<name>，同 oh-my-moda-wt/<分支> 慣例），寫 files（路徑 → 內容；None＝刪除）並 commit。"""
        w = pathlib.Path(self.tmp.name).resolve() / "wt" / name
        self.git("worktree", "add", "-q", "-b", name, str(w), "main")
        for rel, text in files.items():
            if text is None:
                (w / rel).unlink()
            else:
                self.write(rel, text, base=w)
        return w, self.commit(msg or f"{name}: x", cwd=w)

    def fakebin(self, name, body):
        d = pathlib.Path(self.tmp.name) / "bin"
        d.mkdir(exist_ok=True)
        f = d / name
        f.write_text("#!/usr/bin/env bash\n" + body + "\n")
        f.chmod(0o755)
        if not os.environ.get("PATH", "").startswith(str(d)):
            os.environ["PATH"] = f"{d}:{os.environ.get('PATH', '')}"
        return d

    def age(self, p, sec):
        t = time.time() - sec
        os.utime(p, (t, t))


class Kinds(unittest.TestCase):
    def test_task_branch(self):
        for b in ["SA-200-swe-1121", "D-15-x", "SA-204b-swe-3", "BOOT-4-a.b_c"]:
            with self.subTest(b=b):
                self.assertTrue(L.is_task_branch(b))
                self.assertEqual(L.branch_kind(b), "task")
                self.assertEqual(L.push_kind(b), "PR")
        for b in ["SA-200", "SA-200-swe-ommd", "pr/x", "batch-20261209-1200", "RELEASE-v0.2.0-x", "FIX-CI-MAIN-001-coord",
                  "DEVELOP-REGRESS-37237a7-x", "sa-1-x", "SA-1-a/b", "SA-1-" + "x" * 81, "", "SA-1-backport-v0.2.0",
                  "REGRESS-1234567-x", "REGRESS-37237a7-x", "INTEGRATE-41-x", "FIX-1-x", "DEVELOP-1-x"]:
            with self.subTest(b=b):
                self.assertFalse(L.is_task_branch(b))
        self.assertEqual(L.task_id("SA-204b-swe-3"), "SA-204b")
        # Task ID 本身含 -swe-：只去結尾 -(rel-)swe-<數字> 一段（2026-12-13 swe-20261291）
        self.assertEqual(L.task_id("SA-206-swe-ommd-task-mismatch-defect-swe-20261291"), "SA-206-swe-ommd-task-mismatch-defect")
        self.assertEqual(L.task_id("SA-206-swe-1197"), "SA-206")
        self.assertEqual(L.task_id("SA-9-rel-swe-3"), "SA-9")
        self.assertEqual(L.task_id("SA-200-coord"), "SA-200")
        self.assertEqual(L.task_id("SA-206-swe-ommd"), "SA-206")
        self.assertEqual(L.task_id("swe-1"), "")
        self.assertEqual(L.branch_kind("pr/x"), "pr")
        self.assertEqual(L.branch_kind("batch-20261209-1200"), "batch")
        self.assertEqual(L.review_fmt("task"), L.review_fmt("batch"))

    def test_fix_branch_and_push_kind(self):
        """A5：出版線修正分支（RELEASE-v*／REGRESS-*／INTEGRATE-*／FIX-*／DEVELOP-*）是 fix，不是 task；REGRESS 不依 hash 長相而異；backport 兩者皆非。"""
        for b in ["RELEASE-v0.2.0-x", "REGRESS-1234567-x", "REGRESS-37237a7-x", "INTEGRATE-a41b55d-x", "FIX-CI-MAIN-001-coord", "DEVELOP-REGRESS-37237a7-x"]:
            with self.subTest(b=b):
                self.assertTrue(L.is_fix_branch(b))
                self.assertEqual(L.branch_kind(b), "fix")
                self.assertEqual(L.task_rid(b), b)
                self.assertEqual(L.push_kind(b), "PR")
        for b in ["RELEASE-v0.2-x", "REGRESS-", "SA-1-backport-v0.2.0", "RELEASE-v0.2.0-backport-v0.1.0", "pr/x", "SA-1-swe-1"]:
            with self.subTest(b=b):
                self.assertFalse(L.is_fix_branch(b))
        self.assertEqual(L.branch_kind("SA-1-backport-v0.2.0"), "")
        self.assertEqual(L.push_kind("SA-1-backport-v0.2.0"), "批次")
        self.assertEqual(L.push_kind("release/v1.2.3"), "出版")
        self.assertEqual(L.push_kind("hotfix/v1.2.3"), "出版")
        self.assertEqual(L.push_kind("batch-20261209-1200"), "批次")
        self.assertEqual(L.push_kind("SA-1-swe-ommd"), "批次")
        self.assertEqual(L.task_rid("SA-204b-swe-3"), "SA-204b")
        r = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "pr_lib.py"), "push-kind", "SA-1-swe-2"], capture_output=True, text=True)
        self.assertEqual(r.stdout.strip(), "PR")

    def test_policy_task_fix(self):
        """2026-12-12（取代 A1／C1 白名單）：task／fix 只有資源類／策略面清單與 next.md／changelog.md 是 user-merge，其他 auto。"""
        for kind in ("task", "fix"):
            for p in ["oh-my-moda/crates/x/src/main.rs", "oh-my-moda/Cargo.toml", "oh-my-moda/Cargo.lock", "oh-my-moda/docs/a.md",
                      "oh-my-moda/docs/requirements/backlog.md", "README.md", "docs/usage.md", "scripts/release.sh", "scripts/ci-changes.sh",
                      "oh-my-moda/build.rs", "scripts/py/pr_merge.py", "handoff/x.md", ".claude/skills/x/SKILL.md", "tasks/coordinator.md"]:
                with self.subTest(kind=kind, p=p):
                    self.assertEqual(P.classify_paths([p], kind)[0], "auto")
            for p in ["docs/releases/next.md", "oh-my-moda/docs/releases/next.md", "oh-my-moda/docs/changelog.md", "oh-my-moda/.cargo/config.toml",
                      ".github/workflows/ci.yml", "AGENTS.md", "scripts/hooks/git-guard.sh", "x/api-key.md", "scripts/py/pr_policy.py",
                      "scripts/cargo-limit.sh", ".claude/settings.json"]:
                with self.subTest(kind=kind, p=p):
                    self.assertEqual(P.classify_paths([p], kind)[0], "user-merge")
            cls, hits = P.classify_paths(["oh-my-moda/crates/x/src/main.rs", "scripts/py/pr_policy.py"], kind)
            self.assertEqual((cls, hits), ("user-merge", ["scripts/py/pr_policy.py"]))
        self.assertEqual(P.classify_paths(["oh-my-moda/crates/x/src/main.rs"], "pr")[0], "user-merge")   # pr/* 仍不得含程式碼
        self.assertEqual(P.classify_paths(["docs/usage.md"], "batch")[0], "auto")
        with self.assertRaises(ValueError):
            P.classify_paths(["a"], "bogus")


class Guard(Repo):
    def guard(self, head, body="", lint=False, fix=False):
        return G.check(str(self.root), "main", head, body, lint=lint, fix=fix)[0]

    def test_code_change_passes(self):
        _, h = self.branch("SA-1-a", {"oh-my-moda/crates/x/src/new.rs": "fn a() {}\n"})
        self.assertEqual(self.guard(h), [])

    def test_stray_rs(self):
        _, h = self.branch("SA-2-a", {"oh-my-moda/main.rs": "fn main() {}\n", "oh-my-moda/crates/x/src/b.rs": "\n"})
        f = self.guard(h)
        self.assertEqual(len(f), 1)
        self.assertIn("crates/ 外的 .rs", f[0])
        self.assertIn("oh-my-moda/main.rs", f[0])

    def test_nested_crates_ok_and_deleted_stray_ok(self):
        self.write("oh-my-moda/old.rs", "x\n")
        self.commit("stray")
        _, h = self.branch("SA-3-a", {"oh-my-moda/oh-my-moda/crates/y/src/a.rs": "\n", "oh-my-moda/old.rs": None})
        f = self.guard(h)   # 巢狀 crates 的 .rs 不算 stray；但規則 2 只認 <RS>/crates（同 merge-guard.sh）
        self.assertEqual(len(f), 1)
        self.assertIn("crates/ 沒有任何改動", f[0])

    def test_handoff_change_rejected(self):
        """task PR 改 handoff/ → FAIL（2026-12-15 #160 帶入交接單舊版，本機 main 無法同步）。"""
        _, h = self.branch("SA-4-h", {"docs/x.md": "doc\n", "handoff/SA-4-merge-platform.md": "old\n"})
        f = self.guard(h, "**純文件：** 是\n")
        self.assertTrue(f and "不得改 handoff/" in f[0], f)
        self.git("checkout", "-q", "main")
        self.write("handoff/SA-4-merge-platform.md", "old\n")
        self.commit("主 tree 交接單同內容")
        self.assertEqual(self.guard(h, "**純文件：** 是\n"), [], "與本機 main 相同內容 → 不擋（swe 併本機 main）")

    def test_no_code_and_doc_only(self):
        _, h = self.branch("SA-4-a", {"docs/x.md": "doc\n"})
        f = self.guard(h)
        self.assertTrue(f and "crates/ 沒有任何改動" in f[0])
        self.assertEqual(self.guard(h, "**純文件：** 是\n"), [])
        self.assertEqual(self.guard(h, "說明\n**純文件:** 是（只改文件）\n"), [])
        self.assertTrue(self.guard(h, "**純文件：** 否\n"))
        self.assertEqual(self.guard(h, "**純文件： 是**\n"), [], "粗體包到「是」也算（#159）")
        self.assertTrue(self.guard(h, "**純文件： 否**\n"))

    def test_config_only(self):
        """只改 CI／工具設定（＋文件）→ 規則 2 不需標記（2026-12-20 #460 deny.toml 借用純文件）；混其他非 crates 改動仍依舊規則。"""
        _, h = self.branch("SA-4-c", {"oh-my-moda/deny.toml": "[bans]\n", ".github/workflows/ci.yml": "on: push\n", "docs/x.md": "doc\n"})
        self.assertEqual(self.guard(h), [])
        for p in ("rustfmt.toml", "oh-my-moda/clippy.toml", "oh-my-moda/.cargo/config.toml", "oh-my-moda/rust-toolchain.toml"):
            with self.subTest(p=p):
                self.git("checkout", "-q", "main")
                _, h = self.branch(f"SA-4-c{len(p)}", {p: "x\n"})
                self.assertEqual(self.guard(h), [])
        self.git("checkout", "-q", "main")
        _, h = self.branch("SA-4-m", {"oh-my-moda/deny.toml": "[bans]\n", "scripts/py/x.py": "x = 1\n"})
        f = self.guard(h)
        self.assertTrue(f and "crates/ 沒有任何改動" in f[0] and "**純設定：** 是" in f[0], f)
        self.assertEqual(self.guard(h, "**純設定：** 是\n"), [])
        self.assertEqual(self.guard(h, "**純設定： 是**\n"), [])
        self.assertTrue(self.guard(h, "**純設定：** 否\n"))
        self.git("checkout", "-q", "main")
        _, h = self.branch("SA-4-d", {"docs/y.md": "doc\n"})
        self.assertTrue(self.guard(h), "只改文件仍須「**純文件：** 是」")
        self.assertFalse(G.is_config("oh-my-moda/crates/x/deny.toml"))

    def test_big_delete(self):
        lines = "".join(f"// {i}\n" for i in range(10))
        _, h = self.branch("SA-5-a", {"oh-my-moda/crates/x/src/lib.rs": lines})
        f = self.guard(h)
        self.assertTrue(f and "淨刪除 190 行（新增 0）" in f[0] and "lib.rs(-190)" in f[0], f)
        self.assertEqual(self.guard(h, "**大量刪除：** 移除舊 parser，改用新版\n"), [])
        self.assertTrue(self.guard(h, "**大量刪除：**   \n"), "理由空白不放行")
        self.assertEqual(G.check(str(self.root), "main", h, "", max_del=200, lint=False)[0], [])

    def test_delete_with_more_additions_ok(self):
        lines = "".join(f"// new {i}\n" for i in range(400))
        _, h = self.branch("SA-6-a", {"oh-my-moda/crates/x/src/lib.rs": lines})
        self.assertEqual(self.guard(h), [])

    def test_fix_rule4(self):
        """C1：fix 分支另加 merge-guard 規則 4——不得改 .github/、scripts/；非新增檔單檔變動 ≤300 行（新增檔不限）。task 分支不套用。"""
        _, h = self.branch("RELEASE-v0.2.0-a", {"oh-my-moda/crates/x/src/b.rs": "\n", "scripts/x.py": "print(1)\n", ".github/workflows/c.yml": "x\n"})
        f = self.guard(h, fix=True)
        self.assertTrue(any("改到 .github/ 或 scripts/" in x and "scripts/x.py" in x and ".github/workflows/c.yml" in x for x in f), f)
        self.assertEqual(self.guard(h), [], "task 分支不套用規則 4")
        big = "".join(f"// changed {i}\n" for i in range(200))
        _, h2 = self.branch("FIX-1-a", {"oh-my-moda/crates/x/src/lib.rs": big, "oh-my-moda/crates/x/src/new.rs": "".join(f"// {i}\n" for i in range(500))})
        f = self.guard(h2, fix=True)
        self.assertEqual(len(f), 1, f)
        self.assertIn("非新增檔單檔變動超過 300 行", f[0])
        self.assertIn("lib.rs(+200 −200)", f[0])
        self.assertNotIn("new.rs", f[0])
        self.assertEqual(G.check(str(self.root), "main", h2, "", lint=False, fix=True, fix_max=400)[0], [])
        out = io.StringIO()
        self.assertEqual(G.main(["--repo", str(self.root), "--fix", "main", h2], out=out), 1)
        self.assertIn("非新增檔單檔變動超過", out.getvalue().splitlines()[-1])

    def test_bash_lint_rule(self):
        _, h = self.branch("SA-7-a", {"oh-my-moda/crates/x/src/b.rs": "\n", "scripts/new.sh": "#!/bin/bash\necho x | sed s/x/y/\n"})
        os.environ["BASH_LINT_EFFECTIVE"] = "2000-01-01T00:00:00+00:00"
        try:
            f = self.guard(h, lint=True)
        finally:
            os.environ.pop("BASH_LINT_EFFECTIVE", None)
        self.assertTrue(any("新增 bash 邏輯" in x for x in f), f)

    def test_git_failure_is_error(self):
        with self.assertRaises(G.GuardError):
            G.check(str(self.root), "main", "f" * 40, "", lint=False)

    def test_cli(self):
        _, h = self.branch("SA-8-a", {"docs/x.md": "doc\n"})
        out = io.StringIO()
        self.assertEqual(G.main(["--repo", str(self.root), "main", h], out=out), 1)
        self.assertTrue(out.getvalue().splitlines()[-1].startswith(f"GUARD FAIL {h} crates/ 沒有任何改動"))


class Sync(Repo):
    def setUp(self):
        super().setUp()
        _, self.h = self.branch("SA-9-a", {"oh-my-moda/crates/x/src/n.rs": "\n"})
        self.git("checkout", "-q", "-b", "gh", "main")   # 模擬 GitHub main：merge commit
        self.git("merge", "-q", "--no-ff", "-m", "Merge pull request #3 from me/SA-9-a", "SA-9-a")
        self.M = self.git("rev-parse", "HEAD")
        self.git("checkout", "-q", "main")

    def test_ff(self):
        self.assertEqual(L.sync_main(self.ctx, self.M, "PR #3"), "")
        self.assertEqual(self.git("rev-parse", "main"), self.M)

    def test_diverged_creates_sync_commit(self):
        self.write("handoff/x.md", "x\n")
        local = self.commit("handoff: x")
        self.assertEqual(L.sync_main(self.ctx, self.M, "PR #3 merge abc"), "")
        tip = self.git("rev-parse", "main")
        self.assertEqual(self.git("rev-list", "--parents", "-n1", tip).split()[1:], [local, self.M])
        self.assertIn("本機 main 同步，pr_merge.py", self.git("log", "-1", "--format=%s", tip))
        self.assertEqual(L.sync_main(self.ctx, self.M, "PR #3"), "")   # 冪等
        self.assertEqual(self.git("rev-parse", "main"), tip)

    def test_conflict_and_not_on_main(self):
        self.write("oh-my-moda/crates/x/src/n.rs", "local\n")
        self.commit("local conflict")
        self.assertIn("衝突", L.sync_main(self.ctx, self.M, "PR #3"))
        self.git("checkout", "-q", "gh")
        self.assertIn("不在 main", L.sync_main(self.ctx, self.M, "PR #3"))


class ScanPush(Repo):
    live = None   # {PR 編號: (GitHub head, mergeable)}；None → 重查結果同結果檔（head 不變、CONFLICTING）

    def scan(self, rows):
        self.ctx.pump_dir.mkdir(parents=True, exist_ok=True)
        (self.ctx.pump_dir / "prq-scan.started").touch()
        pr_pump.results_path(self.ctx).write_text("".join("\t".join(r) + "\n" for r in rows))
        live = self.live if self.live is not None else {r[0]: (r[3].split()[4], "CONFLICTING") for r in rows if r[3].startswith("PR WAIT")}
        self.live_calls = []
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf), mock.patch.object(pr_pump, "pr_live", side_effect=lambda n: (self.live_calls.append(n), live.get(n, ("", "")))[1]):
            pr_pump.scan(self.ctx, "")
        return [x.split("\t") for x in buf.getvalue().splitlines()]

    def conflict_setup(self):
        os.environ["GIT_COMMITTER_DATE"] = f"@{int(time.time()) - 1000} +0000"
        try:
            w, h = self.branch("SA-12-swe-9", {"oh-my-moda/crates/x/src/c.rs": "\n"})
        finally:
            os.environ.pop("GIT_COMMITTER_DATE", None)
        rec = self.ctx.handoff / "SA-12-merge-platform.md"
        rec.write_text(f"**Task ID:** SA-12\n**分支：** SA-12-swe-9\n**Worktree:** {w}\n{L.BODY_MARK}\nb\n")
        self.age(rec, 100)
        self.herdr('[{"tab_id":"t3","label":"swe-ommd"}]', '[{"pane_id":"wD:pC","tab_id":"t3"}]')
        return [("14", "SA-12-swe-9", h, f"PR WAIT #14 u {h} conflict（x）", "")], h

    def test_conflict_recheck_head_changed_or_mergeable(self):
        """lead 2026-12-22 23:44（#603）：寫衝突退回單前重查 GitHub；head 已變、已可合併或查不到 → 不寫（同一情況只記一次 log）；head 相同且 CONFLICTING／UNKNOWN → 寫。"""
        row, h = self.conflict_setup()
        vf = self.ctx.handoff / "SA-12-verify-fail.md"
        for live, why in (({"14": (H2, "MERGEABLE")}, "head 已變"), ({"14": (h, "MERGEABLE")}, "已可合併"), ({}, "查不到")):
            with self.subTest(why=why):
                self.live = live
                self.assertEqual(self.scan(row), [])
                self.assertFalse(vf.exists(), why)
        self.live = {"14": (H2, "MERGEABLE")}
        self.scan(row)
        self.assertEqual(self.ctx.log_file.read_text().count("衝突退回單不寫"), 3, "同一情況只記一次 log")
        self.live = {"14": (h, "UNKNOWN")}
        self.scan(row)
        self.assertIn(pr_pump.CONFLICT_MARK, vf.read_text())
        self.live = {}
        self.scan(row)
        self.assertEqual(self.live_calls, [], "已寫過同一 head → 不再查 gh")

    def test_pr_live_parses_gh(self):
        self.fakebin("gh", f"""echo "$*" >> {self.tmp.name}/gh.log; echo '{{"headRefOid":"{H1}","mergeable":"CONFLICTING"}}'""")
        self.assertEqual(pr_pump.pr_live("7"), (H1, "CONFLICTING"))
        self.assertIn("pr view 7 --json headRefOid,mergeable", (pathlib.Path(self.tmp.name) / "gh.log").read_text())
        self.fakebin("gh", "exit 1")
        self.assertEqual(pr_pump.pr_live("7"), ("", ""))

    def herdr(self, tabs, panes):
        self.fakebin("herdr", f"""echo "herdr $*" >> {self.tmp.name}/herdr.log
case "$1 $2" in
  "tab list") echo '{{"result":{{"tabs":{tabs}}}}}' ;;
  "pane list") echo '{{"result":{{"panes":{panes}}}}}' ;;
esac""")

    def test_conflict_to_swe_tab_by_dispatch_ticket(self):
        """B2：swe tab 以最新派工單指向的分支比對（不是 tab 名稱後綴）。"""
        self.branch("SA-10-swe-7", {"oh-my-moda/crates/x/src/c.rs": "\n"})
        (self.ctx.handoff / "SA-10-swe-7.md").write_text("**Task ID:** SA-10\n")
        self.herdr('[{"tab_id":"t1","label":"swe-7"},{"tab_id":"t2","label":"swe-8"}]',
                   '[{"pane_id":"wD:pA","tab_id":"t1"},{"pane_id":"wD:pB","tab_id":"t2"}]')
        rows = [("12", "SA-10-swe-7", H1, f"PR WAIT #12 u {H1} conflict（與 main 衝突）", ""),
                ("13", "SA-13-swe-9", H1, f"PR WAIT #13 u {H1}", "")]
        out = self.scan(rows)
        self.assertEqual([x[:3] for x in out], [[f"swe-taskconflict-12-{H1[:12]}", "1800", "wD:pA"]])
        self.assertIn("git -C", out[0][3])
        self.assertIn("merge main", out[0][3])
        self.assertIn("task_pr.py open SA-10", out[0][3])
        self.assertEqual(len([x for x in (pathlib.Path(self.tmp.name) / "herdr.log").read_text().splitlines() if "tab list" in x]), 1, "herdr 一輪只查一次")

    def test_dispatch_to_other_branch_is_not_owner(self):
        """tab 名稱相同但最新派工單已指向別的分支 → 不是負責者；另一個 tab 的派工單以「分支」欄指向它 → 推該 tab。"""
        self.branch("SA-11-swe-3", {"oh-my-moda/crates/x/src/c.rs": "\n"})
        self.branch("SA-19-swe-3", {"oh-my-moda/crates/x/src/d.rs": "\n"})
        (self.ctx.handoff / "SA-19-swe-3.md").write_text("**Task ID:** SA-19\n")
        (self.ctx.handoff / "SA-11b-swe-8.md").write_text("**Task ID:** SA-11b\n**分支：** SA-11-swe-3（沿用）\n")
        self.herdr('[{"tab_id":"t1","label":"swe-3"},{"tab_id":"t2","label":"swe-8"}]',
                   '[{"pane_id":"wD:pA","tab_id":"t1"},{"pane_id":"wD:pB","tab_id":"t2"}]')
        out = self.scan([("13", "SA-11-swe-3", H1, f"PR WAIT #13 u {H1} conflict（x）", "")])
        self.assertEqual([x[2] for x in out], ["wD:pB"])

    def test_conflict_no_tab_writes_conflict_return(self):
        """B2：沒有負責的 swe tab → 寫衝突退回段（同一 head 一次），走規則 10 swe-fix；swe_facts 判 conflict 階段。不推 lead。"""
        os.environ["GIT_COMMITTER_DATE"] = f"@{int(time.time()) - 1000} +0000"   # swe_facts：PR 紀錄須比分支最新 commit 新
        try:
            w, h = self.branch("SA-12-swe-9", {"oh-my-moda/crates/x/src/c.rs": "\n"})
        finally:
            os.environ.pop("GIT_COMMITTER_DATE", None)
        rec = self.ctx.handoff / "SA-12-merge-platform.md"
        rec.write_text(f"**Task ID:** SA-12\n**分支：** SA-12-swe-9\n**Worktree:** {w}\n{L.BODY_MARK}\nb\n")
        self.age(rec, 100)
        self.herdr('[{"tab_id":"t3","label":"swe-ommd"}]', '[{"pane_id":"wD:pC","tab_id":"t3"}]')
        row = [("14", "SA-12-swe-9", h, f"PR WAIT #14 u {h} conflict（x）", "")]
        self.assertEqual(self.scan(row), [])
        vf = self.ctx.handoff / "SA-12-verify-fail.md"
        text = vf.read_text()
        self.assertIn(pr_pump.CONFLICT_MARK, text)
        self.assertIn("**分類：** 實作缺陷", text)
        self.assertIn(f"git -C {w} merge main", text)
        self.scan(row)
        self.assertEqual(vf.read_text(), text, "同一 head 只寫一次")
        import swe_facts
        st, tid, msg = swe_facts.facts(self.ctx, "swe-9")
        self.assertEqual((st, tid), ("conflict", "SA-12"), msg)
        self.assertIn(f"git -C {w} merge main", msg)
        with open(vf, "a") as f:   # 之後的退回段不是衝突 → fix 階段
            f.write("\n## 重驗\n**來源：** review\n**分類：** 實作缺陷\n")
        self.assertEqual(swe_facts.facts(self.ctx, "swe-9")[0], "fix")
        self.scan([("14", "SA-12-swe-9", H2, f"PR WAIT #14 u {H2} conflict（x）", "")])
        self.assertIn(f"（head {H2}）", vf.read_text(), "新 head 追加")

    def test_round_limit(self):
        """退回達 ROUND_MAX 輪（其他 head 數）→ 寫 lead 單、自動續做（照常追加衝突退回段）；達 2×ROUND_MAX → 停下交 lead（同一 head 一次）；
        只有段後綁本 head 的「**裁決：** <head> 續做」才再給 ROUND_MAX 輪；不帶 head、舊 head 的裁決不算；作廢 → 停下。未達上限、其他 PR 編號、本輪 head 不計入。"""
        vf = self.ctx.handoff / "SA-12-verify-fail.md"
        hs = [c * 40 for c in "123"]   # 與 H1／H2 不同
        vf.write_text("**Task ID:** SA-12\n" + "".join(f"## 重驗：PR #14 CI FAIL（head {x}）\n**來源：** PR #14 CI FAIL（head {x}）\n" for x in hs[:2])
                      + f"## 重驗：PR #1 CI FAIL（head {hs[2]}）\n")
        self.assertIsNone(L.round_limit(self.ctx, vf, 14, "d" * 40, "CI FAIL", "SA-12-swe-9"), "2 輪＋PR #1 不計入 → 未達上限")
        with open(vf, "a") as f:
            f.write(f"## 重驗：PR #14 review agent FAIL（head {hs[2]}）\n")
        self.assertIsNone(L.round_limit(self.ctx, vf, 14, hs[2], "x", "SA-12-swe-9"), "本輪 head 不計入")
        self.herdr('[{"tab_id":"t3","label":"swe-ommd"}]', '[{"pane_id":"wD:pC","tab_id":"t3"}]')
        row = [("14", "SA-12-swe-9", H2, f"PR WAIT #14 u {H2} conflict（x）", "")]
        self.scan(row)
        self.assertEqual(vf.read_text().count(f"（head {H2}）\n**來源：**"), 1, "第一次達上限：自動續做，照常追加退回段（規則 10 開 swe-fix）")
        lead = self.ctx.handoff / "SA-12-round-limit-lead.md"
        text = lead.read_text()
        self.assertIn("**To:** lead", text)
        self.assertTrue(text.rstrip().split("\n## Reply\n")[1].lstrip().startswith(f"## 退回第 4 次（head {H2}）"), "段追加在檔尾（Reply 之後）")
        self.assertIn("PR #14 第 4 次退回", text)
        self.assertIn("**自動續做：**", text)
        self.assertFalse(L.round_waiting(text), "自動續做中不等 lead")
        self.scan(row)
        self.assertEqual(lead.read_text().count(f"（head {H2}）"), 1, "同一 head 只寫一次")
        self.assertEqual(vf.read_text().count(f"（head {H2}）\n**來源：**"), 1)
        with open(vf, "a") as f:   # 再退回 2 個 head → 其他 head 共 6 個（1 2 3 H2 4 5）
            f.write("".join(f"## 重驗：PR #14 CI FAIL（head {c * 40}）\n" for c in "45"))
        before = vf.read_text()
        self.assertEqual(L.round_limit(self.ctx, vf, 14, H1, "CI FAIL", "SA-12-swe-9"), lead, "達 2×ROUND_MAX → 停下交 lead")
        t2 = lead.read_text()
        self.assertTrue(t2.endswith(f"不算）。續做 → 推進器在同一分支再開 swe、再給 {L.ROUND_MAX} 輪；分支一再與 main 衝突時優先作廢並從最新 main 重開分支。\n"))
        self.assertIn(f"## 退回第 7 次（head {H1}）\n", t2)
        self.assertIn("**已達輪數上限 6：**", t2)
        self.assertIn(f"`**裁決：** {H1} 續做|作廢|排除 <理由>`", t2)
        self.assertTrue(L.round_waiting(t2))
        self.assertEqual(L.round_limit(self.ctx, vf, 14, H1, "CI FAIL", "SA-12-swe-9"), lead, "同一 head 再評估仍停下")
        self.assertEqual(lead.read_text().count(f"（head {H1}）"), 1)
        self.assertEqual(vf.read_text(), before)
        # 舊式（不帶 head）裁決、寫給別的 head、寫在本段之前 → 都不算（2026-12-16 #186／#184／#150 空轉）
        legacy = "**lead 裁決：** 續做（修到好），不排除、不作廢。\n**裁決完成：** 2026-12-15\n## 本輪處理結果\n已確認續做\n"
        lead.write_text(t2.replace("## Reply\n", "## Reply\n" + f"**裁決：** {H1} 續做 寫在段前\n") + legacy + f"**裁決：** {H2} 續做 別的 head\n")
        self.assertEqual(L.round_state(lead.read_text(), 14), (6, 0, True))
        self.assertTrue(L.round_waiting(lead.read_text()))
        self.assertEqual(L.round_limit(self.ctx, vf, 14, H1, "CI FAIL", "SA-12-swe-9"), lead, "沒有綁本 head 的有效裁決 → 不提高上限")
        self.assertEqual(vf.read_text(), before)
        lead.write_text(lead.read_text() + f"**裁決：** {H1} 續做 先 merge main 解 crates/x 衝突\n")
        self.assertEqual(L.round_state(lead.read_text(), 14), (9, 1, False))
        self.assertTrue(L.round_continued(lead.read_text()))
        self.assertEqual(L.round_state(lead.read_text(), 99), (6, 0, False), "別的 PR 編號的段不計")
        self.assertIsNone(L.round_limit(self.ctx, vf, 14, H1, "CI FAIL", "SA-12-swe-9"), "綁 head 續做 → 已停下的 head 放行（呼叫端追加退回段）")
        lead.write_text(lead.read_text() + f"**裁決：** {H1} 作廢 需求取消\n")
        self.assertEqual(L.round_limit(self.ctx, vf, 14, "e" * 40, "CI FAIL", "SA-12-swe-9"), lead, "同段最新裁決作廢 → 停下")
        self.assertIn("lead 已對本 PR 裁決作廢／排除", lead.read_text())

    def test_round_cont_max(self):
        """同一張 PR 續做最多有效 ROUND_CONT_MAX 次：之後停下段不再接受續做（只收作廢／排除或從最新 main 重開分支）。"""
        def stop(k, h, pr=14):
            return f"## 退回第 {k + 1} 次（head {h}）\n**來源：** 推進器：分支 `b` 的 PR #{pr} 第 {k + 1} 次退回：x\n**已達輪數上限 {k}：** y\n"
        ha, hb, hc = "a" * 40, "b" * 40, "c" * 40
        t = "## Reply\n" + stop(6, ha) + f"**裁決：** {ha} 續做\n" + stop(9, hb) + f"**裁決：** {hb} 續做\n"
        self.assertEqual(L.round_state(t, 14), (12, 2, False))
        t += stop(12, hc) + f"**裁決：** {hc} 續做 第三次\n"
        self.assertEqual(L.round_state(t, 14), (12, 2, True), "第三次續做不生效、等 lead")
        self.assertTrue(L.round_waiting(t))
        self.assertFalse(L.round_continued(t))
        t += f"**裁決：** {hc} 排除 延到下一版\n"
        self.assertEqual(L.round_state(t, 14), (L.ROUND_MAX, 2, False))
        self.assertEqual(L.round_state("## Reply\n" + stop(6, ha, pr=13) + f"**裁決：** {ha} 續做\n", 14), (6, 0, False), "舊 PR 的續做不帶到新 PR")
        vf = self.ctx.handoff / "SA-12-verify-fail.md"
        vf.write_text("".join(f"## 重驗：PR #14 CI FAIL（head {c * 40}）\n" for c in "0123456789ab"))
        lead = self.ctx.handoff / "SA-12-round-limit-lead.md"
        lead.write_text("**Task ID:** SA-12\n\n## Reply\n" + stop(6, "0" * 40) + f"**裁決：** {'0' * 40} 續做\n" + stop(9, "3" * 40) + f"**裁決：** {'3' * 40} 續做\n")
        self.assertEqual(L.round_limit(self.ctx, vf, 14, "f" * 40, "CI FAIL", "SA-12-swe-9"), lead, "12 個其他 head ≥ 上限 12 → 停下")
        self.assertIn("不再接受續做", lead.read_text())
        self.assertIn(f"`**裁決：** {'f' * 40} 作廢|排除 <理由>`", lead.read_text())

    def test_round_sections_legacy(self):
        """2026-12-16 前的舊格式（## 再次退回、Reply 內不帶 head 的續做）不計 → 自動續做到 2×ROUND_MAX，不算等 lead。"""
        legacy = "**已達輪數上限 3：** 推進器不再自動開 swe 修正。\n\n## 再次退回\n**已達輪數上限 9：** x（第 10 次退回；lead 續做裁決 2 則）\n## Reply\n**lead 裁決：** 續做\n**裁決完成：** x\n"
        self.assertEqual(L.round_sections(legacy), [])
        self.assertEqual(L.round_state(legacy, 14), (2 * L.ROUND_MAX, 0, False))
        self.assertFalse(L.round_waiting(legacy))
        self.assertEqual(L.round_state(None, 14), (2 * L.ROUND_MAX, 0, False))
        self.assertFalse(L.round_waiting(None))

    def test_approved_pushes_platform_merge(self):
        """2026-12-12：PR APPROVED（task／fix／pr/*）→ 推 platform 執行 pr-merge.sh <分支>（worker 不合併）；有動作結果的列不推。
        2026-12-24：一輪一則列出全部 APPROVED（pump.sh 每 pane 每輪一則，逐 PR 推一輪只合一張）；擋出版的先、同級依編號。"""
        self.herdr("[]", "[]")
        rows = [("31", "pr/x", H2, "PR APPROVED #31", ""), ("30", "SA-30-swe-1", H1, "PR APPROVED #30", ""),
                ("32", "SA-32-swe-2", H1, "PR APPROVED #32", f"PR MERGED #32 {H2}"), ("33", "FIX-v0110-y", H1, "PR APPROVED #33", "")]
        out = self.scan(rows)
        self.assertEqual(len(out), 1, out)
        k, c, p, m = out[0]
        self.assertTrue(k.startswith("pr-merge-batch-") and len(k) == len("pr-merge-batch-") + 12, k)
        self.assertEqual((c, p), ("600", L.PLAT_PANE))
        r = self.root
        self.assertIn(f"1. PR #33（head {H1[:12]}）：`bash {r}/scripts/pr-merge.sh FIX-v0110-y 2>&1 | tail -3`", m, "出版線修正分支先")
        self.assertIn(f"2. PR #30（head {H1[:12]}）：`bash {r}/scripts/pr-merge.sh SA-30-swe-1 2>&1 | tail -3`", m)
        self.assertIn(f"3. PR #31（head {H2[:12]}）：`bash {r}/scripts/pr-merge.sh pr/x 2>&1 | tail -3`", m)
        self.assertNotIn("PR #32", m)
        self.assertIn("不要直接 gh pr merge", m)
        self.assertIn("繼續下一張", m)
        self.assertEqual(self.scan(list(reversed(rows)))[0][0], k, "同一組 (n, head) → 同一 key（與列順序無關）")
        self.assertNotEqual(self.scan(rows[:2])[0][0], k, "清單變了 → 新 key（不等 600 秒冷卻）")
        self.assertNotEqual(self.scan([(n, b, H2 if n == "30" else h, c_, a) for n, b, h, c_, a in rows])[0][0], k, "head 變了 → 新 key")

    def test_approved_skips_merged_head(self):
        """2026-12-24 #711：結果檔比合併舊（列仍是 APPROVED）→ head 已在 origin/main／main 的祖先就不列，不占其他 PR 的合併。"""
        self.herdr("[]", "[]")
        _, h = self.branch("SA-50-a", {"docs/a.md": "a\n"})
        self.git("merge", "-q", "--no-ff", "-m", "Merge pull request #50", "SA-50-a")
        out = self.scan([("50", "SA-50-a", h, "PR APPROVED #50", ""), ("51", "pr/y", H2, "PR APPROVED #51", "")])
        self.assertEqual(len(out), 1, out)
        self.assertNotIn("PR #50", out[0][3])
        self.assertIn("1. PR #51", out[0][3])
        self.assertEqual(self.scan([("50", "SA-50-a", h, "PR APPROVED #50", "")]), [], "只剩已合入的 → 不推")

    def test_worker_approved_not_merged(self):
        """worker 對 PR APPROVED 只跑 --check、不跑一般模式 pr-merge.sh（合併交 platform）。"""
        log = pathlib.Path(self.tmp.name) / "prm.log"
        self.write("scripts/pr-merge.sh", f'echo "$*" >> {log}; echo "PR APPROVED #40"\n')
        self.write("scripts/ci-result.sh", "echo CI PASS\n")
        pr = {"number": 40, "headRefName": "SA-40-swe-1", "headRefOid": H1, "author": {"login": "me"}, "isCrossRepository": False, "baseRefName": "main"}
        os.environ["PR_GH_LOGIN"] = "me"
        os.environ["PRLAND_REPO"] = "me/repo"
        L._CACHE.clear()
        with mock.patch.object(L, "run_json", side_effect=lambda cmd, **k: [pr] if "open" in cmd else []):
            self.assertEqual(pr_pump.worker(self.ctx, False), 0)
        self.assertEqual(log.read_text().splitlines(), ["--check SA-40-swe-1"])
        self.assertEqual(pr_pump.read_results(self.ctx), [("40", "SA-40-swe-1", H1, "PR APPROVED #40", "")])

    def test_plain_wait_and_pr_branch_no_push(self):
        self.herdr("[]", "[]")
        self.assertEqual(self.scan([("15", "SA-13-a", H1, f"PR WAIT #15 u {H1}", ""),
                                    ("16", "pr/x", H1, f"PR WAIT #16 u {H1} conflict（x）", "")]), [])

    def test_done_platform_and_pm_per_head(self):
        """B1：PM 推送 key 含 head；Reply 寫「**裁決完成：** <head>」後只停該 head；新 head 再退回 → 重新通知。C5：退回同時通知 platform。"""
        self.herdr("[]", "[]")
        (self.ctx.handoff / "PR-20-done-platform.md").write_text("x\n## Reply\n")
        (self.ctx.handoff / "PR-21-done-platform.md").write_text("x\n## Reply\n**收尾完成：** 2026-12-09\n")
        pm = self.ctx.handoff / "PR-22-review-fail-pm.md"
        pm.write_text("x\n## Reply\n")
        row = lambda h: [("22", "SA-14-a", h, f"PR REJECTED #22 Request changes {pm}", "")]  # noqa: E731
        out = self.scan(row(H1))
        self.assertEqual(sorted(x[0].rsplit("-", 1)[0] if x[0].startswith("platform-taskfail") else x[0] for x in out),
                         sorted([f"pm-taskprfail-22-{H1[:12]}", "platform-PR-20-done-platform", f"platform-taskfail-22-{H1[:12]}"]))
        self.assertIn(f"**放行：** {H1}", next(x[3] for x in out if x[2] == L.PM_PANE))
        pm.write_text(f"x\n## Reply\n**裁決完成：** {H1} 2026-12-10\n")
        self.assertEqual(sorted(x[2] for x in self.scan(row(H1))), [L.PLAT_PANE, L.PLAT_PANE])
        out = self.scan(row(H2))
        self.assertIn(f"pm-taskprfail-22-{H2[:12]}", [x[0] for x in out])

    def test_merge_fail_notifies_triage_and_platform(self):
        self.herdr("[]", "[]")
        out = self.scan([("23", "RELEASE-v0.2.0-x", H1, "PR FAIL gh pr merge #23：x（暫時性，可重跑）", "")])
        self.assertEqual(sorted(x[2] for x in out), sorted([L.REL_TRIAGE, L.PLAT_PANE]), "出版線修正分支 → rel-triage（出版專用，2026-12-10）")
        self.assertIn("合併失敗", next(x[3] for x in out if x[2] == L.PLAT_PANE))
        out = self.scan([("24", "INTEGRATE-abc-x", H1, "PR FAIL gh pr merge #24：x（暫時性，可重跑）", "")])
        self.assertEqual(sorted(x[2] for x in out), sorted([L.TRIAGE_PANE, L.PLAT_PANE]), "其他修正分支仍交功能 triage")

    def test_rel_branch_kinds(self):
        for b in ("RELEASE-v0.2.0-x", "REGRESS-37237a7-swe-9", "SA-1-backport-v0.2.0"):
            self.assertTrue(L.is_rel_branch(b), b)
        for b in ("INTEGRATE-abc-x", "SA-1-swe-3", "FIX-a", ""):
            self.assertFalse(L.is_rel_branch(b), b)


class TaskPrOpen(Repo):
    def setUp(self):
        super().setUp()
        self.log = pathlib.Path(self.tmp.name) / "log"
        self.write("scripts/push-remote.sh", f'echo "PRPUSH=${{OMMD_PR_PUSH-unset}} ARGS=$*" >> {self.log}; echo "PUSH OK $*"\n')
        self.commit("push stub")
        self.fakebin("gitleaks", 'grep -q LEAKME && exit 1; exit 0')
        t = self.tmp.name
        self.fakebin("gh", f'''echo "gh $*" >> {self.log}
case "$1 $2" in
  "api user") echo me ;;
  "pr list") cat {t}/prs.json 2>/dev/null || echo '[]' ;;
  "pr view") cat {t}/state 2>/dev/null || echo OPEN ;;
  "pr create") cat > {t}/body; echo "https://github.com/me/repo/pull/41" ;;
  "pr edit") cat > {t}/body ;;
esac''')
        self.wt, self.h = self.branch("SA-30-swe-5", {"oh-my-moda/crates/x/src/t.rs": "\n"})

    def open_(self, *a, **k):
        try:
            return task_pr.open_pr(self.ctx, *a, **k)
        except task_pr.Fail as e:
            return f"FAIL {e}"

    def prs(self, n=41):
        pathlib.Path(self.tmp.name, "prs.json").write_text(f'[{{"number":{n},"url":"https://github.com/me/repo/pull/{n}","baseRefName":"main",'
                                                         '"headRefName":"SA-30-swe-5","isCrossRepository":false,"author":{"login":"me"}}]')

    def calls(self):
        return self.log.read_text().splitlines() if self.log.exists() else []

    def test_rejects(self):
        self.assertIn("ID 須為", self.open_("sa-30", "SA-30-swe-5", "t", "b"))
        self.assertIn("不是 SA-31", self.open_("SA-31", "SA-30-swe-5", "t", "b"))
        self.assertIn("沒有本機分支", self.open_("SA-30", "SA-30-nope", "t", "b"))
        self.assertIn("試跑", self.open_("SA-30", "SA-30-swe-ommd", "t", "b"))
        self.assertIn("backport", self.open_("SA-30", "SA-30-backport-v0.2.0", "t", "b"))
        self.assertIn("標題須為", self.open_("SA-30", "SA-30-swe-5", "a\nb", "b"))
        self.assertIn("沒有 PR 說明", self.open_("SA-30", "SA-30-swe-5", "t", None))
        self.assertIn("gitleaks", self.open_("SA-30", "SA-30-swe-5", "t", "x LEAKME"))
        self.write("oh-my-moda/crates/x/src/t.rs", "dirty\n", base=self.wt)
        self.assertIn("未 commit", self.open_("SA-30", "SA-30-swe-5", "t", "b"))
        self.git("checkout", "--", ".", cwd=self.wt)
        self.git("branch", "SA-30-empty", "main")
        self.assertIn("沒有 main 以外的 commit", self.open_("SA-30", "SA-30-empty", "t", "b"))
        self.assertIn("目前分支 main 不是 SA-30", self.open_("SA-30", None, "t", "b", cwd=self.root), "A5：只操作目前 worktree 的分支")
        self.assertFalse((self.ctx.handoff / "SA-30-merge-platform.md").exists())
        self.assertFalse(any("pr create" in x for x in self.calls()))

    def test_open_then_reuse(self):
        r = self.open_("SA-30", None, "加 t", "**Task ID:** SA-30\n驗收條件：x\n", cwd=self.wt)
        self.assertEqual(r, f"TASKPR OPEN #41 https://github.com/me/repo/pull/41 {self.h}")
        pushes = [x for x in self.calls() if x.startswith("PRPUSH=")]
        self.assertEqual(pushes, ["PRPUSH=unset ARGS=", "PRPUSH=1 ARGS=--branch SA-30-swe-5 --quiet"])   # 先推 main（不帶 OMMD_PR_PUSH），再推分支
        self.assertIn("gh pr create --base main --head SA-30-swe-5 --title [SA-30] 加 t --body-file -", self.calls())
        self.assertIn("Generated with [Claude Code]", (pathlib.Path(self.tmp.name) / "body").read_text())
        rec = (self.ctx.handoff / "SA-30-merge-platform.md").read_text()
        for s in ["**PR:** #41 https://github.com/me/repo/pull/41", "**分支：** SA-30-swe-5", f"**Worktree:** {self.wt}", f"**Head：** {self.h}",
                  "**標題：** 加 t", task_pr.BODY_MARK, "驗收條件：x"]:
            self.assertIn(s, rec)
        self.assertEqual(L.task_record(self.ctx, "SA-30-swe-5").name, "SA-30-merge-platform.md")
        self.prs()
        r = self.open_("SA-30", "SA-30-swe-5")
        self.assertTrue(r.startswith("TASKPR OPEN #41 "), r)
        self.assertIn("gh pr edit 41 --title [SA-30] 加 t --body-file -", self.calls())
        self.assertIn("驗收條件：x", (pathlib.Path(self.tmp.name) / "body").read_text())

    def test_prep_and_release_line_refused(self):
        """2026-12-23 REGRESS-verdict-gate 第 9 點：prep/* 一律拒絕；task 分支 main..HEAD 含出版線 commit 拒絕；fix 分支（RELEASE-v…）照常。"""
        self.git("branch", "release/v0.2.0", "main")
        rel_wt = pathlib.Path(self.tmp.name).resolve() / "wt" / "rel"
        self.git("worktree", "add", "-q", str(rel_wt), "release/v0.2.0")
        self.write("oh-my-moda/crates/x/src/rel.rs", "\n", base=rel_wt)
        rel_h = self.commit("release: backport", cwd=rel_wt)
        pw = pathlib.Path(self.tmp.name).resolve() / "wt" / "prep"
        self.git("worktree", "add", "-q", "-b", "prep/SA-30-v0.2.0", str(pw), "release/v0.2.0")
        self.write("oh-my-moda/crates/x/src/p.rs", "\n", base=pw)
        self.commit("SA-30: on release line", cwd=pw)
        self.assertIn("出版準備分支", self.open_("SA-30", None, "t", "b", cwd=pw))
        self.assertIn("出版準備分支", self.open_("SA-30", "prep/SA-30-v0.2.0", "t", "b"))
        self.git("merge", "-q", "--no-edit", "release/v0.2.0", cwd=self.wt)
        r = self.open_("SA-30", None, "t", "b", cwd=self.wt)
        self.assertIn("出版線 commit", r)
        self.assertIn(rel_h[:12], r)
        self.git("tag", "v0.2.0-rc.1", "release/v0.2.0")
        for w, b in ((pw, "prep/SA-30-v0.2.0"), (rel_wt, "release/v0.2.0")):   # 只剩 tag 也算出版線
            self.git("worktree", "remove", "--force", str(w))
            self.git("branch", "-D", b)
        self.assertIn("出版線 commit", self.open_("SA-30", None, "t", "b", cwd=self.wt))
        self.assertFalse(any("pr create" in x for x in self.calls()))
        w, _ = self.branch("RELEASE-v0.2.0-y", {"oh-my-moda/crates/x/src/y.rs": "\n"})
        self.git("merge", "-q", "--no-edit", "v0.2.0-rc.1", cwd=w)
        self.assertTrue(self.open_("RELEASE-v0.2.0-y", None, "修 rc", "b", cwd=w).startswith("TASKPR OPEN #41 "), "fix 分支 forward-merge 出版線照常")

    def test_release_line_git_failure_fails_closed(self):
        """PR-664 review 觀察：release_line_commits 的 for-each-ref／rev-list／rev-list --stdin 失敗或逾時 → Fail，不當成空集合放行。"""
        self.git("branch", "release/v0.2.0", "main")
        head = self.git("rev-parse", "SA-30-swe-5")
        real = self.ctx.git
        for bad in ("for-each-ref", "rev-list", "--stdin"):
            def fake(*a, bad=bad, **kw):
                hit = ("--stdin" in a) if bad == "--stdin" else (a[0] == bad and "--stdin" not in a)
                return (124, "", "逾時 120s") if hit else real(*a, **kw)
            with mock.patch.object(self.ctx, "git", side_effect=fake):
                with self.assertRaises(task_pr.Fail, msg=bad) as cm:
                    task_pr.release_line_commits(self.ctx, head)
            self.assertIn("無法核對出版線 commit", str(cm.exception))
        self.assertEqual(task_pr.release_line_commits(self.ctx, head), [], "git 正常、無出版線 commit → []")

    def test_repush_keeps_hold_line(self):
        """2026-12-23 PR-HOLD：PM／lead 在紀錄寫的「**暫緩合併：**」行，swe 重推（換新說明）時保留，只有寫入者能解除。"""
        self.open_("SA-30", None, "加 t", "b1\n", cwd=self.wt)
        rec = self.ctx.handoff / "SA-30-merge-platform.md"
        rec.write_text(rec.read_text() + "\n**暫緩合併：** 等 backport（PM 裁決）\n")
        self.prs()
        self.assertTrue(self.open_("SA-30", "SA-30-swe-5", None, "b2\n").startswith("TASKPR OPEN #41 "))
        self.assertEqual(L.hold_line(rec.read_text()), "等 backport（PM 裁決）")
        self.assertEqual(rec.read_text().count("**暫緩合併：**"), 1)
        self.assertNotIn("暫緩合併", (pathlib.Path(self.tmp.name) / "body").read_text(), "不送上 GitHub 說明")
        self.assertTrue(self.open_("SA-30", "SA-30-swe-5").startswith("TASKPR OPEN #41 "))   # 沿用舊說明（已含該行）不重複
        self.assertEqual(rec.read_text().count("**暫緩合併：**"), 1)

    def test_fix_branch_label(self):
        w, h = self.branch("RELEASE-v0.2.0-x", {"oh-my-moda/crates/x/src/r.rs": "\n"})
        r = self.open_("RELEASE-v0.2.0-x", None, "修 rc", "b", cwd=w)
        self.assertTrue(r.startswith("TASKPR OPEN #41 "), r)
        self.assertIn("gh pr create --base main --head RELEASE-v0.2.0-x --title [RELEASE-v0.2.0-x] 修 rc --body-file -", self.calls())
        self.assertTrue((self.ctx.handoff / "RELEASE-v0.2.0-x-merge-platform.md").exists())

    def test_same_head_after_reject_refused(self):
        """B6：退回檔比 PR 紀錄新且針對目前 head → 拒絕（不推、不把待修蓋成已交出）；新 head（或退回檔針對舊 head）→ 照常。"""
        self.open_("SA-30", "SA-30-swe-5", "t", "b")
        rec = self.ctx.handoff / "SA-30-merge-platform.md"
        self.age(rec, 100)
        vf = self.ctx.handoff / "SA-30-verify-fail.md"
        vf.write_text(f"**來源：** PR #41 CI FAIL（run 7）（head {self.h}）\n")
        n = len(self.calls())
        self.assertIn("相同內容重推不會改變結果", self.open_("SA-30", "SA-30-swe-5"))
        self.assertEqual(len(self.calls()), n, "拒絕時不推、不呼叫 gh")
        self.assertIn("相同內容重推", self.open_("SA-30", "SA-30-swe-5", "t", "b"), "給了相同的標題與說明也拒絕")
        self.assertIn("先修正並 commit", self.open_("SA-30", "SA-30-swe-5", "新標題", "b2\n"), "CI FAIL 同 head 只改標題／說明 → 拒絕")
        self.assertEqual(len(self.calls()), n, "拒絕時不推、不呼叫 gh")
        vf.write_text(f"**來源：** PR #41 CI FAIL（run 7）（head {self.h}）\n## 重驗：PR #41 merge-guard FAIL（head {self.h}）\n> task PR 不得改 handoff/：handoff/x.md\n")
        self.assertIn("先修正並 commit", self.open_("SA-30", "SA-30-swe-5", None, "b\n改說明\n"), "merge-guard FAIL 但原因是內容（handoff/）→ 改說明拒絕（2026-12-16 #184）")
        self.assertEqual(len(self.calls()), n, "拒絕時不推、不呼叫 gh")
        vf.write_text(f"**來源：** PR #41 CI FAIL（run 7）（head {self.h}）\n## 重驗：PR #41 merge-guard FAIL（head {self.h}）\n> crates 淨刪 300 行：說明須有「**大量刪除：**」\n")
        self.assertTrue(self.open_("SA-30", "SA-30-swe-5", None, "b\n**大量刪除：** 理由\n").startswith("TASKPR OPEN #41 "), "merge-guard FAIL 同 head 改說明 → 放行")
        self.age(rec, 100)
        vf.write_text(f"**來源：** PR #41 CI FAIL（run 8）（head {self.h}）\n")
        self.write("oh-my-moda/crates/x/src/t.rs", "fixed\n", base=self.wt)
        h2 = self.commit("fix", cwd=self.wt)
        self.assertEqual(self.open_("SA-30", "SA-30-swe-5"), f"TASKPR OPEN #41 https://github.com/me/repo/pull/41 {h2}")

    def test_b10_other_record_with_open_pr_refused(self):
        """B10：同分支已有 OPEN task PR、且 PR 紀錄 ID 不同 → 拒絕（舊合併單不得覆寫已開的 PR）；ID 相同 → 照常更新。"""
        self.open_("SA-30", "SA-30-swe-5", "t", "b")
        self.prs()
        before = (self.ctx.handoff / "SA-30-merge-platform.md").read_text()
        n = len(self.calls())
        r = self.open_("SA-30-swe-5", "SA-30-swe-5", "舊單", "old body")
        self.assertIn("不覆寫", r)
        self.assertIn("SA-30-merge-platform.md", r)
        self.assertFalse((self.ctx.handoff / "SA-30-swe-5-merge-platform.md").exists())
        self.assertEqual((self.ctx.handoff / "SA-30-merge-platform.md").read_text(), before)
        self.assertFalse(any(x.startswith(("PRPUSH=", "gh pr edit", "gh pr create")) for x in self.calls()[n:]))
        self.assertTrue(self.open_("SA-30", "SA-30-swe-5").startswith("TASKPR OPEN #41 "))

    def test_b7_recreated_remote_waits_closed(self):
        """B7：遠端分支被刪除重建（推送前的遠端 head 不是本機 head 的祖先）→ 等舊 PR CLOSED 才開新 PR；不 edit 舊 PR。"""
        self.open_("SA-30", "SA-30-swe-5", "t", "b")
        self.prs()
        _, other = self.branch("SA-99-x", {"oh-my-moda/crates/x/src/o.rs": "\n"})
        os.environ["TASKPR_CLOSE_WAIT"] = "0"
        with mock.patch.object(L, "remote_head", return_value=other):
            n = len(self.calls())
            r = self.open_("SA-30", "SA-30-swe-5")
            self.assertIn("尚未關閉", r)
            self.assertFalse(any(x.startswith(("gh pr edit", "gh pr create")) for x in self.calls()[n:]))
            pathlib.Path(self.tmp.name, "state").write_text("CLOSED\n")
            n = len(self.calls())
            r = self.open_("SA-30", "SA-30-swe-5")
            self.assertTrue(r.startswith("TASKPR OPEN #41 "), r)
            new = self.calls()[n:]
            self.assertTrue(any(x.startswith("gh pr create") for x in new))
            self.assertFalse(any(x.startswith("gh pr edit") for x in new))
        with mock.patch.object(L, "remote_head", return_value=self.h):   # 遠端是祖先（一般重推）→ edit
            n = len(self.calls())
            self.open_("SA-30", "SA-30-swe-5")
            self.assertTrue(any(x.startswith("gh pr edit 41") for x in self.calls()[n:]))

    def test_body_file_location(self):
        """A3：--body-file 只收 -、目前 worktree 內、/tmp/claude-<uid>/ 內；~/.config 一律拒絕。"""
        uid = os.getuid()
        self.assertEqual(task_pr.body_file_ok(str(self.wt / "body.md"), str(self.wt)), "")
        self.assertEqual(task_pr.body_file_ok(f"/tmp/claude-{uid}/x/body.md", str(self.wt)), "")
        for p in ["/home/ubuntu/.config/zz-none/x", "/home/ubuntu/.config", "/etc/passwd", f"/tmp/claude-{uid}x/a",
                  "/var/tmp/x.md"]:
            with self.subTest(p=p):
                self.assertTrue(task_pr.body_file_ok(p, str(self.wt)))
        link = self.wt / "link.md"
        link.symlink_to("/etc/passwd")
        self.assertIn("/etc/passwd", task_pr.body_file_ok(str(link), str(self.wt)), "以 realpath 判定")
        os.environ[L.TEST_ROOT_ENV] = str(self.root)
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            rc = task_pr.main(["open", "SA-30", "--title", "t", "--body-file", "/home/ubuntu/.config/zz-none/x"])
        self.assertEqual((rc, out.getvalue().splitlines()[-1]), (1, "TASKPR FAIL --body-file 不得指向 ~/.config（/home/ubuntu/.config/zz-none/x）"))

    def test_main_root(self):
        """A5：不收 --root；測試以 OMMD_TEST_ROOT 注入；否則腳本須在主 tree（worktree 副本 → 拒絕）。"""
        self.assertEqual(L.main_root(str(self.root / "scripts" / "py" / "x.py")), self.root)
        with self.assertRaises(ValueError):
            L.main_root(str(self.wt / "scripts" / "py" / "x.py"))
        os.environ[L.TEST_ROOT_ENV] = "/x/y"
        self.assertEqual(L.main_root(str(self.wt / "scripts" / "py" / "x.py")), pathlib.Path("/x/y"))
        with self.assertRaises(SystemExit):
            with contextlib.redirect_stderr(io.StringIO()):
                task_pr.main(["open", "SA-30", "--root", str(self.root)])


class MainMerges(Repo):
    """main_merges.py（lib-release.sh batch_merges 的實作：release.sh 本線任務、rc 報告「- 任務：」→ promote_gate.py --ids 的唯一來源）。"""
    def bash_merges(self):
        env = {**os.environ, "HOME": str(pathlib.Path(self.tmp.name) / "home"), "ROOT": str(self.root)}
        p = subprocess.run(["bash", "-c", f'. "{SCRIPTS}/lib-release.sh"; batch_merges; echo "@"; task_merges_of SA-951'],
                           capture_output=True, text=True, env=env, check=True)
        a, _, b = p.stdout.partition("@\n")
        return sorted(tuple(x.split()) for x in a.splitlines()), b.split()

    def gh_merge(self, br, n):
        self.git("checkout", "-q", "-b", f"gh{n}", "main")
        self.git("merge", "-q", "--no-ff", "-m", f"Merge pull request #{n} from me/{br}", br)
        m = self.git("rev-parse", "HEAD")
        self.git("checkout", "-q", "main")
        return m

    def test_task_fix_pr_merges_and_local_sync_commit(self):
        self.branch("SA-951-swe-21", {"oh-my-moda/crates/x/src/a.rs": "\n"})
        m1 = self.gh_merge("SA-951-swe-21", 5)
        self.write("handoff/x.md", "x\n")
        self.commit("handoff: x（pump 規則 11）")
        self.assertEqual(L.sync_main(self.ctx, m1, f"PR #5 merge {m1[:7]}"), "")   # 分岔 → 本機同步 commit（第一親代鏈上不是 task 合併）
        self.branch("pr-x", {"docs/y.md": "y\n"})
        self.git("merge", "-q", "--no-ff", "-m", "Merge pull request #6 from me/pr/x", "pr-x")   # 非任務 PR：不算任務
        self.branch("SA-952-swe-22", {"oh-my-moda/crates/x/src/b.rs": "\n"})
        m2 = self.gh_merge("SA-952-swe-22", 7)
        self.git("merge", "-q", "--ff-only", m2)   # 本機 main ff 到 GitHub merge commit
        self.branch("RELEASE-v0.2.0-fix", {"oh-my-moda/crates/x/src/c.rs": "\n"})
        m3 = self.gh_merge("RELEASE-v0.2.0-fix", 8)
        self.git("merge", "-q", "--ff-only", m3)
        self.branch("REGRESS-1234567-x", {"oh-my-moda/crates/x/src/d.rs": "\n"})
        m4 = self.gh_merge("REGRESS-1234567-x", 9)
        self.git("merge", "-q", "--ff-only", m4)
        self.branch("REGRESS-zz-x", {"oh-my-moda/crates/x/src/e.rs": "\n"})
        m5 = self.gh_merge("REGRESS-zz-x", 10)
        self.git("merge", "-q", "--ff-only", m5)
        self.branch("SA-953-backport-v0.2.0", {"oh-my-moda/crates/x/src/f.rs": "\n"})
        m6 = self.gh_merge("SA-953-backport-v0.2.0", 11)   # backport 不是變更分支的 PR：不算任務合併
        self.git("merge", "-q", "--ff-only", m6)
        want = sorted([(m1, "task", "SA-951"), (m2, "task", "SA-952"), (m3, "release", "0.2.0"), (m4, "regress", "1234567"), (m5, "other", "REGRESS-zz-x")])
        got, sa951 = self.bash_merges()
        self.assertEqual(got, want)
        self.assertEqual(sa951, [m1])
        self.assertEqual(sorted(main_merges.merges(self.ctx)), want)

    def test_regress_hash_shape_consistent(self):
        """A5：REGRESS-<hex 7+>- 一律 regress（舊 awk 要求長度 ≥16 → 7 位 hash 落到 task）；其他 REGRESS-… → other，絕不是 task。"""
        self.assertEqual(main_merges.classify("REGRESS-1234567-x"), ("regress", "1234567"))
        self.assertEqual(main_merges.classify("REGRESS-37237a7-x"), ("regress", "37237a7"))
        self.assertEqual(main_merges.classify("REGRESS-1234-x"), ("other", "REGRESS-1234-x"))
        self.assertEqual(main_merges.classify("DEVELOP-REGRESS-37237a7-x"), ("other", "DEVELOP-REGRESS-37237a7-x"))
        self.assertEqual(main_merges.classify("SA-1-swe-2"), ("task", "SA-1"))
        self.assertIsNone(main_merges.branch_of("Merge pull request #3 from me/SA-1-backport-v0.2.0"))
        self.assertEqual(main_merges.branch_of("Merge pull request #3 from me/FIX-1-x"), "FIX-1-x")
        self.assertEqual(main_merges.branch_of("Merge branch 'SA-1-swe-2' into batch-20261209-1200"), "SA-1-swe-2")


class Migrate(Repo):
    def setUp(self):
        super().setUp()
        os.environ[L.TEST_ROOT_ENV] = str(self.root)
        self.write("oh-my-moda/docs/requirements/backlog.md", "# Backlog\n\n| ID | Source | Item | Status | Priority |\n|----|----|----|----|----|\n"
                   "| SA-40 | sa | 加入 a 功能（細節見 REQ） | Pending | High |\n| SA-47 | sa | 已做完 | Done | High |\n")

    def ticket(self, rid, text, age=0):
        p = self.ctx.handoff / f"{rid}-merge-platform.md"
        p.write_text(text)
        if age:
            self.age(p, age)
        return p

    def run_mg(self, *a):
        out = io.StringIO()
        rc = MG.main(list(a), out=out)
        return rc, out.getvalue().splitlines()

    def setup_all(self):
        w1, _ = self.branch("SA-40-swe-1", {"oh-my-moda/crates/x/src/a.rs": "\n"})
        self.ticket("SA-40", f"# SA-40 舊標題\n**Worktree:** {w1}\n舊單全文 OLDTEXT\n**大量刪除：** 舊豁免\n", age=50)
        self.branch("SA-41-swe-2", {"oh-my-moda/crates/x/src/b.rs": "\n"})
        self.git("merge", "-q", "--no-ff", "-m", "Merge branch 'SA-41-swe-2' into batch-x", "SA-41-swe-2")
        self.ticket("SA-41", "合併單\n")
        self.ticket("SA-42", "**分支：** SA-42-swe-3\n")
        self.branch("SA-43-swe-ommd", {"oh-my-moda/crates/x/src/c.rs": "\n"})
        self.ticket("SA-43", "x\n")
        self.branch("SA-44-swe-4", {"oh-my-moda/crates/x/src/d.rs": "\n"})
        self.ticket("SA-44", "x\n", age=100)
        (self.ctx.handoff / "SA-44-verify-fail.md").write_text("x\n")
        self.branch("FIX-CI-MAIN-001-coord", {"oh-my-moda/crates/x/src/e.rs": "\n"})
        self.ticket("FIX-CI-MAIN-001", "x\n")
        self.ticket("SA-45", f"**PR:** #3 u\n**分支：** SA-45-swe-5\n{task_pr.BODY_MARK}\nbody\n")
        self.ticket("SA-40-swe-1", "**分支：** SA-40-swe-1\n", age=200)   # 同分支較舊的另一張 → 重複
        self.branch("SA-46", {"oh-my-moda/crates/x/src/g.rs": "\n"})
        self.ticket("SA-46", "**分支：** SA-46\n")   # 分支不是 <ID>-… → 無法轉換
        self.branch("SA-47-swe-7", {"oh-my-moda/crates/x/src/h.rs": "\n"})
        self.ticket("SA-47", "x\n")   # backlog Done
        self.branch("SA-48-swe-8", {"oh-my-moda/crates/x/src/lib.rs": "".join(f"// {i}\n" for i in range(150))})
        self.ticket("SA-48", "x\n")   # 淨只有刪除
        big = "".join(f"// {i}\n" for i in range(10)) + "// new\n"
        self.branch("SA-49-swe-9", {"oh-my-moda/crates/x/src/lib.rs": big})
        self.ticket("SA-49", "**大量刪除：** 舊單的豁免\n")   # crates 大量刪除（−190 +1），舊豁免不沿用
        self.branch("SA-50-swe-5", {"oh-my-moda/crates/x/src/i.rs": "\n"})
        self.ticket("SA-50", f"**PR:** #9 u\n**分支：** SA-50-swe-5\n{task_pr.BODY_MARK}\nbody\n", age=300)
        self.ticket("SA-50-swe-5", "**分支：** SA-50-swe-5\n")   # B10：比 PR 紀錄新的舊合併單，同分支 → 重複（不得覆寫已開的 PR）
        self.branch("SA-51-swe-1", {"oh-my-moda/crates/x/src/j.rs": "\n"})   # 第一個 <ID>-* worktree，已合入
        self.git("merge", "-q", "--no-ff", "-m", "Merge SA-51-swe-1", "SA-51-swe-1")
        self.branch("SA-51-swe-9", {"oh-my-moda/crates/x/src/k.rs": "\n"})
        self.ticket("SA-51", "Branch: SA-51-swe-9\nWorktree: /nonexistent/SA-51-swe-9\n")   # 純文字欄（swe-redo）：以單上分支為準，不取第一個 worktree

    WANT = {"SA-40": "有效", "SA-41": "已合入", "SA-42": "不存在", "SA-43": "試跑", "SA-44": "待修", "FIX-CI-MAIN-001": "有效", "SA-45": "已有PR",
            "SA-40-swe-1": "重複", "SA-46": "無法轉換", "SA-47": "已完成", "SA-48": "待裁決", "SA-49": "待裁決", "SA-50": "已有PR", "SA-50-swe-5": "重複", "SA-51": "有效"}

    def test_classify_and_dry_run_read_only(self):
        self.setup_all()
        before = {p.name: p.read_text() for p in self.ctx.handoff.iterdir()}
        refs = self.git("for-each-ref")
        rc, lines = self.run_mg("--dry-run")
        self.assertEqual(rc, 0)
        got = {x.split()[2]: x.split()[1] for x in lines[:-1]}
        self.assertEqual(got, self.WANT)
        self.assertEqual(lines[-1], "MIGRATE DRY-RUN 有效=3 待修=1 待裁決=2 已完成=1 不存在=1 已合入=1 無法轉換=1 試跑=1 已有PR=2 重複=2")
        why = {x.split()[2]: x for x in lines[:-1]}
        self.assertIn("淨只有刪除（−50）", why["SA-48"])
        self.assertIn("淨刪除 190 行", why["SA-49"])
        self.assertIn("以 SA-50（已有PR）為準", why["SA-50-swe-5"])
        vf40 = self.ctx.handoff / "SA-40-swe-1-verify-fail.md"   # 舊單的 verify-fail 比最新單新 → 最新單改判待修
        vf40.write_text("x\n")
        rc, lines = self.run_mg()
        self.assertIn("MIGRATE 待修 SA-40 SA-40-swe-1 ", "\n".join(lines))
        vf40.unlink()
        self.assertEqual({p.name: p.read_text() for p in self.ctx.handoff.iterdir()}, before)   # 不寫、不刪合併單
        self.assertEqual(self.git("for-each-ref"), refs)

    def test_apply_title_body_lead_ticket(self):
        """B3：只對「有效」開 PR；標題取 backlog Item 第一句；說明不搬舊單全文；未轉換項目彙整成一張 lead 單。"""
        self.setup_all()
        calls = []

        def fake_open(ctx, rid, br, title, body):
            calls.append((rid, br, title, body))
            return f"TASKPR OPEN #1 u {H1}"
        with mock.patch.object(task_pr, "open_pr", fake_open):
            rc, lines = self.run_mg("--apply")
        self.assertEqual(rc, 0, lines)
        self.assertEqual(sorted((c[0], c[1]) for c in calls), [("FIX-CI-MAIN-001", "FIX-CI-MAIN-001-coord"), ("SA-40", "SA-40-swe-1"), ("SA-51", "SA-51-swe-9")])
        sa40 = next(c for c in calls if c[0] == "SA-40")
        self.assertEqual(sa40[2], "加入 a 功能")
        self.assertNotIn("OLDTEXT", sa40[3])
        self.assertNotIn("**大量刪除：**", sa40[3])
        self.assertIn("oh-my-moda/crates/x/src/a.rs", sa40[3])
        self.assertEqual(next(c for c in calls if c[0] == "FIX-CI-MAIN-001")[2], "FIX-CI-MAIN-001（積存合併單轉換）")
        lead = sorted(self.ctx.handoff.glob("MIGRATE-*-lead.md"))
        self.assertEqual(len(lead), 1)
        self.assertTrue(lines[-1].startswith(f"MIGRATE APPLY opened=3 failed=0 lead={lead[0]} "), lines[-1])
        text = lead[0].read_text()
        for rid in ("SA-41", "SA-42", "SA-46", "SA-48", "SA-49"):
            self.assertIn(f"| {rid} |", text)
        for rid in ("SA-40", "SA-43", "SA-45", "SA-47", "SA-50"):
            self.assertNotIn(f"| {rid} |", text)
        self.assertTrue(text.rstrip().endswith("## Reply"))
        with mock.patch.object(task_pr, "open_pr", fake_open):
            self.run_mg("--apply")
        self.assertEqual(lead[0].read_text().count("## 積存合併單轉換"), 2, "同日重跑：追加一段，不另開單")
        self.assertEqual(lead[0].read_text().count("## Reply"), 1)

    def test_apply_refused_during_batch(self):
        self.setup_all()
        (self.ctx.handoff / "BATCH-20261210-1200-platform.md").write_text("x\n")
        with mock.patch.object(task_pr, "open_pr", side_effect=AssertionError("不得開 PR")):
            rc, lines = self.run_mg("--apply")
        self.assertEqual(rc, 2)
        self.assertTrue(lines[-1].startswith("MIGRATE ERROR 有進行中的批次"), lines[-1])
        self.write("docs/batches/20261210-1200.md", "done\n")
        self.commit("batch done")
        self.assertIsNone(MG.batch_in_progress(self.ctx))

    def test_rerun_after_apply_does_not_touch_open_pr(self):
        """B10 端到端：第一次 --apply 開了 PR（紀錄寫回 SA-60），同分支另一張舊單在重跑時判「重複」，不再呼叫 open_pr。"""
        self.branch("SA-60-swe-6", {"oh-my-moda/crates/x/src/j.rs": "\n"})
        self.ticket("SA-60", "**分支：** SA-60-swe-6\n", age=100)
        self.ticket("SA-60-swe-6", "**分支：** SA-60-swe-6\n", age=200)
        rc, lines = self.run_mg()
        self.assertEqual({x.split()[2]: x.split()[1] for x in lines[:-1]}, {"SA-60": "有效", "SA-60-swe-6": "重複"})
        self.ticket("SA-60", f"**PR:** #5 u\n**分支：** SA-60-swe-6\n{task_pr.BODY_MARK}\nbody\n", age=300)   # 模擬 --apply 寫回的 PR 紀錄（比舊單舊）
        with mock.patch.object(task_pr, "open_pr", side_effect=AssertionError("不得開 PR")):
            rc, lines = self.run_mg("--apply")
        self.assertEqual(rc, 0, lines)
        self.assertEqual({x.split()[2]: x.split()[1] for x in lines[:-1] if not x.startswith("MIGRATE APPLY")}, {"SA-60": "已有PR", "SA-60-swe-6": "重複"})

    def test_no_root_flag(self):
        with self.assertRaises(SystemExit):
            with contextlib.redirect_stderr(io.StringIO()):
                MG.main(["--root", str(self.root), "--dry-run"])


class PumpTaskPR(Repo):
    def setUp(self):
        super().setUp()
        self.ctx.pump_dir.mkdir(parents=True, exist_ok=True)

    def test_land_merged_tasks_query_and_mergedat(self):
        """B8：只查 task／fix 分支的 PR、--limit 200；mergedAt 解析不到 → 記一次警告並略過（不當 0）；超過 7 天略過；已收尾略過。"""
        now = time.time()
        iso = lambda sec: time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(now - sec))  # noqa: E731
        base = {"author": {"login": "me"}, "isCrossRepository": False, "baseRefName": "main", "headRefOid": H1}
        prs = [{**base, "number": 1, "headRefName": "SA-1-swe-1", "mergedAt": iso(60)},
               {**base, "number": 2, "headRefName": "pr/x", "mergedAt": iso(60)},
               {**base, "number": 3, "headRefName": "SA-3-swe-3", "mergedAt": "garbage"},
               {**base, "number": 4, "headRefName": "SA-4-swe-4", "mergedAt": iso(8 * 86400)},
               {**base, "number": 5, "headRefName": "RELEASE-v0.2.0-x", "mergedAt": iso(60)},
               {**base, "number": 6, "headRefName": "SA-6-swe-6", "mergedAt": iso(60)},
               {**base, "number": 7, "headRefName": "SA-7-swe-7", "mergedAt": iso(60), "author": {"login": "other"}}]
        (self.ctx.pump_dir / "task-landed-6").write_text(H1)
        seen, ran = [], []
        with mock.patch.object(L, "run_json", side_effect=lambda cmd, **k: seen.append(cmd) or prs), \
             mock.patch.object(L, "run", side_effect=lambda cmd, **k: ran.append(cmd[-1]) or (0, "PR MERGED #x y\n", "")):
            rows = pr_pump.land_merged_tasks(self.ctx, "me", "pr-merge.sh", now)
        self.assertIn("200", seen[0])
        self.assertEqual([r[0] for r in rows], ["1", "5"])
        self.assertEqual(ran, ["SA-1-swe-1", "RELEASE-v0.2.0-x"])
        self.assertTrue((self.ctx.pump_dir / "task-mergedat-warn-3").exists())
        log = self.ctx.log_file.read_text()
        self.assertEqual(log.count("PR #3（SA-3-swe-3）的 mergedAt 無法解析"), 1)
        with mock.patch.object(L, "run_json", return_value=prs), mock.patch.object(L, "run", return_value=(0, "", "")):
            pr_pump.land_merged_tasks(self.ctx, "me", "pr-merge.sh", now + 700)
        self.assertEqual(self.ctx.log_file.read_text().count("mergedAt 無法解析"), 1, "警告只記一次")
        self.assertIsNone(pr_pump.merged_age("garbage", now))
        self.assertIsNone(pr_pump.merged_age("2026-12-10T00:00:00", now), "沒有時區 → 不採用")

    def test_main_direct(self):
        """A6：規則 7b 以 merge 第二親代＝PR 紀錄的 head（或 pr-merge.sh 記錄的 merge commit）判定經 PR 合入；不比對標題（偽造標題擋得下）。"""
        since = int(time.time()) + 5   # 之後的 commit 都在 since 之後；假 repo 的初始 commit（也動到 crates）在之前
        os.environ["GIT_COMMITTER_DATE"] = f"@{since + 5} +0000"
        self.addCleanup(os.environ.pop, "GIT_COMMITTER_DATE", None)
        _, h = self.branch("SA-70-swe-1", {"oh-my-moda/crates/x/src/a.rs": "\n"})
        self.git("merge", "-q", "--no-ff", "-m", "Merge pull request #5 from me/SA-70-swe-1", "SA-70-swe-1")
        (self.ctx.handoff / "SA-70-merge-platform.md").write_text(f"**分支：** SA-70-swe-1\n**Head：** {h}\n{L.BODY_MARK}\nb\n")
        self.assertEqual(pr_pump.main_direct(self.ctx, since), "")
        self.branch("SA-71-swe-2", {"oh-my-moda/crates/x/src/b.rs": "\n"})
        self.git("merge", "-q", "--no-ff", "-m", "Merge pull request #6 from me/SA-71-swe-2", "SA-71-swe-2")   # 標題像 PR，但沒有 PR 紀錄
        self.write("oh-my-moda/crates/x/src/c.rs", "\n")
        direct = self.commit("direct commit")
        self.write("docs/x.md", "x\n")
        self.commit("doc only")
        out = pr_pump.main_direct(self.ctx, since)
        self.assertIn(direct[:7], out)
        self.assertIn("Merge pull request #6", out)
        self.assertNotIn("#5", out)
        self.assertNotIn("doc only", out)
        (self.ctx.pump_dir / "task-landed-6").write_text(self.git("rev-parse", "HEAD~2") + "\n")
        self.assertNotIn("#6", pr_pump.main_direct(self.ctx, since))
        self.assertEqual(pr_pump.main_direct(self.ctx, since + 100), "", "早於 since 的不算")
        r = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "pr_pump.py"), "--root", str(self.root), "main-direct", "--since-epoch", str(since)],
                           capture_output=True, text=True)
        self.assertIn(direct[:7], r.stdout)

    def _changelog_merge(self, main_direct_code=False, changelog_code=False):
        """changelog-x 從 main 開出 → main 經 PR 合入程式碼（可再加直接提交）→ main 併入 changelog-x → 主 tree 快轉 main；沒有 origin/main（尚未推送）。
        → (since, 直接提交的 hash 或 None, 合併 commit 的 hash)"""
        since = int(time.time()) + 5
        os.environ["GIT_COMMITTER_DATE"] = f"@{since + 5} +0000"
        self.addCleanup(os.environ.pop, "GIT_COMMITTER_DATE", None)
        files = {"docs/changelog.md": "v\n"}
        if changelog_code:
            files["oh-my-moda/crates/x/src/z.rs"] = "\n"
        w, _ = self.branch("changelog-x", files)
        _, h = self.branch("SA-80-swe-1", {"oh-my-moda/crates/x/src/a.rs": "\n"})
        self.git("merge", "-q", "--no-ff", "-m", "Merge pull request #8 from me/SA-80-swe-1", "SA-80-swe-1")
        (self.ctx.handoff / "SA-80-merge-platform.md").write_text(f"**分支：** SA-80-swe-1\n**Head：** {h}\n{L.BODY_MARK}\nb\n")
        direct = None
        if main_direct_code:
            self.write("oh-my-moda/crates/x/src/d.rs", "\n")
            direct = self.commit("direct on main")
        self.git("merge", "-q", "--no-edit", "main", cwd=w)
        merge = self.git("rev-parse", "HEAD", cwd=w)
        self.git("merge", "-q", "--ff-only", "changelog-x")
        self.assertEqual(self.git("rev-parse", "main"), merge)
        return since, direct, merge

    def test_main_direct_changelog_merge(self):
        """⑤ main 經 PR 合入程式碼後併入 changelog-x、快轉 main、尚未推送 → 合併 commit 與第二親代程式碼無差異，不報（d0654a3、9ff875d）。"""
        since, _, merge = self._changelog_merge()
        self.assertEqual(pr_pump.main_direct(self.ctx, since), "")

    def test_main_direct_changelog_merge_direct_on_main_side(self):
        """⑤ 不可只跳過：第二親代那側直接提交的程式碼照報；合併 commit 本身不報。"""
        since, direct, merge = self._changelog_merge(main_direct_code=True)
        out = pr_pump.main_direct(self.ctx, since)
        self.assertIn(direct[:7], out)
        self.assertNotIn(merge[:7], out)
        self.assertNotIn("#8", out)
        self.assertEqual(out.count("；"), 1, out)

    def test_main_direct_changelog_branch_code(self):
        """changelog 分支自己改了 crates → 合併 commit 與第二親代有差異 → 報出合併 commit。"""
        since, _, merge = self._changelog_merge(changelog_code=True)
        out = pr_pump.main_direct(self.ctx, since)
        self.assertIn(merge[:7], out)
        self.assertNotIn("#8", out)

    def test_main_ci_triage(self):
        """C4：合入後 main CI 轉紅（相對合併前基準是新失敗）→ MAIN-CI-fail-<sha>-triage.md；不 revert。PASS → 只記錄。"""
        m = self.git("rev-parse", "HEAD")
        self.write("scripts/ci-result.sh", f'echo "$*" >> {self.tmp.name}/ci.log; echo "CI FAIL test x"; exit "$(cat {self.tmp.name}/ci.rc)"\n')
        pathlib.Path(self.tmp.name, "ci.rc").write_text("1")
        (self.ctx.pump_dir / "task-landed-8").write_text(m + "\n")
        pr_pump.main_ci(self.ctx, time.time())
        t = self.ctx.handoff / f"MAIN-CI-fail-{m[:12]}-triage.md"
        self.assertTrue(t.exists())
        self.assertIn("不自動 revert", t.read_text())
        self.assertIn(f"--sha {m} --timeout 0 --baseline {m}^1", pathlib.Path(self.tmp.name, "ci.log").read_text())
        self.assertEqual(self.git("rev-parse", "HEAD"), m)
        pr_pump.main_ci(self.ctx, time.time() + 700)
        self.assertEqual(len(pathlib.Path(self.tmp.name, "ci.log").read_text().splitlines()), 1, "判定過就不再查")
        pathlib.Path(self.tmp.name, "ci.rc").write_text("2")   # 尚未完成 → 不寫判定，下一輪再查
        (self.ctx.pump_dir / "task-landed-9").write_text(m + "\n")
        pr_pump.main_ci(self.ctx, time.time())
        self.assertFalse((self.ctx.pump_dir / "task-mainci-9").exists())
        pathlib.Path(self.tmp.name, "ci.rc").write_text("0")
        pr_pump.main_ci(self.ctx, time.time() + 700)
        self.assertTrue((self.ctx.pump_dir / "task-mainci-9").read_text().startswith("PASS"))

    def test_metrics(self):
        """C7：dashboard 的 open task PR 數、24 小時內合入數。"""
        pr_pump.results_path(self.ctx).write_text(f"1\tSA-1-a\t{H1}\tPR WAIT #1 u {H1}\t\n2\tpr/x\t{H1}\tPR WAIT\t\n"
                                                  f"3\tFIX-1-x\t{H1}\tPR APPROVED #3\t\n4\tSA-4-a\t{H1}\tPR MERGED（未收尾）\t\n")
        (self.ctx.pump_dir / "task-landed-1").write_text(H1)
        old = self.ctx.pump_dir / "task-landed-2"
        old.write_text(H1)
        self.age(old, 2 * 86400)
        self.assertEqual(pr_pump.metrics(self.ctx), '{"open_task_prs": 2, "merged_24h": 1}')
        self.assertIn("pr_pump.py\" --root \"$ROOT\" metrics", (SCRIPTS / "dashboard-data.sh").read_text())

    def test_batch_skip_taskpr(self):
        """C3：批次表格中合併單是 task_pr.py 的 PR 紀錄（BODY_MARK）→ 不進批次；batch-merge.sh 經此過濾。"""
        rec = self.ctx.handoff / "SA-1-merge-platform.md"
        rec.write_text(f"**分支：** SA-1-a\n{L.BODY_MARK}\nb\n")
        old = self.ctx.handoff / "SA-2-merge-platform.md"
        old.write_text("合併單\n")
        rows = [f"SA-1\t{rec}\tSA-1-a", f"SA-2\t{old}\tSA-2-a", "SA-3\thandoff/SA-1-merge-platform.md\tSA-3-a"]
        self.assertEqual(L.batch_skip_taskpr(self.ctx, rows), ([rows[1]], ["SA-1", "SA-3"]))
        r = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "pr_lib.py"), "--root", str(self.root), "batch-skip-taskpr"],
                           input="\n".join(rows) + "\n", capture_output=True, text=True)
        self.assertEqual(r.stdout, rows[1] + "\n")
        self.assertIn("SKIP SA-1", r.stderr)
        self.assertIn('batch_table "$bf" | python3 -I "$ROOT/scripts/py/pr_lib.py" --root "$ROOT" batch-skip-taskpr', (SCRIPTS / "batch-merge.sh").read_text())


if __name__ == "__main__":
    unittest.main()

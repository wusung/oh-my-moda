"""PR-PER-TASK（swe 的 task PR）單元測試：task 分級、merge-guard 規則（task_guard.py）、本機 main 同步（pr_lib.sync_main）、
衝突路由與收尾推送（pr_pump.scan）、task_pr.py 開 PR、積存合併單轉換（migrate_merge_tickets.py）。gh、herdr、gitleaks、push-remote.sh 一律用假的。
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

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import migrate_merge_tickets as MG  # noqa: E402
import pr_lib as L  # noqa: E402
import pr_policy as P  # noqa: E402
import pr_pump  # noqa: E402
import task_guard as G  # noqa: E402
import task_pr  # noqa: E402

ENV = {"GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
       "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid"}
H1 = "a" * 40


class Repo(unittest.TestCase):
    """拋棄式 git repo（main 一個 commit：oh-my-moda/crates/x/src/lib.rs 200 行）。"""
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name) / "repo"
        self.root.mkdir()
        self._env = {k: os.environ.get(k) for k in [*ENV, "PATH"]}
        os.environ.update(ENV)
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
        self.tmp.cleanup()

    def git(self, *a, cwd=None):
        return subprocess.run(["git", "-C", str(cwd or self.root), *a], capture_output=True, text=True, check=True).stdout.strip()

    def write(self, rel, text, base=None):
        p = pathlib.Path(base or self.root) / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")

    def commit(self, msg, cwd=None):
        self.git("add", "-A", cwd=cwd)
        self.git("commit", "-qm", msg, cwd=cwd)
        return self.git("rev-parse", "HEAD", cwd=cwd)

    def branch(self, name, files, msg=None):
        """從 main 開分支（worktree 在 <tmp>/wt/<name>，同 oh-my-moda-wt/<分支> 慣例），寫 files（路徑 → 內容；None＝刪除）並 commit。"""
        w = pathlib.Path(self.tmp.name) / "wt" / name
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


class Kinds(unittest.TestCase):
    def test_task_branch(self):
        for b in ["SA-200-swe-1121", "D-15-x", "SA-204b-swe-3", "BOOT-4-a.b_c"]:
            with self.subTest(b=b):
                self.assertTrue(L.is_task_branch(b))
                self.assertEqual(L.branch_kind(b), "task")
        for b in ["SA-200", "SA-200-swe-ommd", "pr/x", "batch-20261209-1200", "RELEASE-v0.2.0-x", "FIX-CI-MAIN-001-coord",
                  "DEVELOP-REGRESS-37237a7-x", "sa-1-x", "SA-1-a/b", "SA-1-" + "x" * 81, ""]:
            with self.subTest(b=b):
                self.assertFalse(L.is_task_branch(b))
        self.assertEqual(L.task_id("SA-204b-swe-3"), "SA-204b")
        self.assertEqual(L.branch_kind("pr/x"), "pr")
        self.assertEqual(L.branch_kind("batch-20261209-1200"), "batch")
        self.assertEqual(L.review_fmt("task"), L.review_fmt("batch"))

    def test_policy_task_equals_batch(self):
        for p in ["oh-my-moda/crates/x/src/main.rs", "oh-my-moda/Cargo.toml", "README.md", "docs/usage.md", "oh-my-moda/docs/a.md"]:
            with self.subTest(p=p):
                self.assertEqual(P.classify_paths([p], "task")[0], "auto")
        for p in ["scripts/py/pr_merge.py", ".github/workflows/ci.yml", "AGENTS.md", "scripts/hooks/git-guard.sh", "x/api-key.md"]:
            with self.subTest(p=p):
                self.assertEqual(P.classify_paths([p], "task")[0], "user-merge")
        self.assertEqual(P.classify_paths(["oh-my-moda/crates/x/src/main.rs"], "pr")[0], "user-merge")   # pr/* 仍不得含程式碼
        with self.assertRaises(ValueError):
            P.classify_paths(["a"], "bogus")


class Guard(Repo):
    def guard(self, head, body="", lint=False):
        return G.check(str(self.root), "main", head, body, lint=lint)[0]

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

    def test_no_code_and_doc_only(self):
        _, h = self.branch("SA-4-a", {"docs/x.md": "doc\n"})
        f = self.guard(h)
        self.assertTrue(f and "crates/ 沒有任何改動" in f[0])
        self.assertEqual(self.guard(h, "**純文件：** 是\n"), [])
        self.assertEqual(self.guard(h, "說明\n**純文件:** 是（只改文件）\n"), [])
        self.assertTrue(self.guard(h, "**純文件：** 否\n"))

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
    def scan(self, rows):
        self.ctx.pump_dir.mkdir(parents=True, exist_ok=True)
        (self.ctx.pump_dir / "prq-scan.started").touch()
        pr_pump.results_path(self.ctx).write_text("".join("\t".join(r) + "\n" for r in rows))
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            pr_pump.scan(self.ctx, "")
        return [x.split("\t") for x in buf.getvalue().splitlines()]

    def herdr(self, tabs, panes):
        self.fakebin("herdr", f"""case "$1 $2" in
  "tab list") echo '{{"result":{{"tabs":{tabs}}}}}' ;;
  "pane list") echo '{{"result":{{"panes":{panes}}}}}' ;;
esac""")

    def test_conflict_to_swe_tab(self):
        self.branch("SA-10-swe-7", {"oh-my-moda/crates/x/src/c.rs": "\n"})
        self.herdr('[{"tab_id":"t1","label":"swe-7"},{"tab_id":"t2","label":"swe-8"}]',
                   '[{"pane_id":"wD:pA","tab_id":"t1"},{"pane_id":"wD:pB","tab_id":"t2"}]')
        out = self.scan([("12", "SA-10-swe-7", H1, f"PR WAIT #12 u {H1} conflict（與 main 衝突）", "")])
        self.assertEqual([x[:3] for x in out], [[f"swe-taskconflict-12-{H1[:12]}", "1800", "wD:pA"]])
        self.assertIn("git -C", out[0][3])
        self.assertIn("merge main", out[0][3])
        self.assertIn("task_pr.py open SA-10", out[0][3])

    def test_conflict_by_dispatch_ticket(self):
        self.herdr('[{"tab_id":"t2","label":"swe-8"}]', '[{"pane_id":"wD:pB","tab_id":"t2"}]')
        (self.ctx.handoff / "SA-11-swe-8.md").write_text("x")
        out = self.scan([("13", "SA-11-swe-3", H1, f"PR WAIT #13 u {H1} conflict（x）", "")])
        self.assertEqual(out[0][2], "wD:pB")

    def test_conflict_no_tab_to_lead(self):
        self.herdr('[{"tab_id":"t3","label":"swe-ommd"}]', '[{"pane_id":"wD:pC","tab_id":"t3"}]')
        out = self.scan([("14", "SA-12-swe-9", H1, f"PR WAIT #14 u {H1} conflict（x）", "")])
        self.assertEqual([x[:3] for x in out], [[f"lead-taskconflict-14-{H1[:12]}", "1800", L.LEAD_PANE]])
        self.assertIn("請派 swe", out[0][3])

    def test_plain_wait_and_pr_branch_no_push(self):
        self.herdr("[]", "[]")
        self.assertEqual(self.scan([("15", "SA-13-a", H1, f"PR WAIT #15 u {H1}", ""),
                                    ("16", "pr/x", H1, f"PR WAIT #16 u {H1} conflict（x）", "")]), [])

    def test_done_platform_and_pm(self):
        self.herdr("[]", "[]")
        (self.ctx.handoff / "PR-20-done-platform.md").write_text("x\n## Reply\n")
        (self.ctx.handoff / "PR-21-done-platform.md").write_text("x\n## Reply\n**收尾完成：** 2026-12-09\n")
        pm = self.ctx.handoff / "PR-22-review-fail-pm.md"
        pm.write_text("x\n## Reply\n")
        out = self.scan([("22", "SA-14-a", H1, f"PR REJECTED #22 Request changes {pm}", "")])
        self.assertEqual(sorted(x[2] for x in out), sorted([L.PM_PANE, L.PLAT_PANE]))
        self.assertTrue(any(x[0] == "platform-PR-20-done-platform" for x in out))
        pm.write_text("x\n## Reply\n**裁決完成：** ok\n")
        self.assertEqual([x[2] for x in self.scan([("22", "SA-14-a", H1, f"PR REJECTED #22 Request changes {pm}", "")])], [L.PLAT_PANE])


class TaskPrOpen(Repo):
    def setUp(self):
        super().setUp()
        self.log = pathlib.Path(self.tmp.name) / "log"
        self.write("scripts/push-remote.sh", f'echo "$OMMD_PR_PUSH $*" >> {self.log}; echo "PUSH OK $*"\n')
        self.commit("push stub")
        self.fakebin("gitleaks", 'grep -q LEAKME && exit 1; exit 0')
        self.fakebin("gh", f'''echo "gh $*" >> {self.log}
case "$1 $2" in
  "api user") echo me ;;
  "pr list") cat {self.tmp.name}/prs.json 2>/dev/null || echo '[]' ;;
  "pr create") cat > {self.tmp.name}/body; echo "https://github.com/me/repo/pull/41" ;;
  "pr edit") cat > {self.tmp.name}/body ;;
esac''')
        os.environ.pop("PR_GH_LOGIN", None)
        L._CACHE.clear()
        self.wt, self.h = self.branch("SA-30-swe-5", {"oh-my-moda/crates/x/src/t.rs": "\n"})

    def open_(self, *a, **k):
        try:
            return task_pr.open_pr(self.ctx, *a, **k)
        except task_pr.Fail as e:
            return f"FAIL {e}"

    def test_rejects(self):
        self.assertIn("ID 須為", self.open_("sa-30", "SA-30-swe-5", "t", "b"))
        self.assertIn("不是 SA-31", self.open_("SA-31", "SA-30-swe-5", "t", "b"))
        self.assertIn("沒有本機分支", self.open_("SA-30", "SA-30-nope", "t", "b"))
        self.assertIn("試跑", self.open_("SA-30", "SA-30-swe-ommd", "t", "b"))
        self.assertIn("標題須為", self.open_("SA-30", "SA-30-swe-5", "a\nb", "b"))
        self.assertIn("沒有 PR 說明", self.open_("SA-30", "SA-30-swe-5", "t", None))
        self.assertIn("gitleaks", self.open_("SA-30", "SA-30-swe-5", "t", "x LEAKME"))
        self.write("oh-my-moda/crates/x/src/t.rs", "dirty\n", base=self.wt)
        self.assertIn("未 commit", self.open_("SA-30", "SA-30-swe-5", "t", "b"))
        self.git("checkout", "--", ".", cwd=self.wt)
        self.git("branch", "SA-30-empty", "main")
        self.assertIn("沒有 main 以外的 commit", self.open_("SA-30", "SA-30-empty", "t", "b"))
        self.assertFalse((self.ctx.handoff / "SA-30-merge-platform.md").exists())
        self.assertFalse(self.log.exists() and "pr create" in self.log.read_text())

    def test_open_then_reuse(self):
        r = self.open_("SA-30", None, "加 t", "**Task ID:** SA-30\n驗收條件：x\n", cwd=self.wt)
        self.assertEqual(r, f"TASKPR OPEN #41 https://github.com/me/repo/pull/41 {self.h}")
        log = self.log.read_text()
        self.assertIn(" \n", log.splitlines()[0] + "\n")   # 推 main：不帶 OMMD_PR_PUSH
        self.assertIn("1 --branch SA-30-swe-5 --quiet", log)
        self.assertIn("gh pr create --base main --head SA-30-swe-5 --title [SA-30] 加 t --body-file -", log)
        self.assertIn("Generated with [Claude Code]", (pathlib.Path(self.tmp.name) / "body").read_text())
        rec = (self.ctx.handoff / "SA-30-merge-platform.md").read_text()
        for s in ["**PR:** #41 https://github.com/me/repo/pull/41", "**分支：** SA-30-swe-5", f"**Worktree:** {self.wt}", f"**Head：** {self.h}",
                  "**標題：** 加 t", task_pr.BODY_MARK, "驗收條件：x"]:
            self.assertIn(s, rec)
        self.assertEqual(L.task_record(self.ctx, "SA-30-swe-5").name, "SA-30-merge-platform.md")
        pathlib.Path(self.tmp.name, "prs.json").write_text('[{"number":41,"url":"https://github.com/me/repo/pull/41","baseRefName":"main",'
                                                         '"isCrossRepository":false,"author":{"login":"me"}}]')
        r = self.open_("SA-30", "SA-30-swe-5")
        self.assertTrue(r.startswith("TASKPR OPEN #41 "), r)
        self.assertIn("gh pr edit 41 --title [SA-30] 加 t --body-file -", self.log.read_text())
        self.assertIn("驗收條件：x", (pathlib.Path(self.tmp.name) / "body").read_text())


class BatchMergesTaskPR(Repo):
    """lib-release.sh batch_merges（release.sh 本線任務、rc 報告「- 任務：」→ promote_gate.py --ids 的唯一來源）認得 task PR 的 merge commit。
    promote_gate.py／release_notes.py 不自己解析 merge commit（任務清單由 release.sh 傳入／讀 changelog），Python 端沒有另一套取法。"""
    def merges(self):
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

    def test_task_pr_merge_and_local_sync_commit(self):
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
        got, sa951 = self.merges()
        self.assertEqual(got, sorted([(m1, "task", "SA-951"), (m2, "task", "SA-952")]))
        self.assertEqual(sa951, [m1])


class Migrate(Repo):
    def ticket(self, rid, text):
        p = self.ctx.handoff / f"{rid}-merge-platform.md"
        p.write_text(text)
        return p

    def test_classify_and_dry_run_read_only(self):
        w1, _ = self.branch("SA-40-swe-1", {"oh-my-moda/crates/x/src/a.rs": "\n"})
        self.ticket("SA-40", f"# SA-40 加 a\n**Worktree:** {w1}\n")
        self.branch("SA-41-swe-2", {"oh-my-moda/crates/x/src/b.rs": "\n"})
        self.git("merge", "-q", "--no-ff", "-m", "Merge branch 'SA-41-swe-2' into batch-x", "SA-41-swe-2")
        self.ticket("SA-41", "合併單\n")
        self.ticket("SA-42", "**分支：** SA-42-swe-3\n")
        self.branch("SA-43-swe-ommd", {"oh-my-moda/crates/x/src/c.rs": "\n"})
        self.ticket("SA-43", "x\n")
        self.branch("SA-44-swe-4", {"oh-my-moda/crates/x/src/d.rs": "\n"})
        t = self.ticket("SA-44", "x\n")
        vf = self.ctx.handoff / "SA-44-verify-fail.md"
        vf.write_text("x\n")
        os.utime(t, (time.time() - 100, time.time() - 100))
        self.branch("FIX-CI-MAIN-001-coord", {"oh-my-moda/crates/x/src/e.rs": "\n"})
        self.ticket("FIX-CI-MAIN-001", "x\n")
        self.ticket("SA-45", f"**PR:** #3 u\n{task_pr.BODY_MARK}\nbody\n")
        old = self.ticket("SA-40-swe-1", "**分支：** SA-40-swe-1\n")   # 同分支較舊的另一張 → 重複
        os.utime(old, (time.time() - 200, time.time() - 200))
        before = {p.name: p.read_text() for p in self.ctx.handoff.iterdir()}
        refs = self.git("for-each-ref")
        out = io.StringIO()
        self.assertEqual(MG.main(["--root", str(self.root), "--dry-run"], out=out), 0)
        lines = out.getvalue().splitlines()
        got = {x.split()[2]: x.split()[1] for x in lines[:-1]}
        self.assertEqual(got, {"SA-40": "有效", "SA-41": "過期", "SA-42": "過期", "SA-43": "試跑", "SA-44": "待修",
                               "FIX-CI-MAIN-001": "無法轉換", "SA-45": "已有PR", "SA-40-swe-1": "重複"})
        self.assertEqual(lines[-1], "MIGRATE DRY-RUN 有效=1 待修=1 過期=2 無法轉換=1 試跑=1 已有PR=1 重複=1")
        vf40 = self.ctx.handoff / "SA-40-swe-1-verify-fail.md"   # 舊單的 verify-fail 比最新單新 → 最新單改判待修
        vf40.write_text("x\n")
        os.utime(self.ctx.handoff / "SA-40-merge-platform.md", (time.time() - 50, time.time() - 50))
        out = io.StringIO()
        MG.main(["--root", str(self.root)], out=out)
        self.assertIn("MIGRATE 待修 SA-40 SA-40-swe-1 ", out.getvalue())
        vf40.unlink()
        self.assertEqual({p.name: p.read_text() for p in self.ctx.handoff.iterdir()}, before)   # 不寫、不刪合併單
        self.assertEqual(self.git("for-each-ref"), refs)
        self.assertEqual(MG.title_of(self.ctx.handoff / "SA-40-merge-platform.md", "SA-40"), "SA-40 加 a")
        body = MG.pr_body(self.ctx, self.ctx.handoff / "SA-40-merge-platform.md", "SA-40-swe-1")
        self.assertIn("積存合併單轉換", body)
        self.assertIn("oh-my-moda/crates/x/src/a.rs", body)


if __name__ == "__main__":
    unittest.main()

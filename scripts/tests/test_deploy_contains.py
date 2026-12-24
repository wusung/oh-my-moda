"""scripts/py/deploy_contains.py 的 unittest（派 qa 前核對任務在部署內；DEPLOYED-PRECHECK 2026-12-20）。
git 用暫存 repo（main 分支），PR 合併以 `git merge --no-ff -m "Merge pull request #N from o/<branch>"` 模擬；
部署紀錄與合併清單寫在暫存狀態目錄（--state）。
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
PY = SCRIPTS / "py" / "deploy_contains.py"


class DeployContains(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name) / "repo"
        self.state = pathlib.Path(self.tmp.name) / "state"
        self.root.mkdir()
        self.state.mkdir()
        self.git("init", "-q", "-b", "main")
        self.write("README", "x\n")
        self.commit("init")

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *a):
        e = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t", "GIT_COMMITTER_NAME": "t",
             "GIT_COMMITTER_EMAIL": "t@t"}
        return subprocess.run(["git", "-C", str(self.root), *a], check=True, capture_output=True, text=True,
                              env=e).stdout.strip()

    def write(self, rel, text):
        p = self.root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        with open(p, "a", encoding="utf-8") as f:
            f.write(text)

    def commit(self, msg):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", msg)
        return self.git("rev-parse", "HEAD")

    def pr_merge(self, n, branch, rel="oh-my-moda/crates/a.rs"):
        """branch 上改 rel 一個 commit，以 GitHub 樣式 merge 標題併入 main → (合併 sha, 分支 commit sha)。"""
        self.git("checkout", "-q", "-b", branch)
        self.write(rel, f"{branch}\n")
        c = self.commit(f"{branch}: 改 {rel}")
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "--no-ff", "-m", f"Merge pull request #{n} from o/{branch}", branch)
        return self.git("rev-parse", "HEAD"), c

    def deploy(self, h, semver=""):
        (self.state / "deployed.json").write_text(json.dumps({"hash": h[:9], "semver": semver}), encoding="utf-8")

    def cli(self, *ids):
        p = subprocess.run([sys.executable, "-I", str(PY), "--root", str(self.root), "--state", str(self.state), *ids],
                           capture_output=True, text=True, check=False)
        return p.returncode, p.stdout.strip().splitlines()

    def test_merged_after_deploy_is_missing(self):
        """部署後才合入 main（SA-251 PR #399）→ MISSING、exit 1，訊息帶部署 hash。"""
        d = self.git("rev-parse", "HEAD")
        self.deploy(d)
        m, _ = self.pr_merge(399, "SA-251-swe-1")
        rc, out = self.cli("SA-251")
        self.assertEqual(rc, 1)
        self.assertEqual(out, [f"DEPLOY-MISSING SA-251 標 Deployed 但不在部署 {d[:9]}（未含 {m[:9]}）"])

    def test_ancestor_is_in(self):
        self.pr_merge(1, "SA-1-swe-1")
        self.deploy(self.git("rev-parse", "HEAD"))
        rc, out = self.cli("SA-1")
        self.assertEqual(rc, 0)
        self.assertRegex(out[0], r"^DEPLOY-IN SA-1 [0-9a-f]{9} 祖先$")

    def test_latest_fix_must_be_in(self):
        """第一個合併在部署內、後續修正合併不在 → MISSING（測舊執行檔會假 FAIL）。"""
        self.pr_merge(1, "SA-2-swe-1")
        self.deploy(self.git("rev-parse", "HEAD"))
        m2, _ = self.pr_merge(2, "SA-2-swe-2")
        rc, out = self.cli("SA-2")
        self.assertEqual(rc, 1)
        self.assertIn(m2[:9], out[0])

    def release_branch_from(self, base):
        self.git("checkout", "-q", "-b", "release/v0.8.0", base)

    def test_release_cherry_pick_is_in(self):
        """main 合併在切點後，release 線 cherry-pick 帶入（SA-113 72e486c29 → b4cfeded2）→ IN。"""
        base = self.git("rev-parse", "HEAD")
        _m, c = self.pr_merge(396, "SA-113-swe-1")
        self.release_branch_from(base)
        self.git("cherry-pick", "-x", c)
        tip = self.git("rev-parse", "HEAD")
        self.git("checkout", "-q", "main")
        self.deploy(tip)
        rc, out = self.cli("SA-113")
        self.assertEqual(rc, 0)
        self.assertEqual(out, [f"DEPLOY-IN SA-113 {tip[:9]} cherry-pick {c[:9]}"])

    def test_acceptance_only_commit_not_missing(self):
        """只改 oh-my-moda/tests/acceptance/ 的 commit（D-164 0c0a7664a「test(acceptance): 新建 D-164.sh」）不在部署
        → 不算產品改動：單獨存在 → EXEMPT；與已部署的產品修正並存 → IN（DEPLOYED-PRECHECK-acceptance-script）。"""
        self.write("oh-my-moda/crates/a.rs", "fix\n")
        self.commit("D-164: 修 scratchpad 豁免")
        d = self.git("rev-parse", "HEAD")
        self.deploy(d)
        self.write("oh-my-moda/tests/acceptance/D-164.sh", "x\n")
        self.commit("test(acceptance): 新建 D-164.sh")
        self.assertEqual(self.cli("D-164"), (0, [f"DEPLOY-IN D-164 {d[:9]} 祖先"]))
        self.write("oh-my-moda/tests/acceptance/D-166.sh", "x\n")
        self.commit("test(acceptance): 新建 D-166.sh")
        self.assertEqual(self.cli("D-166"), (0, ["DEPLOY-EXEMPT D-166 scripts-only"]))

    def test_acceptance_with_crates_still_missing(self):
        """同一 commit 改驗收腳本與 crates/ 且不在部署 → 仍 MISSING（產品程式照查）。"""
        d = self.git("rev-parse", "HEAD")
        self.deploy(d)
        self.write("oh-my-moda/tests/acceptance/D-165.sh", "x\n")
        self.write("oh-my-moda/crates/purge.rs", "fix\n")
        c = self.commit("D-165: purge 修正＋驗收腳本")
        self.assertEqual(self.cli("D-165"), (1, [f"DEPLOY-MISSING D-165 標 Deployed 但不在部署 {d[:9]}（未含 {c[:9]}）"]))

    def sibling_picks(self, revert=False):
        """task 分支 commit x 分別 cherry-pick -x 到 main 與 release 線（D-164 4dc48710c／94675562c 同 pick 3057141f9）。"""
        base = self.git("rev-parse", "HEAD")
        self.git("checkout", "-q", "-b", "D-164-swe-1")
        self.write("oh-my-moda/crates/s.rs", "fix\n")
        x = self.commit("D-164: scratchpad 豁免改以實際路徑判斷")
        self.git("checkout", "-q", "main")
        self.write("README", "main\n")
        self.commit("main 前進（main 的 pick 與 release 線的 pick 父不同）")
        self.git("cherry-pick", "-x", x)
        m = self.git("rev-parse", "HEAD")
        self.release_branch_from(base)
        self.git("cherry-pick", "-x", x)
        if revert:
            self.git("revert", "--no-edit", "HEAD")
        tip = self.git("rev-parse", "HEAD")
        self.git("checkout", "-q", "main")
        self.git("branch", "-q", "-D", "D-164-swe-1")
        self.deploy(tip)
        return x, m, tip

    def test_sibling_pick_is_in(self):
        """main 上的 commit 與 release 線的 pick 同源（都 pick 同一個 task commit）→ IN。"""
        x, _m, tip = self.sibling_picks()
        self.assertEqual(self.cli("D-164"), (0, [f"DEPLOY-IN D-164 {tip[:9]} cherry-pick 同源 {x[:9]}"]))

    def test_sibling_pick_reverted_is_missing(self):
        """release 線的同源 pick 被 revert → 不算，仍 MISSING。"""
        _x, m, tip = self.sibling_picks(revert=True)
        self.assertEqual(self.cli("D-164"), (1, [f"DEPLOY-MISSING D-164 標 Deployed 但不在部署 {tip[:9]}（未含 {m[:9]}）"]))

    def test_cherry_pick_on_main_does_not_count(self):
        """cherry-pick 來源只認 merge-base(部署, main)..部署 的提交（部署是 main 上的舊點 → 不算）。"""
        d = self.git("rev-parse", "HEAD")
        self.deploy(d)
        self.pr_merge(5, "SA-5-swe-1")
        rc, _ = self.cli("SA-5")
        self.assertEqual(rc, 1)

    def test_manifest_is_authoritative(self):
        """部署＝v<semver> tag 且有合併清單 → 以清單為準（清單沒有＝已 revert／排除，即使是祖先也 MISSING）。"""
        m1, _ = self.pr_merge(1, "SA-7-swe-1")
        m2, _ = self.pr_merge(2, "SA-8-swe-1")
        self.git("tag", "v0.8.0-rc.4")
        tip = self.git("rev-parse", "HEAD")
        self.deploy(tip, "0.8.0-rc.4")
        mani = self.state / "release" / "manifest"
        mani.mkdir(parents=True)
        (mani / "v0.8.0-rc.4.txt").write_text(f"{m1} {m1}\n", encoding="utf-8")
        rc, out = self.cli("SA-7", "SA-8")
        self.assertEqual(rc, 1)
        self.assertEqual(out[0], f"DEPLOY-IN SA-7 {tip[:9]} 合併清單 v0.8.0-rc.4")
        self.assertTrue(out[1].startswith("DEPLOY-MISSING SA-8 ") and m2[:9] in out[1])

    def code_commit(self, i, rel="oh-my-moda/crates/u.rs"):
        """main 上標題帶 ID 的程式 commit（無任務合併的舊流程，例 OMMD-UTF8-ERROR 481b60721）→ sha。"""
        self.write(rel, f"{i}\n")
        return self.commit(f"{i}: 改 {rel}")

    def release_tip(self, base, msgs=()):
        """從 base 切 release/v0.8.0，依序做 msgs 的 commit（(訊息, 要 cherry-pick 的 sha 或 None)）→ tip。"""
        self.release_branch_from(base)
        self.write("oh-my-moda/crates/rel.rs", "rc\n")
        self.commit("rc")
        for msg, pick in msgs:
            if pick:
                self.git("cherry-pick", "-n", pick)
            else:
                self.write("oh-my-moda/crates/bp.rs", "bp\n")
            self.commit(msg)
        tip = self.git("rev-parse", "HEAD")
        self.git("checkout", "-q", "main")
        return tip

    def test_cherry_pick_x_of_code_commit(self):
        """main 有任務 commit X、release 線 cherry-pick -x X、部署＝release tip → IN；沒有 pick → MISSING。"""
        base = self.git("rev-parse", "HEAD")
        x = self.code_commit("OMMD-UTF8-ERROR")
        nopick = self.release_tip(base)
        self.deploy(nopick)
        rc, out = self.cli("OMMD-UTF8-ERROR")
        self.assertEqual((rc, out), (1, [f"DEPLOY-MISSING OMMD-UTF8-ERROR 標 Deployed 但不在部署 {nopick[:9]}（未含 {x[:9]}）"]))
        self.git("checkout", "-q", "release/v0.8.0")
        self.git("cherry-pick", "-x", x)
        tip = self.git("rev-parse", "HEAD")
        self.git("checkout", "-q", "main")
        self.deploy(tip)
        self.assertEqual(self.cli("OMMD-UTF8-ERROR"), (0, [f"DEPLOY-IN OMMD-UTF8-ERROR {tip[:9]} cherry-pick {x[:9]}"]))

    def test_short_pick_note_with_manifest(self):
        """D-062 58304c259：pick 訊息短 sha＋「, notes excluded)」，部署是有合併清單的 rc tag（清單沒有該 commit）→ IN
        （PUMP-deployed-check-backport 2026-12-20：舊判定有清單就只看清單、且 regex 要求緊接右括號 → 誤報 MISSING）。"""
        base = self.git("rev-parse", "HEAD")
        x = self.code_commit("OMMD-UTF8-ERROR")
        tip = self.release_tip(base, [(f"D-062 backport: OMMD-UTF8-ERROR\n\n(cherry picked from commit {x[:9]}, notes excluded)", x)])
        self.git("tag", "v0.8.0-rc.10", tip)
        self.deploy(tip, "0.8.0-rc.10")
        mani = self.state / "release" / "manifest"
        mani.mkdir(parents=True)
        (mani / "v0.8.0-rc.10.txt").write_text(f"{base} {base}\n", encoding="utf-8")
        self.assertEqual(self.cli("OMMD-UTF8-ERROR"), (0, [f"DEPLOY-IN OMMD-UTF8-ERROR {tip[:9]} cherry-pick {x[:9]}"]))

    def test_reverted_pick_is_missing(self):
        """release 線 pick 之後又被標準 revert → 不算在部署內。"""
        base = self.git("rev-parse", "HEAD")
        x = self.code_commit("SA-20")
        self.release_branch_from(base)
        self.git("cherry-pick", "-x", x)
        p = self.git("rev-parse", "HEAD")
        self.git("revert", "--no-edit", p)
        tip = self.git("rev-parse", "HEAD")
        self.git("checkout", "-q", "main")
        self.deploy(tip)
        self.assertEqual(self.cli("SA-20")[0], 1)

    def register(self, *lines):
        p = self.state / "release" / "backports"
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text("".join(ln + "\n" for ln in lines), encoding="utf-8")

    def test_backport_register(self):
        """c) backport 登記：分支 commit 沒有 pick trailer、標題帶任務 ID（載具 D-062）→ 封存且 head 在部署內才算 IN。"""
        base = self.git("rev-parse", "HEAD")
        x = self.code_commit("OMMD-UTF8-ERROR")
        self.release_branch_from(base)
        self.git("checkout", "-q", "-b", "D-062-backport-v0.8.0")
        self.write("oh-my-moda/crates/u.rs", "OMMD-UTF8-ERROR\n")
        head = self.commit("D-062 backport: OMMD-UTF8-ERROR Redo 手動移植")
        self.git("checkout", "-q", "main")
        m = self.git("rev-parse", "main")
        self.deploy(head)
        self.assertEqual(self.cli("OMMD-UTF8-ERROR")[0], 1, "沒有登記")
        self.register(f"D-062-backport-v0.8.0 D-062 0.8.0 - {m} -")
        self.assertEqual(self.cli("OMMD-UTF8-ERROR")[0], 1, "登記未封存")
        self.register(f"D-062-backport-v0.8.0 D-062 0.8.0 - {m} -", f"D-062-backport-v0.8.0 D-062 0.8.0 {head} {m} -")
        want = f"DEPLOY-IN OMMD-UTF8-ERROR {head[:9]} backport D-062-backport-v0.8.0"
        self.assertEqual(self.cli("OMMD-UTF8-ERROR"), (0, [want]))
        self.assertEqual(self.cli("D-062"), (0, [f"DEPLOY-IN D-062 {head[:9]} backport D-062-backport-v0.8.0"]),
                         "載具本身沒有 main commit：鍵＝ID")
        self.deploy(base)
        self.assertEqual(self.cli("OMMD-UTF8-ERROR")[0], 1, "head 不在部署內")
        _ = x

    def test_backport_register_sha_key(self):
        """c) 鍵是 main 合併 sha12 → 該合併算在部署內。"""
        base = self.git("rev-parse", "HEAD")
        mg, _c = self.pr_merge(30, "SA-30-swe-1")
        self.release_branch_from(base)
        self.git("checkout", "-q", "-b", f"{mg[:12]}-backport-v0.8.0")
        self.write("oh-my-moda/crates/a.rs", "port\n")
        head = self.commit("port")
        self.git("checkout", "-q", "main")
        self.deploy(head)
        self.register(f"{mg[:12]}-backport-v0.8.0 {mg[:12]} 0.8.0 {head} {mg} -")
        self.assertEqual(self.cli("SA-30"), (0, [f"DEPLOY-IN SA-30 {head[:9]} backport {mg[:12]}-backport-v0.8.0"]))

    def strict(self, *ids):
        return subprocess.run([sys.executable, "-I", str(PY), "--root", str(self.root), "--state", str(self.state),
                               "--strict", *ids], capture_output=True, text=True, check=False).returncode

    def backport_branch(self, br, frm, msg, rel="oh-my-moda/crates/bp.rs"):
        """從 frm 開 br、commit 一次 → head（回到 main）。"""
        self.git("checkout", "-q", "-b", br, frm)
        self.write(rel, f"{br}\n")
        head = self.commit(msg)
        self.git("checkout", "-q", "main")
        return head

    def test_backport_id_key_later_main_fix_missing(self):
        """PR #511 review：鍵＝ID 的 backport 已封存部署，之後 main 再合入同 ID 修正（未進本線）→ MISSING、--strict 不算已部署。"""
        base = self.git("rev-parse", "HEAD")
        self.pr_merge(40, "SA-40-swe-1")
        m = self.git("rev-parse", "main")
        head = self.backport_branch("SA-40-backport-v0.8.0", base, "SA-40 backport: 本線修正")
        self.register(f"SA-40-backport-v0.8.0 SA-40 0.8.0 {head} {m} -")
        self.deploy(head)
        self.assertEqual(self.cli("SA-40"), (0, [f"DEPLOY-IN SA-40 {head[:9]} backport SA-40-backport-v0.8.0"]))
        m2, _ = self.pr_merge(41, "SA-40-swe-2")
        self.assertEqual(self.cli("SA-40"), (1, [f"DEPLOY-MISSING SA-40 標 Deployed 但不在部署 {head[:9]}（未含 {m2[:9]}）"]))
        self.assertEqual(self.strict("SA-40"), 1)

    def test_backport_forward_merge_pick_is_in(self):
        """先修本線：登記後 main 才有的 commit 若 cherry-pick -x 自 backport 分支 commit（RELEASE-v… forward-merge）→ IN。"""
        base = self.git("rev-parse", "HEAD")
        m = self.git("rev-parse", "main")
        head = self.backport_branch("D-080-backport-v0.8.0", base, "D-080 backport: 本線修正")
        self.register(f"D-080-backport-v0.8.0 D-080 0.8.0 {head} {m} -")
        self.git("cherry-pick", "-x", head)
        self.deploy(head)
        self.assertEqual(self.cli("D-080"), (0, [f"DEPLOY-IN D-080 {head[:9]} backport D-080-backport-v0.8.0"]))

    def test_backport_range_own_commits_only(self):
        """PR #511 review：分支 commit 只取本線基底 tag 之後（不含 release 線上其他 commit 的標題）。"""
        base = self.git("rev-parse", "HEAD")
        self.code_commit("SA-41")
        self.release_branch_from(base)
        self.write("oh-my-moda/crates/rel.rs", "rc\n")
        self.commit("SA-41 本線註記（非 pick）")
        self.git("tag", "v0.8.0-rc.1")
        self.git("checkout", "-q", "main")
        head = self.backport_branch("D-070-backport-v0.8.0", "v0.8.0-rc.1", "D-070 backport: 其他修正")
        self.register(f"D-070-backport-v0.8.0 D-070 0.8.0 {head} {self.git('rev-parse', 'main')} -")
        self.deploy(head)
        self.assertEqual(self.cli("SA-41")[0], 1)
        self.assertEqual(self.cli("D-070")[0], 0)

    def test_backport_reverted_title_is_missing(self):
        """PR #511 review：release 線之後有 Revert "<backport 標題>" → 標題比對取消（同 cherry-pick 路徑扣 revert）。"""
        base = self.git("rev-parse", "HEAD")
        self.code_commit("OMMD-UTF8-ERROR")
        m = self.git("rev-parse", "main")
        t = "D-062 backport: OMMD-UTF8-ERROR Redo 手動移植"
        head = self.backport_branch("D-062-backport-v0.8.0", base, t, rel="oh-my-moda/crates/u.rs")
        self.register(f"D-062-backport-v0.8.0 D-062 0.8.0 {head} {m} -")
        self.release_branch_from(head)
        self.deploy(head)
        self.assertEqual(self.cli("OMMD-UTF8-ERROR")[0], 0)
        self.git("revert", "--no-commit", head)
        tip = self.commit(f'Revert "{t}"')
        self.git("checkout", "-q", "main")
        self.deploy(tip)
        self.assertEqual(self.cli("OMMD-UTF8-ERROR")[0], 1)

    def test_strict(self):
        """--strict（is_deployed）：只有 DEPLOY-IN 才 exit 0。"""
        self.deploy(self.git("rev-parse", "HEAD"))
        self.pr_merge(31, "D-031-swe-1", rel="scripts/x.sh")
        p = subprocess.run([sys.executable, "-I", str(PY), "--root", str(self.root), "--state", str(self.state),
                            "--strict", "D-031"], capture_output=True, text=True, check=False)
        self.assertEqual(p.returncode, 1)
        self.pr_merge(32, "SA-32-swe-1")
        self.deploy(self.git("rev-parse", "HEAD"))
        p = subprocess.run([sys.executable, "-I", str(PY), "--root", str(self.root), "--state", str(self.state),
                            "--strict", "SA-32"], capture_output=True, text=True, check=False)
        self.assertEqual(p.returncode, 0)

    def test_scripts_only_exempt(self):
        """只改 scripts/ 的任務（D-031）不在部署也放行。"""
        self.deploy(self.git("rev-parse", "HEAD"))
        self.pr_merge(31, "D-031-swe-1", rel="scripts/x.sh")
        self.assertEqual(self.cli("D-031"), (0, ["DEPLOY-EXEMPT D-031 scripts-only"]))

    def test_scripts_only_fix_ignored(self):
        """程式合併在部署內，之後只改 docs/ 的合併不要求在部署內。"""
        self.pr_merge(1, "SA-9-swe-1")
        self.deploy(self.git("rev-parse", "HEAD"))
        self.pr_merge(2, "SA-9-swe-2", rel="docs/x.md")
        rc, out = self.cli("SA-9")
        self.assertEqual(rc, 0)
        self.assertTrue(out[0].startswith("DEPLOY-IN SA-9 "))

    def test_fallback_code_commit_with_id(self):
        """沒有任務合併（舊流程）→ 退回標題帶 ID 的程式 commit；ID 邊界精確（SA-10 不配 SA-100）。"""
        d = self.git("rev-parse", "HEAD")
        self.deploy(d)
        self.write("oh-my-moda/crates/b.rs", "b\n")
        self.commit("SA-100: 修 b")
        self.assertEqual(self.cli("SA-10"), (0, ["DEPLOY-NOCODE SA-10"]))
        rc, out = self.cli("SA-100")
        self.assertEqual(rc, 1)
        self.assertTrue(out[0].startswith("DEPLOY-MISSING SA-100 "))

    def test_fallback_skips_other_id_prefix(self):
        """標題開頭是別的 ID、文中提到本 ID（D-105 38b8ab022「…確保 D-017…」）→ 不算本任務；開頭是本 ID → 仍 MISSING。"""
        d = self.git("rev-parse", "HEAD")
        self.deploy(d)
        self.write("oh-my-moda/crates/b.rs", "b\n")
        self.commit("D-105: 修正權限分類器，確保 D-017 試跑可 commit")
        self.assertEqual(self.cli("D-017"), (0, ["DEPLOY-NOCODE D-017"]))
        self.write("oh-my-moda/crates/c.rs", "c\n")
        c = self.commit("D-017: 修 ETXTBSY")
        self.assertEqual(self.cli("D-017"), (1, [f"DEPLOY-MISSING D-017 標 Deployed 但不在部署 {d[:9]}（未含 {c[:9]}）"]))

    def test_fallback_no_id_prefix_still_counts(self):
        """標題開頭沒有任務 ID、文中帶本 ID → 維持現行判定（計入）。"""
        d = self.git("rev-parse", "HEAD")
        self.deploy(d)
        self.write("oh-my-moda/crates/b.rs", "b\n")
        c = self.commit("修 ETXTBSY（D-017）")
        self.assertEqual(self.cli("D-017"), (1, [f"DEPLOY-MISSING D-017 標 Deployed 但不在部署 {d[:9]}（未含 {c[:9]}）"]))

    def test_fallback_backlog_long_id_prefix(self):
        """開頭 ID 依 backlog 取最長前綴（task_ids.py）：OMMD-UTF8-ERROR 開頭、文中提到 D-062 → 不算 D-062；本 ID 本身計入。"""
        self.write("oh-my-moda/docs/requirements/backlog.md", "| ID | x |\n|---|---|\n| OMMD-UTF8-ERROR | a |\n| D-062 | b |\n")
        self.commit("backlog")
        d = self.git("rev-parse", "HEAD")
        self.deploy(d)
        self.write("oh-my-moda/crates/b.rs", "b\n")
        c = self.commit("OMMD-UTF8-ERROR: 修，D-062 相關")
        self.assertEqual(self.cli("D-062"), (0, ["DEPLOY-NOCODE D-062"]))
        rc, out = self.cli("OMMD-UTF8-ERROR")
        self.assertEqual((rc, out), (1, [f"DEPLOY-MISSING OMMD-UTF8-ERROR 標 Deployed 但不在部署 {d[:9]}（未含 {c[:9]}）"]))

    def test_acceptance_script_exempt(self):
        """qa 驗收 commit 只加 oh-my-moda/tests/acceptance/（D-017 5d8054802）→ 不進執行檔，免查。"""
        self.deploy(self.git("rev-parse", "HEAD"))
        self.write("oh-my-moda/docs/acceptance/D-017.md", "x\n")
        self.write("oh-my-moda/tests/acceptance/D-017.sh", "x\n")
        self.commit("驗收實測 D-017: PASS（qa）")
        self.assertEqual(self.cli("D-017"), (0, ["DEPLOY-EXEMPT D-017 scripts-only"]))

    def test_no_stamp_unknown(self):
        self.pr_merge(1, "SA-11-swe-1")
        self.assertEqual(self.cli("SA-11"), (0, ["DEPLOY-UNKNOWN SA-11 沒有部署紀錄"]))

    def test_usage(self):
        p = subprocess.run([sys.executable, "-I", str(PY), "--root", str(self.root)], capture_output=True, text=True,
                           check=False)
        self.assertEqual(p.returncode, 2)



    def deploy_with_manifest(self, tip, semver, merges):
        """v<semver> tag 於 tip，合併清單＝merges（release.sh 寫法：只列生效的合併）。"""
        self.git("tag", f"v{semver}")
        self.deploy(tip, semver)
        mani = self.state / "release" / "manifest"
        mani.mkdir(parents=True, exist_ok=True)
        (mani / f"v{semver}.txt").write_text("".join(f"{m} {m}\n" for m in merges), encoding="utf-8")

    def test_reverted_then_redone_is_in(self):
        """D-093 型：合併 m1 被 revert，之後重做 m2；清單只含 m2 → IN（還原的合併不要求在部署內）。"""
        m1, _ = self.pr_merge(587, "D-093-swe-1")
        self.git("revert", "--no-edit", "-m", "1", m1)
        m2, _ = self.pr_merge(591, "D-093-swe-2")
        tip = self.git("rev-parse", "HEAD")
        self.deploy_with_manifest(tip, "0.11.0-rc.1", [m2])
        self.assertEqual(self.cli("D-093"), (0, [f"DEPLOY-IN D-093 {tip[:9]} 合併清單 v0.11.0-rc.1"]))

    def test_reverted_redo_not_deployed_is_missing(self):
        """同上，但重做的 m2 不在清單（未進部署）→ MISSING，訊息只列 m2。"""
        m1, _ = self.pr_merge(587, "D-093-swe-1")
        self.git("revert", "--no-edit", "-m", "1", m1)
        m2, _ = self.pr_merge(591, "D-093-swe-2")
        tip = self.git("rev-parse", "HEAD")
        self.deploy_with_manifest(tip, "0.11.0-rc.1", [])
        self.assertEqual(self.cli("D-093"), (1, [f"DEPLOY-MISSING D-093 標 Deployed 但不在部署 {tip[:9]}（未含 {m2[:9]}）"]))

    def test_all_reverted_not_redone_is_missing(self):
        """SA-062 型：唯一的合併 m1 被 revert、沒有重做 → 仍 MISSING（不得因還原而通過）。"""
        m1, _ = self.pr_merge(43, "SA-062-swe-1")
        self.git("revert", "--no-edit", "-m", "1", m1)
        self.write("oh-my-moda/crates/other.rs", "x\n")
        self.commit("other")
        tip = self.git("rev-parse", "HEAD")
        self.deploy_with_manifest(tip, "0.11.0-rc.1", [])
        self.assertEqual(self.cli("SA-062"), (1, [f"DEPLOY-MISSING SA-062 標 Deployed 但不在部署 {tip[:9]}（未含 {m1[:9]}）"]))

    def test_restored_revert_requires_original(self):
        """還原又被還原（恢復）：m1 → revert r1 → revert r2（＝恢復 m1）→ m1 須在部署內。"""
        m1, _ = self.pr_merge(587, "D-093-swe-1")
        self.git("revert", "--no-edit", "-m", "1", m1)
        r1 = self.git("rev-parse", "HEAD")
        self.git("revert", "--no-edit", r1)
        tip = self.git("rev-parse", "HEAD")
        self.deploy_with_manifest(tip, "0.11.0-rc.1", [])
        self.assertEqual(self.cli("D-093"), (1, [f"DEPLOY-MISSING D-093 標 Deployed 但不在部署 {tip[:9]}（未含 {m1[:9]}）"]))
        self.deploy_with_manifest(tip, "0.11.0-rc.2", [m1])
        self.assertEqual(self.cli("D-093"), (0, [f"DEPLOY-IN D-093 {tip[:9]} 合併清單 v0.11.0-rc.2"]))


if __name__ == "__main__":
    unittest.main()

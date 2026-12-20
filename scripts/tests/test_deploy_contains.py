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

    def test_no_stamp_unknown(self):
        self.pr_merge(1, "SA-11-swe-1")
        self.assertEqual(self.cli("SA-11"), (0, ["DEPLOY-UNKNOWN SA-11 沒有部署紀錄"]))

    def test_usage(self):
        p = subprocess.run([sys.executable, "-I", str(PY), "--root", str(self.root)], capture_output=True, text=True,
                           check=False)
        self.assertEqual(p.returncode, 2)


if __name__ == "__main__":
    unittest.main()

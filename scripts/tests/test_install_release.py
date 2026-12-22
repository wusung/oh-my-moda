"""scripts/py/install_release.py：暫存 repo（rc 與正式版 tag 同一 commit）、暫存 HOME（主執行檔＋deployed.json）、PATH 前置的假 gh。

假 gh 依 $FAKE_GH_CFG（JSON）回應 release view／api commits／release download／attestation verify，每次呼叫記到 $FAKE_GH_LOG。
主執行檔與 asset 內的 ommd 都是 /bin/sh 腳本（--version 印固定字串），由 install_release.py 在暫存目錄（bwrap）執行。
"""
import fcntl
import hashlib
import importlib.util
import io
import json
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "..", "py", "install_release.py")
DEPLOY = os.path.join(HERE, "..", "deploy-ommd.sh")
VER = "9.1.0"
ASSET = f"ommd-v{VER}-x86_64-unknown-linux-gnu.tar.gz"

FAKE_GH = r'''
import json, os, shutil, sys
a = sys.argv[1:]
with open(os.environ["FAKE_GH_LOG"], "a", encoding="utf-8") as f:
    f.write(json.dumps(a) + "\n")
cfg = json.load(open(os.environ["FAKE_GH_CFG"], encoding="utf-8"))
if a[:2] == ["release", "view"]:
    if cfg.get("release") is None:
        sys.stderr.write("release not found\n"); sys.exit(1)
    print(json.dumps(cfg["release"])); sys.exit(0)
if a[:1] == ["api"]:
    print(cfg["remote_commit"]); sys.exit(0)
if a[:2] == ["release", "download"]:
    d = a[a.index("--dir") + 1]
    os.makedirs(d, exist_ok=True)
    for n in os.listdir(cfg["asset_dir"]):
        shutil.copy(os.path.join(cfg["asset_dir"], n), d)
    sys.exit(0)
if a[:2] == ["attestation", "verify"]:
    sys.exit(cfg.get("attest_rc", 0))
sys.stderr.write("fake gh: unexpected " + " ".join(a) + "\n"); sys.exit(2)
'''


def load_module():
    spec = importlib.util.spec_from_file_location("install_release", SCRIPT)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def sh_exe(version):
    return f"#!/bin/sh\necho 'oh-my-moda-cli {version}'\n".encode()


def sha(b):
    return hashlib.sha256(b).hexdigest()


class DecideTest(unittest.TestCase):
    """「本機已是較新 rc」判斷規則（純函式）。"""

    def setUp(self):
        self.m = load_module()

    def test_rules(self):
        d = self.m.decide
        self.assertEqual(d("0.4.0-rc.1", "0.4.0")[0], "install")    # 同版號 rc < 正式版
        self.assertEqual(d("0.4.0-rc.9", "0.4.0")[0], "install")
        self.assertEqual(d("0.3.0", "0.4.0")[0], "install")
        self.assertEqual(d("0.3.9-rc.2", "0.4.0")[0], "install")
        self.assertEqual(d("0.4.0", "0.4.0")[0], "installed")
        self.assertEqual(d("0.5.0-rc.1", "0.4.0")[0], "kept")       # 下一版 rc 已部署
        self.assertEqual(d("0.4.1-rc.1", "0.4.0")[0], "kept")
        self.assertEqual(d("0.4.1", "0.4.0")[0], "kept")
        self.assertEqual(d("1.0.0-rc.1", "0.10.0")[0], "kept")      # 數字比較，不是字串比較
        self.assertEqual(d("0.10.0-rc.1", "0.9.0")[0], "kept")
        self.assertEqual(d("", "0.4.0")[0], "kept")                 # 手動部署
        self.assertEqual(d("garbage", "0.4.0")[0], "fail")
        self.assertEqual(d("0.4.0-beta", "0.4.0")[0], "fail")


class InstallReleaseTest(unittest.TestCase):
    def setUp(self):
        self.t = tempfile.mkdtemp(prefix="install-release-test.")
        self.addCleanup(shutil.rmtree, self.t)
        self.repo, self.home, self.fbin = (os.path.join(self.t, x) for x in ("repo", "home", "fakebin"))
        self.assets = os.path.join(self.t, "assets")
        for d in (self.repo, self.home, self.fbin, self.assets):
            os.makedirs(d)
        self.gh_log, self.gh_cfg = os.path.join(self.t, "gh.log"), os.path.join(self.t, "gh.json")
        with open(os.path.join(self.fbin, "gh"), "w", encoding="utf-8") as f:
            f.write(f"#!{sys.executable} -I\n{FAKE_GH}")
        os.chmod(os.path.join(self.fbin, "gh"), 0o755)
        # repo：一個 commit，rc 與正式版 tag 同一 commit
        self.git("init", "-q", "-b", "main")
        self.git("commit", "-q", "--allow-empty", "-m", "init")
        self.git("tag", "-a", f"v{VER}-rc.1", "-m", "rc")
        self.git("tag", "-a", f"v{VER}", "-m", "final")
        self.commit = self.git("rev-parse", "HEAD").strip()
        self.short = self.git("rev-parse", "--short", "HEAD").strip()
        # HOME：主執行檔＝rc 建置
        self.state = os.path.join(self.home, ".local", "state", "oh-my-moda")
        self.bindir = os.path.join(self.home, ".cargo", "bin")
        os.makedirs(self.state)
        os.makedirs(self.bindir)
        self.binp, self.stamp = os.path.join(self.bindir, "ommd"), os.path.join(self.state, "deployed.json")
        self.set_main(f"{VER}-rc.1")
        self.make_asset(sh_exe(VER))
        self.cfg = {"release": self.release_json(), "remote_commit": self.commit, "asset_dir": self.assets, "attest_rc": 0}
        self.save_cfg()

    # ── fixtures ──
    def git(self, *args):
        env = {"PATH": "/usr/bin:/bin", "HOME": self.home, "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1",
               "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid", "GIT_COMMITTER_NAME": "t",
               "GIT_COMMITTER_EMAIL": "t@example.invalid"}
        return subprocess.run(["git", "-C", self.repo, *args], check=True, capture_output=True, text=True, timeout=30,
                              env=env).stdout

    def set_main(self, semver, content=None):
        self.old_bin = content or sh_exe(semver)
        with open(self.binp, "wb") as f:
            f.write(self.old_bin)
        os.chmod(self.binp, 0o755)
        self.old_stamp = {"hash": self.short, "time": "2026-12-09 22:12:00", "bin": "ommd", "path": self.binp,
                          "sha256": sha(self.old_bin), "version": f"oh-my-moda-cli {semver}", "semver": semver,
                          "tasks": "SA-900 SA-901", "source": "ci-run-1", "ci_run": "1", "ci_why": ""}
        with open(self.stamp, "w", encoding="utf-8") as f:
            json.dump(self.old_stamp, f)

    def make_asset(self, exe, extra=None, sha_override=None):
        for n in os.listdir(self.assets):
            os.unlink(os.path.join(self.assets, n))
        buf = io.BytesIO()
        with tarfile.open(fileobj=buf, mode="w:gz") as tf:
            for name, data in [("ommd", exe)] + (extra or []):
                ti = tarfile.TarInfo(name)
                ti.size, ti.mode = len(data), 0o755
                tf.addfile(ti, io.BytesIO(data))
        tar = buf.getvalue()
        with open(os.path.join(self.assets, ASSET), "wb") as f:
            f.write(tar)
        with open(os.path.join(self.assets, ASSET + ".sha256"), "w", encoding="utf-8") as f:
            f.write(f"{sha_override or sha(tar)}  {ASSET}\n")
        self.new_bin, self.tar_sha = exe, sha(tar)

    def release_json(self, assets=True):
        a = [{"name": ASSET, "size": os.path.getsize(os.path.join(self.assets, ASSET)), "state": "uploaded",
              "digest": f"sha256:{self.tar_sha}"},
             {"name": ASSET + ".sha256", "size": 100, "state": "uploaded"}] if assets else []
        return {"tagName": f"v{VER}", "isDraft": False, "isPrerelease": False, "assets": a}

    def save_cfg(self):
        with open(self.gh_cfg, "w", encoding="utf-8") as f:
            json.dump(self.cfg, f)

    def env(self):
        return {"HOME": self.home, "PATH": self.fbin + ":/usr/bin:/bin", "GIT_CONFIG_GLOBAL": os.devnull,
                "GIT_CONFIG_NOSYSTEM": "1", "FAKE_GH_LOG": self.gh_log, "FAKE_GH_CFG": self.gh_cfg,
                "TMPDIR": self.t}

    def run_it(self, *args):
        r = subprocess.run([sys.executable, "-I", SCRIPT, "--root", self.repo, *args], capture_output=True, text=True,
                           timeout=120, env=self.env(), cwd=self.t)
        return r, r.stdout.rstrip("\n").splitlines()[-1] if r.stdout.strip() else ""

    def read(self, p, mode="rb"):
        with open(p, mode) as f:
            return f.read()

    def gh_calls(self):
        return [json.loads(x) for x in self.read(self.gh_log, "r").splitlines()] if os.path.exists(self.gh_log) else []

    def status(self):
        return json.loads(self.read(os.path.join(self.state, "release-install.json"), "r"))

    def patrol(self):
        p = os.path.join(self.repo, "docs", "coordination", "patrol.log")
        return self.read(p, "r") if os.path.exists(p) else ""

    def assertUntouched(self):
        self.assertEqual(self.read(self.binp), self.old_bin, "主執行檔被動到")
        self.assertEqual(json.loads(self.read(self.stamp, "r")), self.old_stamp, "deployed.json 被動到")
        self.assertFalse(os.path.exists(self.binp + ".prev"), "不得建立 .prev")
        self.assertEqual([n for n in os.listdir(self.bindir) if n.startswith(".")], [], "暫存檔殘留")

    def assertFailWith(self, needle):
        r, last = self.run_it()
        self.assertEqual(r.returncode, 1, r.stdout + r.stderr)
        self.assertTrue(last.startswith(f"INSTALL FAIL v{VER} "), last)
        self.assertIn(needle, last)
        self.assertUntouched()
        self.assertEqual(self.status()["result"], "fail")
        self.assertIn(f"[release] 正式版安裝 v{VER}：FAIL", self.patrol())
        return last

    # ── 安裝與回滾 ──
    def test_install_then_rollback(self):
        r, last = self.run_it()
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertTrue(last.startswith(f"INSTALL OK v{VER} 已安裝 {self.binp}"), last)
        self.assertEqual(self.read(self.binp), self.new_bin)
        self.assertEqual(os.stat(self.binp).st_mode & 0o777, 0o755)
        self.assertEqual(self.read(self.binp + ".prev"), self.old_bin)
        self.assertEqual(json.loads(self.read(self.stamp + ".prev", "r")), self.old_stamp)
        st = json.loads(self.read(self.stamp, "r"))
        self.assertEqual((st["semver"], st["hash"], st["version"], st["sha256"], st["source"], st["promoted_from"]),
                         (VER, self.short, f"oh-my-moda-cli {VER}", sha(self.new_bin), f"github-release-v{VER}",
                          f"{VER}-rc.1"))
        self.assertEqual(self.status()["result"], "installed")
        self.assertRegex(self.patrol(), r"^\d{4}-\d\d-\d\d \d\d:\d\d:\d\d \[release\] 正式版安裝 v9\.1\.0：已安裝 ")
        attest = [c for c in self.gh_calls() if c[:2] == ["attestation", "verify"]]
        self.assertEqual(len(attest), 1)
        self.assertEqual(attest[0][3:5], ["--repo", "wusung/oh-my-moda"])
        # 第二輪：狀態檔已 installed → OK、不連網
        n = len(self.gh_calls())
        r, last = self.run_it()
        self.assertEqual((r.returncode, last.startswith(f"INSTALL OK v{VER} 已處理（installed")), (0, True), last)
        self.assertEqual(len(self.gh_calls()), n)
        # deploy-ommd.sh --rollback 退回 rc（既有回滾機制）
        rb = subprocess.run(["bash", DEPLOY, "--rollback"], capture_output=True, text=True, timeout=60,
                            env={"HOME": self.home, "PATH": "/usr/bin:/bin"})
        self.assertEqual(rb.returncode, 0, rb.stdout + rb.stderr)
        self.assertTrue(rb.stdout.splitlines()[-1].startswith("DEPLOY PASS rollback"), rb.stdout)
        self.assertEqual(self.read(self.binp), self.old_bin)
        self.assertEqual(json.loads(self.read(self.stamp, "r")), self.old_stamp)

    def test_reload_swe_ommd_forced(self):
        os.makedirs(os.path.join(self.repo, "scripts"))
        mark = os.path.join(self.t, "reload.mark")
        with open(os.path.join(self.repo, "scripts", "swe-ommd-reload.sh"), "w", encoding="utf-8") as f:
            f.write(f'echo "force=$SWE_OMMD_RELOAD_FORCE" > {mark}\n')
        r, last = self.run_it()
        self.assertEqual(r.returncode, 0, last)
        for _ in range(50):
            if os.path.exists(mark) and self.read(mark, "r"):
                break
            time.sleep(0.1)
        self.assertEqual(self.read(mark, "r").strip(), "force=1")

    # ── 驗證失敗：FAIL，不動現有執行檔 ──
    def test_sha_mismatch(self):
        self.make_asset(sh_exe(VER), sha_override="0" * 64)
        self.cfg["release"] = self.release_json()
        self.save_cfg()
        self.assertFailWith("sha256 不符")

    def test_digest_mismatch(self):
        self.cfg["release"]["assets"][0]["digest"] = "sha256:" + "1" * 64
        self.save_cfg()
        self.assertFailWith("asset digest")

    def test_attestation_fail(self):
        self.cfg["attest_rc"] = 1
        self.save_cfg()
        self.assertFailWith("attestation 驗證失敗")

    def test_version_mismatch(self):
        self.make_asset(sh_exe(f"{VER}-rc.1"))
        self.cfg["release"] = self.release_json()
        self.save_cfg()
        self.assertFailWith("版號不符")

    def new_format_asset(self, line):
        self.make_asset(f"#!/bin/sh\necho '{line}'\n".encode())
        self.cfg["release"] = self.release_json()
        self.save_cfg()

    def test_new_version_format_installs(self):
        """REBRAND-version-check：asset 印「<版號> (oh my jet)」且版號完全相等 → 安裝；deployed.json version 記實際輸出。"""
        self.new_format_asset(f"{VER} (oh my jet)")
        r, last = self.run_it()
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertTrue(last.startswith(f"INSTALL OK v{VER} 已安裝 {self.binp}"), last)
        self.assertEqual(json.loads(self.read(self.stamp, "r"))["version"], f"{VER} (oh my jet)")

    def test_new_version_format_mismatch(self):
        self.new_format_asset(f"{VER}-rc.1 (oh my jet)")
        last = self.assertFailWith("版號不符")
        self.assertIn(f"「oh-my-moda-cli {VER}」或「{VER} (oh my jet)」", last)

    def test_version_not_exact_either_format(self):
        for line in (f"{VER} (oh my jet) extra", f"x{VER} (oh my jet)", f"other-cli {VER}", f"{VER}"):
            with self.subTest(line=line):
                self.new_format_asset(line)
                if os.path.exists(os.path.join(self.state, "release-install.json")):
                    os.remove(os.path.join(self.state, "release-install.json"))   # 跳過 FAIL 冷卻
                self.assertFailWith("版號不符")

    def test_commit_mismatch(self):
        self.cfg["remote_commit"] = "f" * 40
        self.save_cfg()
        self.assertFailWith("指向 commit ffffffffffff")

    def test_tar_extra_member(self):
        self.make_asset(sh_exe(VER), extra=[("evil", b"x")])
        self.cfg["release"] = self.release_json()
        self.save_cfg()
        self.assertFailWith("內容不符")

    def test_main_binary_not_matching_stamp(self):
        with open(self.binp, "wb") as f:
            f.write(b"#!/bin/sh\necho hand-built\n")
        self.old_bin = self.read(self.binp)
        self.assertFailWith("sha256 與部署紀錄不符")
        self.assertEqual(self.gh_calls(), [], "不覆蓋時不得連網")

    def test_fail_cooldown(self):
        self.cfg["attest_rc"] = 1
        self.save_cfg()
        self.assertFailWith("attestation")
        n = len(self.gh_calls())
        r, last = self.run_it()
        self.assertEqual(r.returncode, 1)
        self.assertIn("冷卻中", last)
        self.assertEqual(len(self.gh_calls()), n, "冷卻中不得重試下載")

    # ── WAIT：asset 尚未建好 ──
    def test_wait_release_missing(self):
        self.cfg["release"] = None
        self.save_cfg()
        for _ in range(2):
            r, last = self.run_it()
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            self.assertTrue(last.startswith(f"INSTALL WAIT v{VER} "), last)
        self.assertUntouched()
        self.assertEqual(self.status()["result"], "wait")
        self.assertEqual(self.patrol().count("等待："), 1, "WAIT 只記第一次")
        # workflow 建好後下一輪安裝
        self.cfg["release"] = self.release_json()
        self.save_cfg()
        r, last = self.run_it()
        self.assertTrue(last.startswith(f"INSTALL OK v{VER} 已安裝"), last)

    def test_wait_assets_not_uploaded(self):
        self.cfg["release"] = self.release_json(assets=False)
        self.save_cfg()
        r, last = self.run_it()
        self.assertEqual(r.returncode, 0)
        self.assertTrue(last.startswith(f"INSTALL WAIT v{VER} "), last)
        self.assertIn("尚未上傳完成", last)
        self.assertUntouched()

    def test_wait_release_lock_busy(self):
        coord = os.path.join(self.repo, "docs", "coordination")
        os.makedirs(coord)
        with open(os.path.join(coord, ".release.lock"), "a") as lk:
            fcntl.flock(lk, fcntl.LOCK_EX)
            r, last = self.run_it()
        self.assertTrue(last.startswith(f"INSTALL WAIT v{VER} 出版進行中"), last)
        self.assertUntouched()

    # ── 本機已是較新的 rc：不覆蓋 ──
    def test_newer_rc_not_overwritten(self):
        self.set_main("9.2.0-rc.1")
        r, last = self.run_it()
        self.assertEqual(r.returncode, 0, last)
        self.assertTrue(last.startswith(f"INSTALL OK v{VER} 主執行檔 9.2.0-rc.1 比正式版 {VER} 新，不覆蓋"), last)
        self.assertUntouched()
        self.assertEqual(self.gh_calls(), [], "不覆蓋時不得連網")
        self.assertEqual(self.status()["result"], "kept")

    def test_manual_deploy_not_overwritten(self):
        self.set_main("")
        r, last = self.run_it()
        self.assertEqual(r.returncode, 0, last)
        self.assertIn("手動部署", last)
        self.assertUntouched()

    def test_hotfix_final_not_target(self):
        os.makedirs(os.path.join(self.state, "release"))
        with open(os.path.join(self.state, "release", "hotfix-lines"), "w", encoding="utf-8") as f:
            f.write("9.1.1\n")
        self.git("tag", "-a", "v9.1.1", "-m", "hotfix")
        self.git("tag", "-a", "v9.0.0", "-m", "old")
        r, last = self.run_it()
        self.assertTrue(last.startswith(f"INSTALL OK v{VER} 已安裝"), last)

    # ── --verify-only：唯讀 ──
    def test_verify_only(self):
        r, last = self.run_it("--verify-only")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertTrue(last.startswith(f"INSTALL OK v{VER} verify-only："), last)
        self.assertIn("判定 install（未安裝）", last)
        self.assertUntouched()
        self.assertFalse(os.path.exists(os.path.join(self.state, "release-install.json")))
        self.assertEqual(self.patrol(), "")


if __name__ == "__main__":
    unittest.main()

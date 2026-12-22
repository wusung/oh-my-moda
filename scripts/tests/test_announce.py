"""scripts/py/announce.py：暫存 repo（main 上 changelog／usage／REQ）、暫存 HOME 的 deployed.json、PATH 前置的假 herdr（記錄 argv）。"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "..", "py", "announce.py")

# 反引號、$()、雙引號、單引號、反斜線都要原樣送達（不得被 shell 執行或吃掉）
TRICKY = "- SA-900: 新增 `--list-models` 旗標；`touch PWNED-BT` 與 $(touch PWNED-CS) 與 \"雙引號\" 與 'single' 與 \\ 反斜線"

CHANGELOG = f"""# Changelog

## oh my jet v9.1.0（2026-12-09，BATCH-1，部署 abcdef12，tag v9.1.0）
{TRICKY}
- SA-901: `--fork-session` 旗標搭配 `--resume` 或 `--continue`。
  REQ：oh-my-moda/docs/requirements/sa/REQ-901-x.md（SA）
- D-902: 無使用者可見變化

## v9.0.0（2026-12-01，部署 11111111，tag v9.0.0）
- SA-999: 舊版任務，不得出現在 v9.1.0 標頭

## v9.2.0（2026-12-09，部署 22222222）
- SA-910: 字面跳脫\\n第二行

## v9.3.0（2026-12-09，部署 33333333）
- SA-920: 引用不存在的需求
  REQ：oh-my-moda/docs/requirements/sa/REQ-404-nope.md

## v9.4.0（2026-12-09，部署 44444444）
- SA-930: 沒有教學段落的功能

## v9.5.0（2026-12-09，部署 55555555）
- SA-900: 本版功能
- SA-950: 驗收未通過、沒有教學段落
  註：寫在功能清單

## v9.6.0（2026-12-09，部署 66666666）
- SA-900: 本版功能

### 未通過驗收，待重做
- SA-950: 驗收未通過、沒有教學段落

## v9.5.0-rc.1（2026-12-09，部署 55555555）
- SA-950: rc 尚未驗收

## v9.7.0-rc.2（2026-12-09，部署 77777777）
- SA-900: 本版功能
- SA-950: 前版帶入、驗收早已未通過
"""

REPORT = """# 出版 v9.7.0-rc.2（候選版）

- 任務：SA-900
- 含前版任務：SA-950 SA-951
- 排除：無
"""

BACKLOG = """| ID | Title | Status |
|---|---|---|
| SA-900 | a | Done |
| SA-901 | b | Done |
| D-902 | c | Done |
| SA-950 | d | Redo |
"""

USAGE = """# 使用方式

### --list-models 旗標（SA-900）
說明。

### 分叉會話
```bash
# 這不是標題 SA-901
```
（對應 SA-901-swe-1）

### 不相干 SA-9010
"""


def deployed(h, semver, tasks):
    return {"hash": h, "time": "2026-12-09 00:00:00", "bin": "ommd", "path": "/home/x/.cargo/bin/ommd",
            "version": f"oh-my-moda-cli {semver}", "semver": semver, "tasks": tasks}


class AnnounceTest(unittest.TestCase):
    def setUp(self):
        self.t = tempfile.mkdtemp(prefix="announce-test.")
        self.addCleanup(shutil.rmtree, self.t)
        self.repo = os.path.join(self.t, "repo")
        self.home = os.path.join(self.t, "home")
        self.bin = os.path.join(self.t, "bin")
        self.log = os.path.join(self.t, "herdr-argv.json")
        self.cwd = os.path.join(self.t, "cwd")
        for d in (self.repo, self.home, self.bin, self.cwd):
            os.makedirs(d)
        self.write_repo(CHANGELOG, USAGE)
        state = os.path.join(self.home, ".local", "state", "oh-my-moda")
        os.makedirs(os.path.join(state, "lines", "v9.2.0"))
        # 主槽＝v9.1.0（候選版 rc.1，tasks 多列了 changelog 沒有的 SA-998）；其他版本放並行槽
        self.dump(os.path.join(state, "deployed.json"), deployed("abcdef12", "9.1.0-rc.1", "SA-900 SA-901 D-902 SA-998"))
        for v, h in (("9.2.0", "22222222"), ("9.3.0", "33333333"), ("9.4.0", "44444444"), ("9.5.0", "55555555"), ("9.6.0", "66666666")):
            os.makedirs(os.path.join(state, "lines", f"v{v}"), exist_ok=True)
            self.dump(os.path.join(state, "lines", f"v{v}", "deployed.json"), deployed(h, f"{v}-rc.1", "x"))
        herdr = os.path.join(self.bin, "herdr")
        with open(herdr, "w", encoding="utf-8") as f:
            f.write(f"#!{sys.executable} -I\nimport json, sys\n"
                    f"json.dump(sys.argv[1:], open({self.log!r}, 'w', encoding='utf-8'), ensure_ascii=False)\n"
                    "print('{\"ok\":true}')\n")
        os.chmod(herdr, 0o755)

    @staticmethod
    def dump(path, obj):
        with open(path, "w", encoding="utf-8") as f:
            json.dump(obj, f)

    def git(self, *args):
        env = {"PATH": os.environ.get("PATH", "/usr/bin:/bin"), "HOME": self.home, "GIT_CONFIG_GLOBAL": os.devnull,
               "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
               "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid"}
        subprocess.run(["git", "-C", self.repo, *args], check=True, capture_output=True, timeout=30, env=env)

    def write_repo(self, changelog, usage):
        os.makedirs(os.path.join(self.repo, "docs"), exist_ok=True)
        req = os.path.join(self.repo, "oh-my-moda", "docs", "requirements", "sa")
        os.makedirs(req, exist_ok=True)
        with open(os.path.join(req, "REQ-901-x.md"), "w", encoding="utf-8") as f:
            f.write("# REQ-901\n")
        for name, text in (("changelog.md", changelog), ("usage.md", usage)):
            with open(os.path.join(self.repo, "docs", name), "w", encoding="utf-8") as f:
                f.write(text)
        with open(os.path.join(self.repo, "oh-my-moda", "docs", "requirements", "backlog.md"), "w", encoding="utf-8") as f:
            f.write(BACKLOG)
        if not os.path.isdir(os.path.join(self.repo, ".git")):
            self.git("init", "-q", "-b", "main")
        self.git("add", "-A")
        self.git("commit", "-qm", "docs")

    def run_announce(self, *args):
        env = {"HOME": self.home, "PATH": self.bin + os.pathsep + os.environ.get("PATH", "/usr/bin:/bin"),
               "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1"}
        return subprocess.run([sys.executable, "-I", SCRIPT, *args, "--repo", self.repo], capture_output=True,
                              text=True, timeout=60, env=env, cwd=self.cwd)

    def sent(self):
        if not os.path.exists(self.log):
            return None
        with open(self.log, encoding="utf-8") as f:
            return json.load(f)

    def last(self, r):
        return r.stdout.rstrip("\n").splitlines()[-1]

    def test_special_chars_reach_herdr_verbatim(self):
        r = self.run_announce("v9.1.0")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(self.last(r), "ANNOUNCE OK v9.1.0 → wD:p12")
        argv = self.sent()
        self.assertIsNotNone(argv, "herdr 沒被呼叫")
        self.assertEqual(argv[:3], ["agent", "prompt", "wD:p12"])
        self.assertEqual(len(argv), 4, argv)
        text = argv[3]
        self.assertIn(TRICKY, text.splitlines())
        self.assertIn("`--fork-session` 旗標搭配 `--resume` 或 `--continue`", text)
        # dry-run 印出的全文與實際送出的 argv 逐字相同
        dry = self.run_announce("v9.1.0", "--dry-run").stdout.rstrip("\n").rsplit("\n", 1)[0]
        self.assertEqual(text, dry)
        self.assertFalse(os.path.exists(os.path.join(self.cwd, "PWNED-BT")), "反引號被 shell 執行")
        self.assertFalse(os.path.exists(os.path.join(self.cwd, "PWNED-CS")), "$() 被 shell 執行")

    def test_same_content_sent_once(self):
        """2026-12-16：v0.6.0【版本更新】送了兩次 → 同 tag／pane／全文只送一次；--force 重送。"""
        self.assertEqual(self.last(self.run_announce("v9.1.0")), "ANNOUNCE OK v9.1.0 → wD:p12")
        os.remove(self.log)
        r = self.run_announce("v9.1.0")
        self.assertIn("同內容已送過", self.last(r))
        self.assertIsNone(self.sent(), "重複時不得呼叫 herdr")
        self.assertEqual(self.last(self.run_announce("v9.1.0", "--force")), "ANNOUNCE OK v9.1.0 → wD:p12")
        self.assertIsNotNone(self.sent())

    def test_task_list_only_from_section(self):
        r = self.run_announce("v9.1.0", "--dry-run")
        self.assertEqual(r.returncode, 0, r.stdout)
        first = r.stdout.splitlines()[0]
        self.assertTrue(first.startswith("【版本更新】oh my jet v9.1.0（部署 abcdef12"), first)
        self.assertTrue(first.endswith("任務 SA-900、SA-901、D-902。"), first)
        self.assertIn("\n## oh my jet v9.1.0（2026-12-09", r.stdout, "新格式段落標題（產品名在前）照常辨識")
        self.assertNotIn("SA-998", r.stdout)
        self.assertNotIn("SA-999", r.stdout)
        self.assertIn("「--list-models 旗標（SA-900）」（SA-900）", r.stdout)
        self.assertIn("「分叉會話」（SA-901）", r.stdout)
        self.assertNotIn("不相干", r.stdout)

    def test_dry_run_does_not_call_herdr(self):
        r = self.run_announce("v9.1.0", "--dry-run", "--to", "wD:p99")
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertEqual(self.last(r), "ANNOUNCE OK v9.1.0 → wD:p99（dry-run，未送出）")
        self.assertIsNone(self.sent())

    def assertFail(self, r, needle):
        self.assertEqual(r.returncode, 1, r.stdout + r.stderr)
        self.assertTrue(self.last(r).startswith("ANNOUNCE FAIL "), self.last(r))
        self.assertIn(needle, self.last(r))
        self.assertIsNone(self.sent(), "FAIL 時不得呼叫 herdr")

    def test_literal_backslash_n_fails(self):
        self.assertFail(self.run_announce("v9.2.0"), "字面 \\n")

    def test_missing_req_path_fails(self):
        self.assertFail(self.run_announce("v9.3.0"), "REQ-404-nope.md")

    def test_missing_section_fails(self):
        self.assertFail(self.run_announce("v9.9.0"), "找不到 ## v9.9.0 段落")

    def test_missing_usage_section_fails(self):
        self.assertFail(self.run_announce("v9.4.0"), "沒有使用方式教學段落：SA-930")

    def test_deploy_mismatch_fails(self):
        self.assertFail(self.run_announce("v9.0.0"), "找不到 v9.0.0 的部署紀錄")

    # ── Redo 的任務不寫成本版功能（handoff/PROMOTE-STALE-VERDICT-lead.md）──
    def test_final_redo_in_feature_list_fails(self):
        self.assertFail(self.run_announce("v9.5.0"), "SA-950 在 backlog 是 Redo（驗收未通過），不得列為本版功能")

    def test_final_redo_listed_separately(self):
        r = self.run_announce("v9.6.0", "--dry-run")
        self.assertEqual(r.returncode, 0, r.stdout)
        first = r.stdout.splitlines()[0]
        self.assertTrue(first.endswith("任務 SA-900；未通過驗收，待重做：SA-950。"), first)
        self.assertIn("### 未通過驗收，待重做\n以下任務本版驗收未通過（backlog：Redo），不是本版功能，下一版重做。\n- SA-950:", r.stdout)
        self.assertNotIn("（SA-950）", r.stdout)            # 不查／不列教學段落

    def test_rc_not_filtered_by_old_redo(self):
        self.dump(os.path.join(self.home, ".local", "state", "oh-my-moda", "lines", "v9.5.0", "deployed.json"),
                  deployed("55555555", "9.5.0-rc.1", "SA-950"))
        r = self.run_announce("v9.5.0-rc.1", "--dry-run")
        self.assertFail(r, "沒有使用方式教學段落：SA-950")   # 照一般任務檢查，不因 backlog 的舊 Redo 被移走

    # ── rc 的「含前版任務」Redo（2026-12-20：v0.8.0-rc.1 把判定早於部署的 SA-089／093／203 列成功能）──
    def rc2(self, when, report=REPORT, changelog=None):
        os.makedirs(os.path.join(self.repo, "docs", "releases"), exist_ok=True)
        if report is not None:
            with open(os.path.join(self.repo, "docs", "releases", "v9.7.0-rc.2.md"), "w", encoding="utf-8") as f:
                f.write(report)
        if report is not None or changelog is not None:
            self.write_repo(changelog or CHANGELOG, USAGE)
        d = os.path.join(self.home, ".local", "state", "oh-my-moda", "lines", "v9.7.0")
        os.makedirs(d, exist_ok=True)
        dep = deployed("77777777", "9.7.0-rc.2", "SA-900")
        dep["time"] = when
        self.dump(os.path.join(d, "deployed.json"), dep)
        return self.run_announce("v9.7.0-rc.2", "--dry-run")

    def test_rc_prior_redo_before_deploy_fails(self):
        r = self.rc2("2099-01-01 00:00:00")
        self.assertFail(r, "SA-950（Redo 判定 ")
        self.assertIn("早於 v9.7.0-rc.2 部署 2099-01-01 00:00:00", self.last(r))
        self.assertIn("請在 ## v9.7.0-rc.2 段落把它移到「### 未通過驗收，待重做」下", self.last(r))

    def test_rc_prior_redo_after_deploy_not_flagged(self):
        r = self.rc2("2000-01-01 00:00:00")        # 判定晚於部署＝對本 rc 的新判定，寫 changelog 時未知
        self.assertFail(r, "沒有使用方式教學段落：SA-950")

    def test_rc_new_task_not_flagged(self):
        r = self.rc2("2099-01-01 00:00:00", report=REPORT.replace("- 任務：SA-900", "- 任務：SA-900 SA-950"))
        self.assertFail(r, "沒有使用方式教學段落：SA-950")   # 本 rc 新合入：尚待重新驗收，照舊不依 backlog

    def test_rc_without_report_not_flagged(self):
        r = self.rc2("2099-01-01 00:00:00", report=None)
        self.assertFail(r, "沒有使用方式教學段落：SA-950")

    def test_rc_prior_redo_in_redo_section_ok(self):
        fixed = CHANGELOG.replace("- SA-950: 前版帶入、驗收早已未通過", "\n### 未通過驗收，待重做\n- SA-950: 前版帶入、驗收早已未通過")
        r = self.rc2("2099-01-01 00:00:00", changelog=fixed)
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertTrue(r.stdout.splitlines()[0].endswith("任務 SA-900；未通過驗收，待重做：SA-950。"), r.stdout)

    def test_final_requires_backlog(self):
        self.git("rm", "-q", "oh-my-moda/docs/requirements/backlog.md")
        self.git("commit", "-qm", "rm backlog")
        self.assertFail(self.run_announce("v9.1.0"), "讀不到 main:oh-my-moda/docs/requirements/backlog.md")

    def install_line(self, r):
        self.assertEqual(r.returncode, 0, r.stdout)
        return next(ln for ln in r.stdout.splitlines() if ln.startswith("下載／安裝："))

    def test_final_tag_rc_deployed_points_to_release_asset(self):
        line = self.install_line(self.run_announce("v9.1.0", "--dry-run"))
        self.assertIn("https://github.com/wusung/oh-my-moda/releases/download/v9.1.0/"
                      "ommd-v9.1.0-x86_64-unknown-linux-gnu.tar.gz", line)
        self.assertIn("--version 為 oh-my-moda-cli 9.1.0）", line)
        self.assertIn("目前仍是 oh-my-moda-cli 9.1.0-rc.1", line)
        self.assertIn("install_release.py", line)
        self.assertNotIn("本機已更新", line)

    def rc_version(self, version):
        state = os.path.join(self.home, ".local", "state", "oh-my-moda")
        dep = deployed("abcdef12", "9.1.0-rc.1", "SA-900 SA-901 D-902 SA-998")
        dep["version"] = version
        self.dump(os.path.join(state, "deployed.json"), dep)
        return self.install_line(self.run_announce("v9.1.0", "--dry-run"))

    def test_final_tag_new_version_format(self):
        """REBRAND-version-check：rc 印「<版號> (oh my jet)」→ 正式版 asset 的 --version 用同一格式。"""
        line = self.rc_version("9.1.0-rc.1 (oh my jet)")
        self.assertIn("--version 為 9.1.0 (oh my jet)）", line)
        self.assertNotIn("oh-my-moda-cli", line)
        self.assertNotIn("--version 為 9.1.0-rc.1", line)

    def test_final_tag_unknown_version_format_lists_both(self):
        line = self.rc_version("weird")
        self.assertIn("--version 為 「oh-my-moda-cli 9.1.0」或「9.1.0 (oh my jet)」）", line)

    def test_final_tag_installed_says_release_binary(self):
        state = os.path.join(self.home, ".local", "state", "oh-my-moda")
        self.dump(os.path.join(state, "deployed.json"), deployed("abcdef12", "9.1.0", "SA-900 SA-901 D-902"))
        line = self.install_line(self.run_announce("v9.1.0", "--dry-run"))
        self.assertIn("本機主執行檔已換成正式版 /home/x/.cargo/bin/ommd（oh-my-moda-cli 9.1.0；來源 GitHub Release v9.1.0 的 "
                      "ommd-v9.1.0-x86_64-unknown-linux-gnu.tar.gz", line)
        self.assertIn("deploy-ommd.sh --rollback", line)
        self.assertNotIn("rc.", line)

    def test_line_slot_install_text_unchanged(self):
        self.dump(os.path.join(self.home, ".local", "state", "oh-my-moda", "deployed.json"), deployed("abcdef12", "9.0.9-rc.1", "x"))
        os.makedirs(os.path.join(self.home, ".local", "state", "oh-my-moda", "lines", "v9.1.0"), exist_ok=True)
        self.dump(os.path.join(self.home, ".local", "state", "oh-my-moda", "lines", "v9.1.0", "deployed.json"),
                  deployed("abcdef12", "9.1.0-rc.1", "x"))
        line = self.install_line(self.run_announce("v9.1.0", "--dry-run"))
        self.assertTrue(line.startswith("下載／安裝：本機已更新 /home/x/.cargo/bin/ommd"), line)
        self.assertIn("並行槽部署不支援 --rollback", line)


if __name__ == "__main__":
    unittest.main()

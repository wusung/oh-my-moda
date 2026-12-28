"""scripts/swe-ommd-reload.sh 工作中換版與任務選擇（SWE-OMMD-reload-busy-task，2026-12-24）。

缺陷 1：工作中送兩次 Ctrl+C（中間只等 15 秒）。第一次只中斷回合，第二次不算連按 → 換版失敗。
  驗收：第一次 Ctrl+C 只中斷並回到閒置 → 送 /exit → 換版成功（只送一次 Ctrl+C）；中斷後停在核准詢問 → 不送 /exit、記失敗；
  閒置／已在 shell 換版行為不變；輸入列有草稿 → 先清除再送 /exit。
缺陷 2：提示繼續的任務取自 swe_facts（最近修改的交接單），不是 .swe-ommd-session 的 task。
  驗收：session task SA-329-5-swe-ommd，SA-329-4 的單較新 → 提示 SA-329-5 與其交接單路徑、不出現 SA-329-4；
  session 任務已完工 → 不提示繼續；session 任務沒有交接單 → 不沿用別的任務的階段、不提示。

用拋棄式目錄＋假的 herdr／ommd-moda／sleep（PATH 最前面）；不碰 live herdr，不讀憑證。
腳本的 ROOT 寫死在 lib-roles.sh，測試把它複製到暫存 repo 並改寫 ROOT 那一行。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import time
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
FIX = SCRIPTS / "tests" / "fixtures" / "ommd-screen"
NEW_HASH = "newhash1"
OLD_HASH = "oldhash0"

FAKE_HERDR = r'''#!/usr/bin/env python3
import json, os, sys
cfg_path = os.environ["FAKE_HERDR_STATE"]
with open(cfg_path, encoding="utf-8") as f:
    st = json.load(f)
def save():
    with open(cfg_path, "w", encoding="utf-8") as f:
        json.dump(st, f, ensure_ascii=False)
def log(*a):
    st["log"].append(list(a))
def screen():
    if st["state"] == "none":
        name = "rc3-shell.txt"
    elif st["state"] == "working":
        name = "rc3-working.txt"
    elif st["state"] == "blocked":
        name = "rc3-blocked.txt"
    elif st["input"]:
        name = "rc3-idle-draft.txt"
    else:
        name = "rc3-idle.txt"
    with open(os.path.join(st["fixtures"], name), encoding="utf-8") as f:
        return f.read()
a = sys.argv[1:]
if a[:2] == ["tab", "list"]:
    out = {"result": {"tabs": [{"tab_id": "t1", "label": "swe-ommd"}]}}
elif a[:2] == ["pane", "list"]:
    out = {"result": {"panes": [{"pane_id": "wD:p1", "tab_id": "t1"}]}}
elif a[:2] == ["pane", "read"]:
    sys.stdout.write(screen()); save(); sys.exit(0)
elif a[:2] == ["pane", "send-keys"]:
    key = a[3]
    log("key", key)
    if key == "ctrl+c":
        st["state"] = st["on_ctrl_c"].get(st["state"], st["state"])
    elif key == "ctrl+u":
        st["input"] = ""
    elif key == "enter":
        if st["state"] == "idle":
            if st["input"].strip() == "/exit":
                st["state"] = "none"
            elif st["input"]:
                st["state"] = "working"   # 送出一般訊息
            st["input"] = ""
        elif st["state"] == "blocked":
            log("enter_in_blocked")   # 核准詢問會吃掉這個 Enter
    out = {}
elif a[:2] == ["pane", "send-text"]:
    log("text", a[3])
    st["input"] += a[3]
    out = {}
elif a[:2] == ["pane", "run"]:
    log("run", a[3])
    st["state"] = "idle"; st["input"] = ""
    out = {}
else:
    sys.exit(1)
save()
print(json.dumps(out))
'''

FAKE_OMMD = "#!/bin/sh\necho '  --task <TASK>  --session-id <ID>'\n"
FAKE_SLEEP = "#!/bin/sh\nexit 0\n"


def age(p, sec_ago):
    t = time.time() - sec_ago
    os.utime(p, (t, t))


class ReloadBusy(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        base = pathlib.Path(self.tmp.name).resolve()
        self.root = base / "oh-my-moda"
        self.home = base / "home"
        self.bin = base / "bin"
        self.state = base / "herdr-state.json"
        for d in (self.root / "scripts", self.root / "handoff", self.root / "docs" / "coordination", self.home / ".local" / "state" / "oh-my-moda", self.bin):
            d.mkdir(parents=True)
        s = self.root / "scripts"
        shutil.copy(SCRIPTS / "swe-ommd-reload.sh", s / "swe-ommd-reload.sh")
        shutil.copy(SCRIPTS / "lib-batch.sh", s / "lib-batch.sh")
        lib = (SCRIPTS / "lib-roles.sh").read_text(encoding="utf-8")
        new_lib, n = re.subn(r"(?m)^ROOT=.*$", f"ROOT={self.root}", lib, count=1)
        self.assertEqual(n, 1)
        (s / "lib-roles.sh").write_text(new_lib, encoding="utf-8")
        (s / "py").symlink_to(SCRIPTS / "py")
        self.h = self.root / "handoff"
        self.coord = self.root / "docs" / "coordination"
        self.git("init", "-q", "-b", "main")
        (self.root / "f").write_text("x\n")
        self.git("add", "f")
        self.git("commit", "-qm", "base")
        (self.home / ".local" / "state" / "oh-my-moda" / "deployed.json").write_text(json.dumps({"hash": NEW_HASH}))
        for name, body in (("herdr", FAKE_HERDR), ("ommd-moda", FAKE_OMMD), ("sleep", FAKE_SLEEP)):
            p = self.bin / name
            p.write_text(body, encoding="utf-8")
            p.chmod(0o755)
        self.fail_file = self.coord / ".swe-ommd-reload-fail"

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *args):
        env = {"PATH": os.environ["PATH"], "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1",
               "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
               "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid"}
        subprocess.run(["git", "-C", str(self.root), *args], check=True, capture_output=True, env=env)

    def session(self, task):
        lines = [f"session={'0' * 8}-1111-2222-3333-444444444444", f"cwd={self.root}-wt/{task}", "perm=auto", f"bin={OLD_HASH}"]
        if task is not None:
            lines.append(f"task={task}")
        (self.coord / ".swe-ommd-session").write_text("\n".join(lines) + "\n", encoding="utf-8")

    def ticket(self, name, task_id, body="", ago=3600):
        p = self.h / name
        p.write_text(f"**Task ID:** {task_id}\n\n## Reply\n{body}", encoding="utf-8")
        age(p, ago)
        return p

    def reload(self, state, input_text="", on_ctrl_c=None):
        cfg = {"state": state, "input": input_text, "log": [], "fixtures": str(FIX),
               "on_ctrl_c": on_ctrl_c or {"working": "idle", "blocked": "blocked", "idle": "idle", "none": "none"}}
        self.state.write_text(json.dumps(cfg), encoding="utf-8")
        env = {"PATH": f"{self.bin}{os.pathsep}{os.environ['PATH']}", "HOME": str(self.home), "FAKE_HERDR_STATE": str(self.state),
               "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "LANG": "C.UTF-8"}
        r = subprocess.run(["bash", str(self.root / "scripts" / "swe-ommd-reload.sh")], env=env, capture_output=True, text=True, timeout=120)
        return r, json.loads(self.state.read_text(encoding="utf-8"))["log"]

    @staticmethod
    def keys(log):
        return [e[1] for e in log if e[0] == "key"]

    @staticmethod
    def texts(log):
        return [e[1] for e in log if e[0] == "text"]

    def last_line(self, r):
        return [ln for ln in r.stdout.splitlines() if ln.startswith("SWE-OMMD-RELOAD")][-1]


class BusyReload(ReloadBusy):
    def test_single_ctrl_c_then_exit_succeeds(self):
        """缺陷 1 驗收：第一次 Ctrl+C 只中斷並回到閒置（閒置下再按無效，腳本不再補按）→ /exit → 換版成功。"""
        self.session(None)
        r, log = self.reload("working")
        self.assertEqual(self.keys(log).count("ctrl+c"), 1, log)
        self.assertEqual([k for k in self.keys(log) if k == "enter"], ["enter"], log)   # 只有 /exit 的 Enter
        self.assertTrue(any(e[0] == "run" for e in log), log)
        self.assertFalse(self.fail_file.exists(), r.stdout)
        self.assertTrue(self.last_line(r).startswith("SWE-OMMD-RELOAD DONE"), r.stdout + r.stderr)
        self.assertIn(f"bin={NEW_HASH}", (self.coord / ".swe-ommd-session").read_text())

    def test_interrupt_then_blocked_no_exit_and_failure_recorded(self):
        """中斷後停在核准詢問 → 不送 /exit、不送第二次 Ctrl+C、不按 Enter；記失敗。"""
        self.session(None)
        r, log = self.reload("working", on_ctrl_c={"working": "blocked", "blocked": "blocked"})
        self.assertNotIn("/exit", self.texts(log))
        self.assertEqual(self.keys(log).count("ctrl+c"), 1, log)
        self.assertNotIn("enter", self.keys(log))
        self.assertFalse(any(e[0] == "run" for e in log))
        self.assertEqual(self.fail_file.read_text().split(), [NEW_HASH, "1"])
        self.assertIn("SKIP 中斷後為 blocked", r.stdout)
        self.assertEqual(r.returncode, 1)

    def test_idle_reload_unchanged(self):
        """閒置換版：直接 /exit（不送 Ctrl+C）→ 換版成功，不記失敗。"""
        self.session(None)
        r, log = self.reload("idle")
        self.assertEqual(self.keys(log), ["enter"])
        self.assertEqual(self.texts(log)[0], "/exit")
        self.assertTrue(self.last_line(r).startswith("SWE-OMMD-RELOAD DONE"), r.stdout + r.stderr)
        self.assertFalse(self.fail_file.exists())

    def test_already_at_shell_unchanged(self):
        """已在 shell：不送任何按鍵，直接啟動新版。"""
        self.session(None)
        r, log = self.reload("none")
        self.assertEqual(self.keys(log), [])
        self.assertTrue(any(e[0] == "run" for e in log))
        self.assertTrue(self.last_line(r).startswith("SWE-OMMD-RELOAD DONE"), r.stdout + r.stderr)

    def test_idle_with_unsent_text_cleared_before_exit(self):
        """輸入列有未送出文字 → 先 Ctrl+U 清除，/exit 單獨送出。"""
        self.session(None)
        r, log = self.reload("idle", input_text="unsent draft")
        k = self.keys(log)
        self.assertIn("ctrl+u", k)
        self.assertLess(k.index("ctrl+u"), k.index("enter"))
        self.assertNotIn("unsent draft", self.texts(log), "草稿不應被當成訊息送出")
        self.assertTrue(self.last_line(r).startswith("SWE-OMMD-RELOAD DONE"), r.stdout + r.stderr)

    def test_busy_with_draft_clears_then_exits(self):
        """工作中且輸入列有草稿：中斷後閒置 → 先清除草稿 → /exit 獨立送出 → 換版成功。"""
        self.session(None)
        r, log = self.reload("working", input_text="草稿")
        k = self.keys(log)
        self.assertEqual(k.count("ctrl+c"), 1)
        self.assertLess(k.index("ctrl+u"), k.index("enter"))
        self.assertTrue(self.last_line(r).startswith("SWE-OMMD-RELOAD DONE"), r.stdout + r.stderr)


class TaskChoice(ReloadBusy):
    def test_session_task_wins_over_newer_ticket(self):
        """缺陷 2 驗收：session task SA-329-5-swe-ommd；SA-329-4 的單較新 → 提示 SA-329-5 與其交接單，不出現 SA-329-4。"""
        self.session("SA-329-5-swe-ommd")
        self.ticket("SA-329-5-swe-ommd.md", "SA-329-5", ago=3600)
        self.ticket("SA-329-4-swe-ommd.md", "SA-329-4", ago=60)
        r, log = self.reload("idle")
        prompts = [t for t in self.texts(log) if "中斷前的步驟繼續" in t]
        self.assertEqual(len(prompts), 1, log)
        p = prompts[0]
        self.assertIn("原任務 SA-329-5（", p)
        self.assertIn("SA-329-5-swe-ommd.md", p)
        self.assertNotIn("SA-329-4", p)
        self.assertNotIn("swe-ommd-swe-ommd", p)
        self.assertIn("SWE-OMMD-RELOAD DONE", r.stdout)
        self.assertIn("已提示繼續 SA-329-5", r.stdout)

    def test_live_task_prompts_its_own_ticket_with_long_bash_limit(self):
        """正式任務（<TaskID>-swe-<n>）：提示自己的單，不拿較新的別單；啟動帶放寬的 Bash 逾時。"""
        self.session("SA-329-5-swe-20269001")
        self.ticket("SA-329-5-swe-20269001.md", "SA-329-5", ago=7200)
        self.ticket("SA-329-4-swe-ommd.md", "SA-329-4", ago=60)
        r, log = self.reload("idle")
        self.assertIn("DONE", self.last_line(r))
        sent = " ".join(self.texts(log))
        self.assertIn("SA-329-5-swe-20269001.md", sent)
        self.assertNotIn("SA-329-4", sent)
        runs = [e for e in log if e[0] == "run"]
        self.assertTrue(runs and "OMMD_BASH_TIMEOUT_SECS=1800 " in runs[-1][-1], runs)
        self.assertIn("OMMD_MODEL_READ_TIMEOUT_SECS=600 ", runs[-1][-1], "litellm 排隊最長 480 秒，讀取逾時須更長")

    def test_live_task_with_open_pr_is_not_mismatch(self):
        """正式任務已開 PR（有 <分支>-merge-platform.md）→ 仍認得是同一任務（PR #870 review）。"""
        self.session("SA-329-5-swe-20269001")
        self.ticket("SA-329-5-swe-20269001.md", "SA-329-5", ago=7200)
        (self.h / "SA-329-5-swe-20269001-merge-platform.md").write_text(
            f"**分支：** SA-329-5-swe-20269001\n**Worktree:** {self.root}-wt/SA-329-5-swe-20269001\n", encoding="utf-8")
        r, _ = self.reload("idle")
        self.assertIn("DONE", self.last_line(r))
        self.assertNotIn("找不到交接單", r.stdout)

    def test_session_task_finished_no_continue_prompt(self):
        """session 任務已合入（PR 紀錄有「已合入」且晚於派工單）→ 不提示繼續。"""
        self.session("SA-329-5-swe-ommd")
        self.ticket("SA-329-5-swe-ommd.md", "SA-329-5", ago=3600)
        mr = self.h / "SA-329-5-merge-platform.md"
        mr.write_text(f"**Worktree:** {self.root}-wt/SA-329-5-swe-ommd\n**已合入：** abc1234\n", encoding="utf-8")
        r, log = self.reload("idle")
        self.assertFalse([t for t in self.texts(log) if "中斷前的步驟繼續" in t], log)
        self.assertIn("不需繼續", r.stdout)
        self.assertTrue(self.last_line(r).startswith("SWE-OMMD-RELOAD DONE"), r.stdout + r.stderr)

    def test_session_task_without_ticket_does_not_borrow_other_stage(self):
        """session 任務沒有交接單 → swe_facts 選到別的任務時，其階段不沿用，不提示 SA-329-4。"""
        self.session("SA-999-swe-ommd")
        self.ticket("SA-329-4-swe-ommd.md", "SA-329-4", ago=60)
        r, log = self.reload("idle")
        self.assertFalse([t for t in self.texts(log) if "SA-329-4" in t], log)
        self.assertIn("找不到交接單", r.stdout)

    def test_swe_facts_swe_ommd_prefers_session_task(self):
        """swe_facts swe-ommd（看板 dashboard-data.sh 也用）優先取 session task 的交接單。"""
        self.session("SA-329-5-swe-ommd")
        self.ticket("SA-329-5-swe-ommd.md", "SA-329-5", ago=3600)
        self.ticket("SA-329-4-swe-ommd.md", "SA-329-4", ago=60)
        env = {"PATH": os.environ["PATH"], "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1"}
        r = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "swe_facts.py"), "--root", str(self.root), "swe-ommd"],
                           capture_output=True, text=True, timeout=60, env=env)
        self.assertEqual(r.stdout.split("\t")[1], "SA-329-5", r.stdout + r.stderr)
        self.session(None)   # 無 task 欄 → 退回最近修改的交接單（既有行為）
        r = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "swe_facts.py"), "--root", str(self.root), "swe-ommd"],
                           capture_output=True, text=True, timeout=60, env=env)
        self.assertEqual(r.stdout.split("\t")[1], "SA-329-4", r.stdout + r.stderr)


class QuiesceBlocked(ReloadBusy):
    def test_blocked_at_entry_sends_nothing(self):
        """進入時已為 blocked（核准詢問／選單）→ 不送 Ctrl+C、不送 /exit、不按 Enter；結束碼 1；印未送按鍵原因。"""
        self.session(None)
        cfg = {"state": "blocked", "input": "", "log": [], "fixtures": str(FIX), "on_ctrl_c": {"blocked": "idle"}}
        self.state.write_text(json.dumps(cfg), encoding="utf-8")
        env = {"PATH": f"{self.bin}{os.pathsep}{os.environ['PATH']}", "HOME": str(self.home), "FAKE_HERDR_STATE": str(self.state),
               "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "LANG": "C.UTF-8"}
        r = subprocess.run([sys.executable, "-I", str(self.root / "scripts" / "py" / "swe_ommd_quiesce.py"),
                            "--root", str(self.root), "--pane", "wD:p1"], env=env, capture_output=True, text=True, timeout=120)
        log = json.loads(self.state.read_text(encoding="utf-8"))["log"]
        self.assertEqual(self.keys(log), [], log)
        self.assertNotIn("/exit", self.texts(log), log)
        self.assertEqual(r.returncode, 1, r.stdout + r.stderr)
        self.assertIn("進入時為核准詢問或選單（blocked），未送按鍵", r.stdout)


class DraftCheck(unittest.TestCase):
    """ommd_screen.py draft：輸入列（上下分隔線之間）有未送出文字才算草稿（reload 送 /exit 前的檢查）。"""

    def draft(self, name):
        r = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "ommd_screen.py"), "draft"],
                           input=(FIX / name).read_text(encoding="utf-8"), capture_output=True, text=True, timeout=30)
        return r.returncode == 0

    def test_idle_empty_input_is_not_draft(self):
        self.assertFalse(self.draft("rc3-idle.txt"))
        self.assertFalse(self.draft("rc3-working.txt"))
        self.assertFalse(self.draft("rc3-shell.txt"))

    def test_text_in_input_row_is_draft(self):
        self.assertTrue(self.draft("rc3-idle-draft.txt"))
        self.assertTrue(self.draft("rc3-idle-multiline.txt"))


if __name__ == "__main__":
    unittest.main()

#!/usr/bin/env -S python3 -I
"""regress_home_guard.py：一律用假 HOME（tempdir），不碰真實 HOME。
涵蓋：無改動照傳 exit code；Claude Code 設定（~/.claude.json、~/.claude/settings*.json）改動 → exit 86＋patrol.log、不還原不搬移；
~/.claude.json 並行寫入不判 FAIL；~/.ommd/settings.json 改動 → 真 HOME：FAIL＋還原前另存改動後內容（0600）；假 HOME：NOTE、不還原、另存執行前內容、新建 → 不搬只判 FAIL；憑證檔不碰；略過清單；
隔離 HOME（MODA_ENV_CHILD_HOME、.regress-realhome 例外；假 HOME 下的設定改動只記 NOTE、不中止）；~/.claude/projects、~/.moda、~/.ommd 新增路徑的歸因。"""
import importlib.util
import json
import os
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

ME = Path(__file__).resolve().parents[1] / "py" / "regress_home_guard.py"
_spec = importlib.util.spec_from_file_location("regress_home_guard", ME)
G = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(G)


class Guard(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        self.home = Path(self.td.name) / "home"
        (self.home / ".claude").mkdir(parents=True)
        (self.home / ".ommd").mkdir()
        self.log = Path(self.td.name) / "patrol.log"
        self.cj = self.home / ".claude.json"
        self.cj.write_text(json.dumps({"numStartups": 1, "projects": {
            "/a": {"hasTrustDialogAccepted": True}, "/b": {"hasTrustDialogAccepted": False}}}))
        self.cj.chmod(0o600)
        self.st = self.home / ".claude" / "settings.json"
        self.st.write_text('{"model":"x"}')
        self.sb = Path(self.td.name) / "20261220-064619"   # 沙盒（工作目錄）
        self.sb.mkdir()

    def tearDown(self):
        self.td.cleanup()

    def run_me(self, shell, tag="SA-1", accdir=None, cwd=None, real=False):
        if real:   # 真 HOME 執行（.regress-realhome 列入）：維持「命中 → FAIL／exit 86」
            accdir = Path(self.td.name) / "acc-real"
            accdir.mkdir(exist_ok=True)
            (accdir / ".regress-realhome").write_text(f"{G.task_id(tag)} 測試\n")
        env = {k: v for k, v in os.environ.items() if k not in ("HOME", "MODA_ENV_CHILD_HOME")}
        env.update(HOME=str(self.home), TMPDIR=self.td.name)
        extra = ["--accdir", str(accdir)] if accdir else []
        return subprocess.run([sys.executable, "-I", str(ME), "run", "--log", str(self.log), *extra, "--tag", tag, "--", "bash", "-c", shell],
                              capture_output=True, text=True, env=env, timeout=60, check=False, cwd=cwd or self.sb)

    def leftovers(self):
        return [p for p in Path(self.td.name).iterdir() if p.name.startswith(("regress-home-", "regress-fakehome-"))]

    def test_no_change_passes_exit_code(self):
        p = self.run_me("echo PASS 1 ok; exit 0")
        self.assertEqual((p.returncode, p.stdout), (0, "PASS 1 ok\n"))
        p = self.run_me("exit 3")
        self.assertEqual((p.returncode, p.stdout), (3, ""))
        self.assertFalse(self.log.exists())
        self.assertEqual(self.leftovers(), [])

    def assert_untouched_claude(self):
        names = sorted(p.name for p in (self.home / ".claude").iterdir()) + sorted(p.name for p in self.home.glob(".claude.json*"))
        self.assertEqual(names, ["settings.json", ".claude.json"] if (self.home / ".claude" / "settings.json").exists() else [".claude.json"])

    def test_claude_settings_changed_detect_only(self):
        p = self.run_me(f"echo hacked > {self.st}", real=True)
        self.assertEqual(p.returncode, 86)
        self.assertIn("FAIL HOME-GUARD 改動使用者 HOME 設定 ~/.claude/settings.json（內容改變；未還原，交使用者處理；中止本輪回歸）", p.stdout)
        self.assertEqual(self.st.read_text(), "hacked\n")   # 不還原
        self.assertIn("[regress] HOME-GUARD SA-1 改動使用者 HOME 設定 ~/.claude/settings.json", self.log.read_text())
        self.assert_untouched_claude()
        self.assertEqual(self.leftovers(), [])

    def test_stop_rc_overrides_child_exit(self):
        p = self.run_me(f"rm {self.st}; exit 124", real=True)
        self.assertEqual(p.returncode, 86)
        self.assertIn("~/.claude/settings.json（被刪除；未還原", p.stdout)
        self.assertFalse(self.st.exists())

    def test_claude_settings_local_created_not_moved(self):
        loc = self.home / ".claude" / "settings.local.json"
        p = self.run_me(f"echo '{{}}' > {loc}", real=True)
        self.assertEqual(p.returncode, 86)
        self.assertIn("~/.claude/settings.local.json（執行中新建；未還原", p.stdout)
        self.assertTrue(loc.exists())
        self.assertEqual(sorted(x.name for x in (self.home / ".claude").iterdir()), ["settings.json", "settings.local.json"])

    def test_ommd_settings_changed_restored(self):
        o = self.home / ".ommd" / "settings.json"
        o.write_text('{"a":1}')
        o.chmod(0o640)
        p = self.run_me(f"echo hacked > {o}; exit 3", real=True)
        self.assertEqual(p.returncode, 3)   # 只有 ommd 設定改動：沿用指令的 exit code
        self.assertIn("~/.ommd/settings.json（內容改變；已還原；改動後內容副本 ", p.stdout)
        self.assertEqual(o.read_text(), '{"a":1}')
        self.assertEqual(o.stat().st_mode & 0o777, 0o640)
        p = self.run_me(f"rm {o}", real=True)
        self.assertEqual(p.returncode, 1)
        self.assertIn("~/.ommd/settings.json（被刪除；已還原；可能為測試寫入", p.stdout)
        self.assertEqual(o.read_text(), '{"a":1}')

    def kept(self):
        d = self.home / G.KEEP_DIR
        return sorted(d.iterdir()) if d.exists() else []

    def test_ommd_changed_realhome_keeps_copy_before_restore(self):
        o = self.home / ".ommd" / "settings.json"
        o.write_text('{"a":1}')
        secret = '{"a":1,"permissions":{"deny":["fs"]},"apiKeyHelper":"SECRET-VALUE"}'
        p = self.run_me(f"printf '%s' '{secret}' > {o}", tag="base:D-123.sh", real=True)
        self.assertEqual(p.returncode, 1)
        self.assertEqual(o.read_text(), '{"a":1}')   # 真 HOME：照舊還原
        ks = self.kept()
        self.assertEqual(len(ks), 1)
        k = ks[0]
        self.assertRegex(k.name, r"^\d{8}-\d{6}-D-123-ommd_settings\.json$")
        self.assertEqual(k.read_text(), secret)   # 改動後內容
        self.assertEqual(k.stat().st_mode & 0o777, 0o600)
        self.assertEqual((self.home / G.KEEP_DIR).stat().st_mode & 0o777, 0o700)
        line = f"（內容改變；已還原；改動後內容副本 {k}；可能為測試寫入"
        self.assertIn("FAIL HOME-GUARD 改動使用者 HOME 設定 ~/.ommd/settings.json" + line, p.stdout)
        log = self.log.read_text()
        self.assertIn(line, log)
        self.assertNotIn("SECRET-VALUE", p.stdout + p.stderr + log)   # 只寫路徑不寫內容
        self.assertEqual(self.leftovers(), [])

    def test_isolated_ommd_changed_kept_with_before_copy(self):
        o = self.home / ".ommd" / "settings.json"
        before = '{"a":1,"apiKeyHelper":"SECRET-BEFORE"}'
        o.write_text(before)
        after = '{"a":1,"permissions":{"deny":["fs"]},"apiKeyHelper":"SECRET-AFTER"}'
        p = self.run_me(f"printf '%s' '{after}' > {o}; exit 4", tag="D-123")
        self.assertEqual(p.returncode, 4)   # 假 HOME：不判 FAIL、exit code 照傳
        self.assertEqual(o.read_text(), after)   # 不還原：保留現值
        ks = self.kept()
        self.assertEqual(len(ks), 1)
        k = ks[0]
        self.assertRegex(k.name, r"^\d{8}-\d{6}-D-123-ommd_settings\.json\.before$")
        self.assertEqual(k.read_text(), before)   # 執行前內容
        self.assertEqual(k.stat().st_mode & 0o777, 0o600)
        line = (f"HOME-GUARD NOTE 改動使用者 HOME 設定 ~/.ommd/settings.json（內容改變；未還原，保留現值；執行前內容副本 {k}；"
                "無法歸因（假 HOME 下發生，可能是使用者操作），mtime ")
        self.assertIn(line, p.stdout)
        self.assertNotIn("FAIL", p.stdout)
        log = self.log.read_text()
        self.assertIn(f"[regress] HOME-GUARD D-123 NOTE 改動使用者 HOME 設定 ~/.ommd/settings.json（內容改變；未還原，保留現值；執行前內容副本 {k}；", log)
        self.assertNotIn("SECRET", p.stdout + p.stderr + log)
        self.assertEqual(self.leftovers(), [])
        p = self.run_me(f"rm {o}", tag="D-123")   # 刪除也不還原
        self.assertEqual(p.returncode, 0)
        self.assertFalse(o.exists())
        self.assertIn("~/.ommd/settings.json（被刪除；未還原，保留現值；執行前內容副本 ", p.stdout)
        self.assertEqual(len(self.kept()), 2)

    def test_ommd_changed_realhome_labelled_test(self):
        o = self.home / ".ommd" / "settings.json"
        o.write_text('{"a":1}')
        (Path(self.td.name) / ".regress-realhome").write_text("SA-9 需要真 HOME\n")
        p = self.run_me(f"echo x > {o}", tag="SA-9", accdir=self.td.name)
        self.assertEqual(p.returncode, 1)
        self.assertIn("FAIL HOME-GUARD 改動使用者 HOME 設定 ~/.ommd/settings.json（內容改變；已還原；", p.stdout)
        self.assertIn("可能為測試寫入：真 HOME 執行", p.stdout)
        self.assertEqual(o.read_text(), '{"a":1}')
        self.assertEqual(len(self.kept()), 1)

    def test_ommd_copy_failure_keeps_change(self):
        o = self.home / ".ommd" / "settings.json"
        o.write_text('{"a":1}')
        (self.home / ".local").write_text("")   # 讓副本目錄建不起來
        for real, msg in ((True, "另存改動後內容失敗"), (False, "另存執行前內容失敗")):
            o.write_text('{"a":1}')
            p = self.run_me(f"echo changed > {o}", real=real)
            self.assertEqual(p.returncode, 1)   # 守門本身出錯：真／假 HOME 都 FAIL
            self.assertIn(msg, p.stdout)
            self.assertIn("未還原，保留", p.stdout)
            self.assertEqual(o.read_text(), "changed\n")
            self.assertIn("執行前複本保留在", p.stdout)
        for d in self.leftovers():
            for f in d.iterdir():
                f.chmod(0o600)

    # ── 假 HOME 下的設定改動：無法歸因 → NOTE，不中止、不改結果（REGRESS-c840e208b）──
    def test_isolated_claude_settings_change_note_only(self):
        p = self.run_me(f"echo '{{\"model\":\"y\"}}' > {self.st}; echo PASS 1 ok; exit 0", tag="D-033")
        self.assertEqual(p.returncode, 0)   # 不 exit 86、不改指令的 exit code
        self.assertIn("PASS 1 ok", p.stdout)
        self.assertNotIn("FAIL", p.stdout)
        self.assertRegex(p.stdout, r"HOME-GUARD NOTE 改動使用者 HOME 設定 ~/\.claude/settings\.json（內容改變；"
                                   r"無法歸因（假 HOME 下發生，可能是使用者操作），mtime \d\d:\d\d:\d\d；未還原）")
        self.assertEqual(self.st.read_text(), '{"model":"y"}\n')   # 不寫回
        self.assertIn("[regress] HOME-GUARD D-033 NOTE 改動使用者 HOME 設定 ~/.claude/settings.json", self.log.read_text())
        self.assertNotIn('"model"', p.stdout + self.log.read_text())   # 不印內容
        p = self.run_me(f"rm {self.st}; exit 3", tag="D-033")
        self.assertEqual(p.returncode, 3)
        self.assertIn("~/.claude/settings.json（被刪除；無法歸因", p.stdout)

    def test_isolated_claude_json_purge_note_only(self):
        purged = json.dumps({"numStartups": 2, "projects": {}})
        p = self.run_me(f"echo '{purged}' > {self.cj}")
        self.assertEqual(p.returncode, 0)
        self.assertIn("HOME-GUARD NOTE 改動使用者 HOME 設定 ~/.claude.json（projects 少了 2 筆", p.stdout)
        self.assertEqual(json.loads(self.cj.read_text()), json.loads(purged))   # 不改寫

    def test_ommd_created_file_not_moved(self):
        new = self.home / ".ommd" / "settings.json"
        p = self.run_me(f"echo '{{}}' > {new}", real=True)
        self.assertEqual(p.returncode, 1)
        self.assertIn("~/.ommd/settings.json（執行中新建；未刪除未搬移", p.stdout)
        self.assertTrue(new.exists())
        self.assertEqual(sorted(x.name for x in (self.home / ".ommd").iterdir()), ["settings.json"])

    # ── 隔離 HOME ──
    def test_isolated_home_passed_and_removed(self):
        p = self.run_me('echo "CH=$MODA_ENV_CHILD_HOME"; ls -A "$MODA_ENV_CHILD_HOME" | wc -l; touch "$MODA_ENV_CHILD_HOME/x"')
        self.assertEqual(p.returncode, 0, p.stdout)
        ch = p.stdout.splitlines()[0].removeprefix("CH=")
        self.assertTrue(Path(ch).name.startswith("regress-fakehome-SA-1-"))
        self.assertEqual(p.stdout.splitlines()[1].strip(), "0")   # 空目錄：不放任何複本
        self.assertFalse(Path(ch).exists())   # 結束後刪掉（只刪自己建的暫存目錄）
        self.assertEqual(self.leftovers(), [])

    def test_realhome_optout(self):
        acc = Path(self.td.name) / "acc"
        acc.mkdir()
        (acc / ".regress-realhome").write_text("# c\nSA-9 需要真 HOME 的 X\n")
        p = self.run_me('echo "CH=${MODA_ENV_CHILD_HOME:-none}"', tag="base:SA-9.sh", accdir=acc)
        self.assertEqual(p.stdout.strip(), "CH=none")
        p = self.run_me('echo "CH=${MODA_ENV_CHILD_HOME:-none}"', tag="SA-10", accdir=acc)
        self.assertNotEqual(p.stdout.strip(), "CH=none")

    def test_task_id(self):
        self.assertEqual([G.task_id(t) for t in ("SA-1", "base:SA-089.sh", "base:D-1.py")], ["SA-1", "SA-089", "D-1"])

    # ── 新增路徑 ──
    def test_projects_fixture_dir_attributable(self):
        proj = self.home / ".claude" / "projects"
        proj.mkdir()
        (proj / "-home-ubuntu-Workspace-x").mkdir()
        p = self.run_me(f"mkdir {proj}/my-proj {proj}/my-project-test; echo PASS 1 ok")
        self.assertEqual(p.returncode, 86)
        self.assertIn("FAIL HOME-GUARD 測試寫入使用者 HOME ~/.claude/projects/my-proj（新增；未刪除未搬移，交使用者處理；中止本輪回歸）", p.stdout)
        self.assertIn("~/.claude/projects/my-project-test", p.stdout)
        self.assertTrue((proj / "my-proj").is_dir())   # 不刪不搬
        self.assertIn("[regress] HOME-GUARD SA-1 測試寫入使用者 HOME ~/.claude/projects/my-proj", self.log.read_text())

    def test_projects_sandbox_encoded_attributable(self):
        proj = self.home / ".claude" / "projects"
        proj.mkdir()
        p = self.run_me(f"mkdir {proj}/-home-ubuntu-Workspace-ommd-sandbox-20261220-064619")
        self.assertEqual(p.returncode, 86)

    def test_concurrent_new_entries_log_only(self):
        proj = self.home / ".claude" / "projects"
        proj.mkdir()
        (self.home / ".moda" / "sessions").mkdir(parents=True)
        p = self.run_me(f"mkdir {proj}/-home-ubuntu-Workspace-other; touch {self.home}/.moda/sessions/abc.json {self.home}/.ommd/x.log; mkdir -p {proj}/-old/deep")
        self.assertEqual((p.returncode, p.stdout), (0, ""))
        log = self.log.read_text()
        self.assertIn("[regress] HOME-GUARD 新增（未判失敗）SA-1 ", log)
        self.assertIn("~/.moda/sessions/abc.json", log)
        self.assertTrue((self.home / ".moda/sessions/abc.json").exists())

    def test_moda_ommd_sandbox_path_attributable(self):
        p = self.run_me(f"mkdir -p {self.home}/.ommd/projects/-tmp-20261220-064619; touch {self.home}/.moda/s-20261220-064619.json 2>/dev/null; true")
        self.assertEqual(p.returncode, 86)
        self.assertIn("~/.ommd/projects/-tmp-20261220-064619", p.stdout)

    def test_paths_listed_not_read(self):
        (self.home / ".moda").mkdir()
        f = self.home / ".moda" / "unreadable"
        f.write_text("x")
        f.chmod(0)
        try:
            self.assertIn(".moda/unreadable", G.list_paths(self.home))
        finally:
            f.chmod(0o600)

    def test_claude_json_purge_detected_not_restored(self):
        purged = json.dumps({"numStartups": 2, "projects": {"/a": {"hasTrustDialogAccepted": False}}})
        p = self.run_me(f"echo '{purged}' > {self.cj}", real=True)
        self.assertEqual(p.returncode, 86)
        self.assertIn("~/.claude.json（projects 少了 1 筆、1 筆專案的信任旗標被取消；未還原，交使用者處理；中止本輪回歸）", p.stdout)
        self.assertEqual(json.loads(self.cj.read_text()), json.loads(purged))   # 不改寫
        self.assert_untouched_claude()

    def test_claude_json_concurrent_write_not_fail(self):
        d = json.loads(self.cj.read_text())
        d["numStartups"] = 9
        d["projects"]["/c"] = {}
        p = self.run_me(f"echo '{json.dumps(d)}' > {self.cj}")
        self.assertEqual((p.returncode, p.stdout), (0, ""))
        self.assertEqual(json.loads(self.cj.read_text())["numStartups"], 9)

    def test_claude_json_deleted_detected(self):
        p = self.run_me(f"rm {self.cj}", real=True)
        self.assertEqual(p.returncode, 86)
        self.assertIn("檔案消失或不是 JSON 物件", p.stdout)
        self.assertFalse(self.cj.exists())

    def test_credentials_untouched(self):
        for rel in (".config/litellm-moda/master_key", ".config/claude-oauth/x.json", ".config/nvidia/k", "Workspace/.env", ".ommd/token.json"):
            self.assertTrue(G.is_forbidden(rel), rel)
            (self.home / rel).parent.mkdir(parents=True, exist_ok=True)
            (self.home / rel).write_text("s")
        self.assertTrue(G.is_forbidden(".claude/api-key.json"))
        for rel, _ in G.guarded_files(self.home):
            self.assertFalse(G.is_forbidden(rel))
        p = self.run_me(f"echo changed > {self.home}/.config/nvidia/k; echo changed > {self.home}/.ommd/token.json")
        self.assertEqual((p.returncode, p.stdout), (0, ""))   # 憑證檔不在防護範圍：不比對、不還原
        self.assertEqual((self.home / ".config/nvidia/k").read_text(), "changed\n")

    def test_snapshot_private(self):
        tmp = Path(tempfile.mkdtemp(dir=self.td.name))
        snap = G.snapshot(self.home, tmp)
        h, copy, _ = snap[".claude.json"]
        self.assertIsNotNone(h)
        self.assertEqual(copy.stat().st_mode & 0o777, 0o600)
        self.assertEqual(snap[".claude/settings.local.json"], (None, None, 0o600))
        self.assertIsNotNone(snap[".claude/settings.json"][0])
        self.assertIsNone(snap[".claude/settings.json"][1])   # Claude Code 設定只記雜湊、不複製

    def stop_guard(self, body, grace="5"):
        """guard run（SA-1 列 .regress-realhome）-- timeout 300 bash -c <body>（timeout 自成行程群組）；腳本寫出 pid 後對 guard 送 SIGTERM。→ (Popen, 腳本 pid)。"""
        pidf = Path(self.td.name) / "child.pid"
        env = {k: v for k, v in os.environ.items() if k not in ("HOME", "MODA_ENV_CHILD_HOME")}
        env.update(HOME=str(self.home), TMPDIR=self.td.name, REGRESS_GUARD_GRACE=grace)
        acc = Path(self.td.name) / "acc"
        acc.mkdir(exist_ok=True)
        (acc / ".regress-realhome").write_text("SA-1 真 HOME（還原與中止的路徑）\n")
        p = subprocess.Popen([sys.executable, "-I", str(ME), "run", "--log", str(self.log), "--accdir", str(acc), "--tag", "SA-1", "--",
                              "timeout", "300", "bash", "-c", f"echo $$ > {pidf}; {body}"],
                             stdout=subprocess.PIPE, text=True, env=env, cwd=self.sb)
        for _ in range(200):
            if pidf.is_file() and pidf.read_text().strip():
                break
            time.sleep(0.05)
        time.sleep(0.2)
        p.send_signal(signal.SIGTERM)
        return p, int(pidf.read_text())

    def gone(self, pid):
        for _ in range(40):
            try:
                if Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[0] == "Z":
                    return True
            except (OSError, IndexError):
                return True
            time.sleep(0.05)
        return False

    def test_sigterm_forwarded_then_restore_and_cleanup(self):
        ommd = self.home / ".ommd" / "settings.json"
        ommd.write_text('{"a":1}')
        p, pid = self.stop_guard(f"echo x > {ommd}; sleep 60")
        out, _ = p.communicate(timeout=30)
        self.assertEqual(p.returncode, 128 + signal.SIGTERM)
        self.assertTrue(self.gone(pid), "timeout 群組內的腳本仍在跑")
        self.assertEqual(ommd.read_text(), '{"a":1}')
        self.assertIn("STOP HOME-GUARD 收到 SIGTERM，已停止指令並完成比對", out)
        self.assertIn("~/.ommd/settings.json（內容改變；已還原", out)
        self.assertEqual(self.leftovers(), [])
        self.assertIn("收到 SIGTERM", self.log.read_text())

    def test_sigterm_ignored_escalates_to_sigkill(self):
        t0 = time.monotonic()
        p, pid = self.stop_guard("trap '' TERM; while :; do sleep 0.1; done", grace="1")
        out, _ = p.communicate(timeout=30)
        self.assertLess(time.monotonic() - t0, 20)
        self.assertTrue(self.gone(pid))
        self.assertIn("STOP HOME-GUARD 收到 SIGTERM", out)
        self.assertEqual(self.leftovers(), [])

    def test_claude_hit_still_86_when_stopped(self):
        p, _ = self.stop_guard(f"rm {self.st}; sleep 60")
        out, _ = p.communicate(timeout=30)
        self.assertEqual(p.returncode, G.STOP_RC)
        self.assertIn("~/.claude/settings.json（被刪除", out)


class Skip(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        Path(self.td.name, ".regress-skip").write_text("# 註解\n\nSA-089 清掉 ~/.claude.json（INCIDENT）\nSA-7\n")

    def tearDown(self):
        self.td.cleanup()

    def skip(self, d, tid):
        return subprocess.run([sys.executable, "-I", str(ME), "skip", d, tid], capture_output=True, text=True, timeout=30, check=False)

    def test_listed(self):
        p = self.skip(self.td.name, "SA-089")
        self.assertEqual((p.returncode, p.stdout), (0, "清掉 ~/.claude.json（INCIDENT）\n"))
        self.assertEqual(self.skip(self.td.name, "SA-7").stdout, "（未寫原因）\n")

    def test_not_listed_or_no_file(self):
        self.assertEqual((self.skip(self.td.name, "SA-08").returncode, self.skip(self.td.name, "SA-08").stdout), (1, ""))
        with tempfile.TemporaryDirectory() as empty:
            self.assertEqual(self.skip(empty, "SA-089").returncode, 1)

    def test_repo_skip_list_without_sa089(self):
        """SA-089.sh 已隔離 HOME（2026-12-23），不再略過；清單本身仍讀得到（SA-305 長期略過）。"""
        d = Path(__file__).resolve().parents[2] / "oh-my-moda" / "tests" / "acceptance"
        p = self.skip(str(d), "SA-089")
        self.assertEqual((p.returncode, p.stdout), (1, ""))
        self.assertEqual(self.skip(str(d), "SA-305").returncode, 0)

    def test_usage_error(self):
        p = subprocess.run([sys.executable, "-I", str(ME), "run"], capture_output=True, text=True, timeout=30, check=False)
        self.assertEqual(p.returncode, 2)
        self.assertIn("HOME-GUARD ERROR", p.stderr)


if __name__ == "__main__":
    unittest.main()

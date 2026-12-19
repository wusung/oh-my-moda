#!/usr/bin/env -S python3 -I
"""regress_home_guard.py：一律用假 HOME（tempdir），不碰真實 HOME。
涵蓋：無改動照傳 exit code；Claude Code 設定（~/.claude.json、~/.claude/settings*.json）改動 → exit 86＋patrol.log、不還原不搬移；
~/.claude.json 並行寫入不判 FAIL；~/.ommd/settings.json 改動 → FAIL＋還原、新建 → 移開；憑證檔不碰；略過清單。"""
import importlib.util
import json
import os
import subprocess
import sys
import tempfile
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

    def tearDown(self):
        self.td.cleanup()

    def run_me(self, shell, tag="SA-1"):
        env = {k: v for k, v in os.environ.items() if k != "HOME"}
        env.update(HOME=str(self.home), TMPDIR=self.td.name)
        return subprocess.run([sys.executable, "-I", str(ME), "run", "--log", str(self.log), "--tag", tag, "--", "bash", "-c", shell],
                              capture_output=True, text=True, env=env, timeout=60, check=False)

    def leftovers(self):
        return [p for p in Path(self.td.name).iterdir() if p.name.startswith("regress-home-")]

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
        p = self.run_me(f"echo hacked > {self.st}")
        self.assertEqual(p.returncode, 86)
        self.assertIn("FAIL HOME-GUARD 改動使用者 HOME 設定 ~/.claude/settings.json（內容改變；未還原，交使用者處理；中止本輪回歸）", p.stdout)
        self.assertEqual(self.st.read_text(), "hacked\n")   # 不還原
        self.assertIn("[regress] HOME-GUARD SA-1 改動使用者 HOME 設定 ~/.claude/settings.json", self.log.read_text())
        self.assert_untouched_claude()
        self.assertEqual(self.leftovers(), [])

    def test_stop_rc_overrides_child_exit(self):
        p = self.run_me(f"rm {self.st}; exit 124")
        self.assertEqual(p.returncode, 86)
        self.assertIn("~/.claude/settings.json（被刪除；未還原", p.stdout)
        self.assertFalse(self.st.exists())

    def test_claude_settings_local_created_not_moved(self):
        loc = self.home / ".claude" / "settings.local.json"
        p = self.run_me(f"echo '{{}}' > {loc}")
        self.assertEqual(p.returncode, 86)
        self.assertIn("~/.claude/settings.local.json（執行中新建；未還原", p.stdout)
        self.assertTrue(loc.exists())
        self.assertEqual(sorted(x.name for x in (self.home / ".claude").iterdir()), ["settings.json", "settings.local.json"])

    def test_ommd_settings_changed_restored(self):
        o = self.home / ".ommd" / "settings.json"
        o.write_text('{"a":1}')
        o.chmod(0o640)
        p = self.run_me(f"echo hacked > {o}; exit 3")
        self.assertEqual(p.returncode, 3)   # 只有 ommd 設定改動：沿用指令的 exit code
        self.assertIn("~/.ommd/settings.json（內容改變；已還原）", p.stdout)
        self.assertEqual(o.read_text(), '{"a":1}')
        self.assertEqual(o.stat().st_mode & 0o777, 0o640)
        p = self.run_me(f"rm {o}")
        self.assertEqual(p.returncode, 1)
        self.assertEqual(o.read_text(), '{"a":1}')

    def test_ommd_created_file_moved_aside(self):
        new = self.home / ".ommd" / "settings.json"
        p = self.run_me(f"echo '{{}}' > {new}")
        self.assertEqual(p.returncode, 1)
        self.assertIn("~/.ommd/settings.json（執行中新建；已移到 settings.json.regress-moved-", p.stdout)
        self.assertFalse(new.exists())
        self.assertEqual(len(list((self.home / ".ommd").glob("settings.json.regress-moved-*"))), 1)

    def test_claude_json_purge_detected_not_restored(self):
        purged = json.dumps({"numStartups": 2, "projects": {"/a": {"hasTrustDialogAccepted": False}}})
        p = self.run_me(f"echo '{purged}' > {self.cj}")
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
        p = self.run_me(f"rm {self.cj}")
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

    def test_repo_skip_list_has_sa089(self):
        d = Path(__file__).resolve().parents[2] / "oh-my-moda" / "tests" / "acceptance"
        p = self.skip(str(d), "SA-089")
        self.assertEqual(p.returncode, 0)
        self.assertIn("INCIDENT-claude-json-purge", p.stdout)

    def test_usage_error(self):
        p = subprocess.run([sys.executable, "-I", str(ME), "run"], capture_output=True, text=True, timeout=30, check=False)
        self.assertEqual(p.returncode, 2)
        self.assertIn("HOME-GUARD ERROR", p.stderr)


if __name__ == "__main__":
    unittest.main()

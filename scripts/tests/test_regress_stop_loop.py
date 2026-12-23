#!/usr/bin/env -S python3 -I
"""regress-acceptance.sh 真迴圈的停止路徑（PR-670 review 第 2 輪）：
① 停止後不做失敗歸因：任務已驗收 PASS、非 regressed／flaky、基準報告未列、有基準執行檔時，不以基準執行檔重跑、不開下一支；
② 對主腳本行程群組送 SIGTERM（同 regress_ctl.py terminate）時，guard 命中 Claude Code 設定的 exit 86 不遺失：照常寫報告與 triage 單。
跑真的 regress-acceptance.sh、regress_home_guard.py、regress_ctl.py（複製到暫存的假 ROOT）；lib-roles.sh／lib-release.sh／boot-sandbox.sh／
regress_pin.py／regress_line.py／moda_env.py 換成暫存目錄內的替身（不讀金鑰、不碰真 repo、真鎖檔、真 HOME）。"""
import importlib.util
import json
import os
import shutil
import subprocess
import tempfile
import time
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parents[1]
REAL = SCRIPTS / "regress-acceptance.sh"
_spec = importlib.util.spec_from_file_location("regress_ctl", SCRIPTS / "py" / "regress_ctl.py")
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)
H = "1234567ab"

LIB_ROLES = """ROOT={root}
RS=rs; RSDIR=$ROOT/$RS; HANDOFF_DIR=$ROOT/handoff; COORD=$ROOT/docs/coordination; LOG=$COORD/patrol.log
mkdir -p "$COORD"
log() {{ echo "$(date '+%F %T') [$1] ${{*:2}}" >> "$LOG"; }}
"""
LIB_RELEASE = """MAIN_STAMP=$ROOT/deployed.json
stamp_ok() {{ echo "ok {h} ommd"; }}
task_in_tag() {{ return 0; }}
"""
BOOT = 'd=$(mktemp -d "${TMPDIR:-/tmp}/sb.XXXXXX"); echo "SANDBOX $d"\n'
PIN = '''import os, shutil, sys, tempfile
a = sys.argv[1:]
if a[0] == "pin":
    if "--into" in a:
        d = os.path.join(a[a.index("--into") + 1], "base"); os.makedirs(d, exist_ok=True)
    else:
        d = tempfile.mkdtemp(prefix="pin-")
    b = os.path.join(d, "ommd"); open(b, "w").write("#!/bin/sh\\n"); os.chmod(b, 0o755)
    print(d, b, "x")
elif a[0] == "clean":
    shutil.rmtree(a[1], ignore_errors=True)
'''
# verdict 0＝已驗收 PASS；regressed／flaky 1＝不是；base 不印＝沒有基準報告（基準報告未列任何任務）
LINE = '''import sys
a = [x for x in sys.argv[1:] if not x.startswith("--root")][1:]
sys.exit(0 if a[0] in ("verdict", "base") else 1)
'''
MODA_ENV = '''import os, sys
h = os.environ.pop("MODA_ENV_CHILD_HOME", None)
if h:
    os.environ["HOME"] = h
os.execvp(sys.argv[1], sys.argv[1:])
'''


class StopLoop(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        self.t = Path(self.td.name)
        self.root, self.acc, self.home = self.t / "root", self.t / "acc", self.t / "home"
        py = self.root / "scripts" / "py"
        for d in (py, self.acc, self.home / ".claude", self.root / "handoff"):
            d.mkdir(parents=True)
        sc = self.root / "scripts"
        shutil.copy(REAL, sc / "regress-acceptance.sh")
        for n in ("regress_home_guard.py", "regress_ctl.py"):
            shutil.copy(SCRIPTS / "py" / n, py / n)
        (sc / "lib-roles.sh").write_text(LIB_ROLES.format(root=self.root))
        (sc / "lib-release.sh").write_text(LIB_RELEASE.format(h=H))
        (sc / "boot-sandbox.sh").write_text(BOOT)
        (py / "regress_pin.py").write_text(PIN)
        (py / "regress_line.py").write_text(LINE)
        (py / "moda_env.py").write_text(MODA_ENV)
        (self.root / "deployed.json").write_text(json.dumps({"hash": H, "semver": "0.9.0-rc.8"}))
        (self.home / ".claude" / "settings.json").write_text("{}")
        self.env = dict(os.environ, HOME=str(self.home), TMPDIR=str(self.t), REGRESS_DIR=str(self.acc),
                        REGRESS_BASEBIN=str(self.t / "basebin"), REGRESS_GUARD_GRACE="5",
                        GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1",
                        GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@e", GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@e")
        for k in ("MODA_ENV_CHILD_HOME", "REGRESS_STAMP", "REGRESS_DRY", "REGRESS_TIMEOUT"):
            self.env.pop(k, None)
        subprocess.run(["git", "init", "-q", "-b", "main", str(self.root)], env=self.env, check=True)
        self.p = None

    def tearDown(self):
        if self.p and self.p.poll() is None:
            self.p.kill()
            self.p.wait()
        self.td.cleanup()

    def script(self, name, body):
        (self.acc / name).write_text(body)

    def start_and_stop(self):
        """主腳本自成行程群組（同 pump 以 setsid 啟動）；A 開始跑（寫 A.started）後以 regress_ctl.terminate 對整個群組送 SIGTERM。"""
        out = open(self.t / "main.out", "w")
        self.p = subprocess.Popen(["bash", str(self.root / "scripts" / "regress-acceptance.sh"), "--force"],
                                  start_new_session=True, env=self.env, stdout=out, stderr=subprocess.STDOUT, cwd=self.t)
        out.close()
        for _ in range(200):
            if (self.t / "A.started").is_file():
                break
            time.sleep(0.05)
        self.assertTrue((self.t / "A.started").is_file(), (self.t / "main.out").read_text())
        time.sleep(0.2)
        self.assertTrue(C.terminate(self.p.pid))
        try:
            rc = self.p.wait(timeout=30)
        except subprocess.TimeoutExpired:
            rc = None
        return rc, (self.t / "main.out").read_text()

    def test_stop_skips_failure_attribution_and_base_rerun(self):
        # 受測執行檔：sleep 等停止；基準執行檔（…/base/ommd）：記錄後 FAIL
        self.script("A.sh", f'case "$2" in */base/*) echo base > {self.t}/A.base; echo "FAIL 1 base"; exit 1 ;; esac\n'
                            f'touch {self.t}/A.started; sleep 60 & wait\n')
        self.script("B.sh", f"echo ran > {self.t}/B.ran; echo 'PASS 1 ok'\n")
        rc, out = self.start_and_stop()
        self.assertEqual(rc, 0, out)
        self.assertFalse((self.t / "A.base").exists(), "停止後仍以基準執行檔重跑 A（base_fails）")
        self.assertFalse((self.t / "B.ran").exists(), "停止後不應開下一支")
        self.assertEqual(out.strip().splitlines()[-1], f"REGRESS SKIP {H} 已停止（SIGTERM）")
        self.assertFalse((self.root / "rs" / "docs" / "bootstrap" / f"regress-{H}.md").exists())
        self.assertFalse((self.root / "handoff" / f"REGRESS-{H}-triage.md").exists())

    def test_group_sigterm_keeps_claude_settings_hit_86(self):
        # A 以真 HOME 執行（.regress-realhome；「真」HOME＝測試自建目錄）：改 ~/.claude/settings.json 後 sleep 等停止
        self.script("A.sh", f'echo x >> "$HOME/.claude/settings.json"; touch {self.t}/A.started; sleep 60 & wait\n')
        self.script("B.sh", f"echo ran > {self.t}/B.ran; echo 'PASS 1 ok'\n")
        (self.acc / ".regress-realhome").write_text("A 測試：真 HOME 執行\n")
        rc, out = self.start_and_stop()
        self.assertEqual(rc, 0, out)
        self.assertEqual(out.strip().splitlines()[-1], f"REGRESS FAIL {H} 1 HOME-GUARD 中止於 A", out)
        rep = self.root / "rs" / "docs" / "bootstrap" / f"regress-{H}.md"
        self.assertTrue(rep.is_file(), "停止時 HOME-GUARD 命中仍須寫報告")
        txt = rep.read_text()
        self.assertIn("### A（FAIL，exit 86）", txt)
        self.assertIn("STOP HOME-GUARD 收到 SIGTERM，已停止指令並完成比對", txt)
        self.assertIn("HOME-GUARD 中止於 A，其餘腳本未跑", txt)
        tri = self.root / "handoff" / f"REGRESS-{H}-triage.md"
        self.assertTrue(tri.is_file(), "停止時 HOME-GUARD 命中仍須寫 triage 單")
        self.assertIn("新出現失敗", tri.read_text())
        self.assertFalse((self.t / "B.ran").exists())
        self.assertEqual((self.home / ".claude" / "settings.json").read_text(), "{}x\n")   # Claude Code 設定只偵測不還原


if __name__ == "__main__":
    unittest.main()

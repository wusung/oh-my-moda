"""scripts/py/mem_gate.py＋呼叫端（swe-fix-start.sh、pump.sh 規則 6b）；release.sh 出版鎖不阻塞（回歸）。

2026-12-20 事件：主機 OOM→kwin 被殺→闔蓋休眠 1h50m；當時懷疑出版鎖阻塞推進器，本檔同時鎖住「出版鎖被持有時，
推進器呼叫的 release.sh 各入口立即返回」這個既有行為（回歸測試），以及新增的記憶體閘門。
"""
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
MG = REPO / "scripts" / "py" / "mem_gate.py"


def meminfo(mb):
    return f"MemTotal:       32000000 kB\nMemFree:          100000 kB\nMemAvailable:   {mb * 1024} kB\n"


def script_line(name, needle):
    lines = [ln for ln in (REPO / "scripts" / name).read_text(encoding="utf-8").splitlines() if needle in ln]
    assert len(lines) == 1, (name, needle, lines)
    return lines[0]


class MemGate(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory(prefix="mem-gate-test.")
        self.root = Path(self.td.name)
        self.coord = self.root / "docs" / "coordination"
        (self.coord / ".pump").mkdir(parents=True)
        self.mi = self.root / "meminfo"
        self.setmem(16000)
        # 呼叫端以 $(dirname "$0")/py/mem_gate.py 找閘門：暫存 scripts/ 放同一支
        (self.root / "scripts" / "py").mkdir(parents=True)
        shutil.copy(MG, self.root / "scripts" / "py" / "mem_gate.py")

    def tearDown(self):
        self.td.cleanup()

    def setmem(self, mb):
        self.mi.write_text(meminfo(mb), encoding="utf-8")

    def env(self, **kw):
        e = {k: v for k, v in os.environ.items() if not k.startswith("MEM_GATE_")}
        e["MEM_GATE_MEMINFO"] = str(self.mi)
        e["TMP_WARN_PCT"] = "0"   # /tmp 警告預設關（不受測試機實際 /tmp 用量影響）；test_tmp_warn 另開
        e.update(kw)
        return e

    def gate(self, *a, **kw):
        r = subprocess.run([sys.executable, "-I", str(MG), *a], capture_output=True, text=True, env=self.env(**kw), timeout=30)
        return r.returncode, r.stdout.strip()

    def patrol(self):
        p = self.coord / "patrol.log"
        return p.read_text(encoding="utf-8").splitlines() if p.exists() else []

    def sh(self, body, **kw):
        """在暫存 scripts/ 下執行一段 bash（$0＝暫存 scripts/x.sh），回傳 (rc, 最後一行, 秒數)。"""
        f = self.root / "scripts" / "x.sh"
        f.write_text(f'ROOT={self.root}; COORD={self.coord}\n{body}\n', encoding="utf-8")
        t = time.monotonic()
        r = subprocess.run(["bash", str(f)], capture_output=True, text=True, env=self.env(**kw), timeout=30)
        return r.returncode, (r.stdout.strip().splitlines() or [""])[-1], time.monotonic() - t

    # ── mem_gate.py ──
    def test_ok_low_disabled(self):
        self.assertEqual(self.gate("check", "release"), (0, "MEM OK avail=16000MB"))
        self.setmem(1200)
        self.assertEqual(self.gate("check", "release"), (1, "MEM LOW avail=1200MB < 4096MB，暫緩 release"))
        self.assertEqual(self.gate("check", "release", MEM_GATE_MIN_MB="1000")[0], 0, "門檻可調")
        self.assertEqual(self.gate("check", "release", MEM_GATE_MIN_MB="0")[0], 0, "0＝停用")
        self.assertEqual(self.patrol(), [], "沒有 --root 不寫 patrol.log")

    def test_unreadable_meminfo_passes(self):
        self.assertEqual(self.gate("check", "x", MEM_GATE_MEMINFO=str(self.root / "nope")), (0, "MEM OK avail=?MB"))

    def test_tmp_warn_stderr_only(self):
        """/tmp 用量 ≥ TMP_WARN_PCT：stderr 加 WARN 行＋patrol.log [mem]；stdout 與 exit code 不變（2026-12-23 TMP-tmpfs-memory）。"""
        def run(pct, mb=16000):
            self.setmem(mb)
            r = subprocess.run([sys.executable, "-I", str(MG), "--root", str(self.root), "check", "swe-fix"], capture_output=True, text=True,
                               env=self.env(TMP_WARN_PCT=pct, MEM_GATE_TMP=str(self.root)), timeout=30)
            return r.returncode, r.stdout, r.stderr
        rc, out, err = run("1")   # 暫存目錄所在檔案系統用量必 ≥ 1%
        self.assertEqual((rc, out), (0, "MEM OK avail=16000MB\n"), "stdout 契約不變")
        self.assertRegex(err, rf"^WARN {re.escape(str(self.root))} \d+% ≥ 1%（tmpfs 占記憶體")
        self.assertEqual(len([x for x in self.patrol() if "[mem] WARN" in x]), 1)
        rc, out, err = run("1", mb=100)
        self.assertEqual((rc, out.strip()), (1, "MEM LOW avail=100MB < 4096MB，暫緩 swe-fix"), "判定不受警告影響")
        self.assertIn("WARN", err)
        self.assertEqual(run("101")[2], "", "低於門檻不警告")
        self.assertEqual(run("0")[2], "", "0＝停用")

    def test_bad_usage(self):
        self.assertEqual(self.gate("check")[0], 2)
        self.assertEqual(self.gate("check", "../evil")[0], 2, "tag 進檔名，限英數")

    def test_log_throttled_per_tag(self):
        self.setmem(500)
        for _ in range(3):
            self.assertEqual(self.gate("--root", str(self.root), "check", "regress")[0], 1)
        self.gate("--root", str(self.root), "check", "swe-fix")
        lines = self.patrol()
        self.assertEqual(len(lines), 2, lines)
        self.assertRegex(lines[0], r"^\d{4}-\d\d-\d\d \d\d:\d\d:\d\d \[mem\] MEM LOW avail=500MB < 4096MB，暫緩 regress$")
        self.assertIn("暫緩 swe-fix", lines[1])
        old = time.time() - 3600
        os.utime(self.coord / ".pump" / "mem-low-regress", (old, old))
        self.gate("--root", str(self.root), "check", "regress")
        self.assertEqual(len(self.patrol()), 3, "過了 MEM_GATE_LOG_EVERY 再記一行")

    # ── release.sh：出版鎖被持有 → 立即返回（2026-12-20 懷疑的阻塞點；推進器規則 1 也是 flock -n）──
    def test_release_lock_held_returns_promptly(self):
        lock = script_line("release.sh", 'flock -n 9 || { echo "RELEASE SKIP 已有出版在跑"')
        promote = script_line("release.sh", 'flock -n 9 || { echo "PROMOTE SKIP 出版進行中"')
        pump = script_line("pump.sh", 'if flock -n "$COORD/.release.lock" true; then')
        holder = subprocess.Popen(["flock", str(self.coord / ".release.lock"), "sleep", "30"])
        self.addCleanup(holder.wait)
        self.addCleanup(holder.kill)
        deadline = time.time() + 10
        while subprocess.run(["flock", "-n", str(self.coord / ".release.lock"), "true"]).returncode == 0:
            self.assertLess(time.time(), deadline, "持鎖程序未取得鎖")
            time.sleep(0.05)
        rc, last, sec = self.sh(f'DRY=""\n{lock}\necho RELEASE-BODY')
        self.assertEqual((rc, last), (0, "RELEASE SKIP 已有出版在跑"))
        self.assertLess(sec, 5)
        rc, last, sec = self.sh(f'{promote.strip()}\necho PROMOTE-BODY')
        self.assertEqual((rc, last), (0, "PROMOTE SKIP 出版進行中"))
        self.assertLess(sec, 5)
        rc, last, sec = self.sh(pump[:pump.index("; then") + 6] + ' echo RULE1; else echo RULE1-SKIP; fi')
        self.assertEqual(last, "RULE1-SKIP")
        self.assertLess(sec, 5)

    def test_swe_fix_mem_low_is_queued(self):
        gate = script_line("swe-fix-start.sh", "mem_gate.py")
        self.setmem(300)
        rc, last, _ = self.sh(f'{gate}\necho SWE-FIX STARTED')
        self.assertEqual((rc, last), (0, "SWE-FIX SKIP MEM LOW avail=300MB < 4096MB，暫緩 swe-fix，排隊"))
        self.assertIn("排隊", last, "推進器規則 10：含「排隊」＝下一輪重試，不推 lead")
        self.setmem(9000)
        self.assertEqual(self.sh(f'{gate}\necho SWE-FIX STARTED')[1], "SWE-FIX STARTED")

    def test_pump_regress_gate_before_try_stamp(self):
        src = (REPO / "scripts" / "pump.sh").read_text(encoding="utf-8")
        m = re.search(r'flock -n "\$COORD/\.regress\.lock" true(.*?); then[^\n]*\n(.*?)\n', src, re.S)
        self.assertIsNotNone(m)
        self.assertIn("mem_gate.py", m.group(1), "閘門在 if 條件內")
        self.assertIn("check regress", m.group(1))
        self.assertIn(".regress-try-", m.group(2), "不足時不寫 .regress-try 戳記（否則 1 小時內不重試）")


if __name__ == "__main__":
    unittest.main()

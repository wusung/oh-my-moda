"""scripts/py/rc_consent.py 的 rc 啟動同意閘門測試（reference/release.md：新 rc 啟動須有書面同意）。

四個必測情況（暫存 handoff 目錄）：(a) 無檔 (b) 首行錯 (c) 版號不符 (d) 正確 → 放行。
另測：不可讀、WOULD-RUN 行解析、多 rc；pump.sh／batch-done.sh／pr_merge.py 三個啟動點的靜態檢查（只在同意通過時啟動，否則只留 --dry-check）；
已打 tag 的 rc.2 不經閘門（閘門只看 WOULD-RUN 行，且三處都不殺進行中的出版）。
執行：python3 -I -m unittest discover -s scripts/tests -p test_rc_consent.py
"""
import shutil
import subprocess
import sys
import tempfile
import os
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.append(str(REPO / "scripts" / "py"))   # 不放在 sys.path 最前（test_pr_policy 禁止）
import rc_consent  # noqa: E402

RC = "0.11.0-rc.3"
CLI = REPO / "scripts" / "py" / "rc_consent.py"


def run_cli(*args, handoff):
    return subprocess.run([sys.executable, "-I", str(CLI), "check", *args, "--handoff", str(handoff)],
                          capture_output=True, text=True, timeout=60)


class RcConsentCases(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix="rc-consent-test-"))
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)

    def write(self, text, ver=RC):
        (self.tmp / f"RC-consent-{ver}.md").write_text(text, encoding="utf-8")

    def test_a_no_file_denied(self):
        ok, why = rc_consent.judge(RC, self.tmp)
        self.assertFalse(ok)
        self.assertIn("無同意檔", why)
        r = run_cli("v" + RC, handoff=self.tmp)
        self.assertEqual(r.returncode, 3)
        self.assertTrue(r.stdout.startswith("RC CONSENT NONE"), r.stdout)

    def test_b_first_line_wrong_denied(self):
        bad = {
            "空白在行首": f" RC CONSENT {RC}\n",
            "大小寫不同": f"rc consent {RC}\n",
            "首行是說明": f"同意人：PM\nRC CONSENT {RC}\n",   # 第一個非空行不符
            "BOM 前綴": "\ufeff" + f"RC CONSENT {RC}\n",
            "只有版號": f"{RC}\n",
        }
        for name, text in bad.items():
            with self.subTest(name):
                self.write(text)
                ok, _ = rc_consent.judge(RC, self.tmp)
                self.assertFalse(ok)
                self.assertEqual(run_cli(RC, handoff=self.tmp).returncode, 3)

    def test_c_version_mismatch_denied(self):
        self.write(f"RC CONSENT 0.11.0-rc.2\n理由：...\n")   # 檔名是 rc.3，內容寫 rc.2
        ok, why = rc_consent.judge(RC, self.tmp)
        self.assertFalse(ok)
        self.assertIn("版號不符", why)
        self.assertEqual(run_cli(RC, handoff=self.tmp).returncode, 3)

    def test_d_correct_allowed(self):
        self.write("\n\n  \nRC CONSENT 0.11.0-rc.3  \n同意人：PM（lead 代）\n理由：v0.11.0 修正 rc.3\n")   # 前置空行、行尾空白容許
        ok, _ = rc_consent.judge(RC, self.tmp)
        self.assertTrue(ok)
        r = run_cli("v" + RC, handoff=self.tmp)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(r.stdout.strip(), f"RC CONSENT OK {RC}")

    def test_unreadable_is_denied(self):
        (self.tmp / f"RC-consent-{RC}.md").mkdir()   # 目錄代替檔案：不可讀
        ok, why = rc_consent.judge(RC, self.tmp)
        self.assertFalse(ok)
        self.assertIn("不可讀", why)
        (self.tmp / f"RC-consent-{RC}.md").rmdir()
        (self.tmp / f"RC-consent-{RC}.md").write_bytes(b"\xff\xfe\x00bad")   # 非 UTF-8 內容
        ok, why = rc_consent.judge(RC, self.tmp)
        self.assertFalse(ok)
        self.assertIn("不可讀", why)

    def test_run_line_all_rcs_must_have_consent(self):
        self.write(f"RC CONSENT {RC}\n")
        self.assertIsNone(rc_consent.rcs_from_run_line("RELEASE PASS v0.11.0-rc.2 main abc"))   # 非 WOULD-RUN 不解析
        self.assertIsNone(rc_consent.rcs_from_run_line("RELEASE WOULD-RUN foo main abc"))
        self.assertEqual(rc_consent.rcs_from_run_line(f"RELEASE WOULD-RUN v{RC} main abc1234"), [RC])
        ok, _ = rc_consent.gate_run_line(f"RELEASE WOULD-RUN v{RC} 0.11.0-rc.4 main abc", self.tmp)
        self.assertFalse(ok)   # rc.4 無同意 → 整行不放行
        ok, _ = rc_consent.gate_run_line(f"RELEASE WOULD-RUN v{RC} main abc", self.tmp)
        self.assertTrue(ok)


class NoLaunchSite(unittest.TestCase):
    """版本控管停用（2026-12-25）：原三個啟動點不再呼叫 release.sh；release.sh 本身直接 SKIP。"""

    def test_no_script_launches_release(self):
        for rel in ("scripts/pump.sh", "scripts/batch-done.sh", "scripts/py/pr_merge.py"):
            text = (REPO / rel).read_text(encoding="utf-8")
            code = "\n".join(l for l in text.splitlines() if not l.lstrip().startswith("#"))
            self.assertNotRegex(code, r"""(bash[^\n#]*[/\"]release\.sh|"release\.sh")""", rel)
            self.assertNotIn("install_release", code, rel)

    def test_release_sh_is_disabled(self):
        env = {k: v for k, v in os.environ.items() if k != "OMMD_RELEASE_ENABLE_TEST"}
        for mode in ((), ("--promote",), ("--dry-check",)):
            r = subprocess.run(["bash", str(REPO / "scripts/release.sh"), *mode], capture_output=True, text=True, env=env, timeout=60)
            self.assertEqual(r.returncode, 0, r.stderr)
            self.assertTrue(r.stdout.strip().startswith("RELEASE SKIP 版本控管已停用"), r.stdout)



if __name__ == "__main__":
    unittest.main()

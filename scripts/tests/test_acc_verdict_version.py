"""推進器 acc_verdict 判定版本閘（acc_stale.pump_verdict／verdict_applies；D-125-pump-verdict 2026-12-25）。

PASS 只有在判定段對應目前部署時有效：新格式「判定版本：」行須等於部署 semver（rc）或同版本線（vX.Y.Z）；
舊格式（沒有該行）須段標題列的部署 hash 與 deployed.json hash 相符；其餘 → 未判定（None）。FAIL 與 WITHDRAWN 行為不變。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_acc_verdict_version.py'
"""
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import acc_stale  # noqa: E402

CUR = {"hash": "97f7a6dd2aa1", "semver": "0.11.0-rc.2"}   # 目前部署（deployed.json）

# D-125 的情境：唯一判定是 v0.10.0-rc.3（部署 210630c58）的 PASS，目前部署是 v0.11.0-rc.2。
D125_RC3_ONLY = """# 驗收實測 D-125
## 重驗（v0.10.0-rc.3，部署 210630c58）
QA 實測：PASS（待 PM 判定）
## PM 判定（2026-12-23，v0.10.0-rc.3，部署 210630c58）
- v0.11.0 須另行驗收。
ACCEPTANCE PASS
"""

# 同版本（舊格式）：判定段標題列的部署 hash 與目前部署相符。
OLD_SAME = """# 驗收
## 重驗（v0.11.0-rc.2，部署 97f7a6dd2）
QA 實測：PASS（待 PM 判定）
## PM 判定（2026-12-24 23:0x，v0.11.0-rc.2 97f7a6dd2，rel-pm）
ACCEPTANCE PASS
"""


def new(value, verdict="ACCEPTANCE PASS", heading="## PM 判定（2026-12-25）"):
    """新格式判定段；value＝判定版本行的值（None＝沒有該行）。"""
    line = "" if value is None else f"**判定版本：** {value}\n"
    return f"# 驗收\n## 重驗（2026-12-25）\nQA 實測：PASS（待 PM 判定）\n{heading}\n{line}- 判定說明\n{verdict}\n"


class PumpVerdictVersion(unittest.TestCase):
    def test_d125_rc3_pass_not_pushed_for_newer_deploy(self):
        self.assertEqual(acc_stale.verdict(D125_RC3_ONLY), "PASS", "文字層判定不變")
        self.assertIsNone(acc_stale.pump_verdict(D125_RC3_ONLY, CUR), "PASS 屬 rc.3，目前部署 rc.2 → 未判定")

    def test_old_format_same_hash_still_pass(self):
        self.assertEqual(acc_stale.pump_verdict(OLD_SAME, CUR), "PASS")

    def test_old_format_hash_mismatch_not_judged(self):
        self.assertIsNone(acc_stale.pump_verdict(OLD_SAME, {"hash": "210630c58", "semver": "0.10.0-rc.3"}))

    def test_old_format_without_heading_hash_not_judged(self):
        t = "## PM 判定（2026-12-25）\nACCEPTANCE PASS\n"
        self.assertIsNone(acc_stale.pump_verdict(t, CUR))

    def test_same_version_pass_pushed(self):
        for v in ("0.11.0-rc.2", "v0.11.0-rc.2", "`v0.11.0-rc.2`", "**0.11.0-rc.2**"):
            with self.subTest(v=v):
                self.assertEqual(acc_stale.pump_verdict(new(v), CUR), "PASS")

    def test_other_rc_pass_not_pushed(self):
        for v in ("v0.10.0-rc.3", "0.11.0-rc.1", "v0.11.0-rc.20"):
            with self.subTest(v=v):
                self.assertIsNone(acc_stale.pump_verdict(new(v), CUR))

    def test_version_line_contains_deploy(self):
        self.assertEqual(acc_stale.pump_verdict(new("v0.11.0"), CUR), "PASS", "版本線 0.11.0 含 0.11.0-rc.2")
        self.assertEqual(acc_stale.pump_verdict(new("0.11.0"), {"hash": "abc1234", "semver": "0.11.0"}), "PASS")
        self.assertIsNone(acc_stale.pump_verdict(new("v0.10.0"), CUR))
        self.assertIsNone(acc_stale.pump_verdict(new("v0.12.0"), CUR))

    def test_unparsable_version_line_not_judged(self):
        for v in ("", "rc2", "v0.11", "v0.11.0-rc", "v0.11.0-rc.2（後補）", "最新", "v0.11.0-rc.2 97f7a6dd2x"):
            with self.subTest(v=v):
                self.assertIsNone(acc_stale.pump_verdict(new(v), CUR), repr(v))

    def test_missing_deploy_info_not_judged(self):
        self.assertIsNone(acc_stale.pump_verdict(new("v0.11.0-rc.2"), {"hash": "97f7a6dd2", "semver": ""}))
        self.assertIsNone(acc_stale.pump_verdict(new("v0.11.0-rc.2"), {}))
        self.assertIsNone(acc_stale.pump_verdict(OLD_SAME, {"semver": "0.11.0-rc.2"}))
        self.assertIsNone(acc_stale.pump_verdict(OLD_SAME, {}))

    def test_no_verdict_or_withdrawn_unchanged(self):
        self.assertIsNone(acc_stale.pump_verdict("# x\nQA 實測：PASS\n", CUR))
        self.assertIsNone(acc_stale.pump_verdict(new("v0.11.0-rc.2", verdict="ACCEPTANCE WITHDRAWN"), CUR))

    def test_fail_not_gated(self):
        """本閘只改 PASS；FAIL 行為不變（另案處理）。"""
        self.assertEqual(acc_stale.pump_verdict(new("v0.10.0-rc.3", verdict="ACCEPTANCE FAIL"), CUR), "FAIL")

    def test_version_line_in_verdict_section_only(self):
        """判定版本行在較早的段（重驗段）不算；只看含最後判定行的段。"""
        t = "## PM 判定（x）\n判定版本： v0.11.0-rc.2\nACCEPTANCE PASS\n## 重驗（y）\nQA 實測：PASS（待 PM 判定）\n## PM 判定（z）\nACCEPTANCE PASS\n"
        self.assertIsNone(acc_stale.pump_verdict(t, CUR))

    def test_last_version_line_wins(self):
        t = new("v0.10.0-rc.3") + "判定版本： v0.11.0-rc.2\n"
        self.assertEqual(acc_stale.pump_verdict(t, CUR), "PASS")


class PumpVerdictCli(unittest.TestCase):
    def run_cli(self, text, stamp_json):
        with tempfile.TemporaryDirectory() as d:
            stamp = pathlib.Path(d) / "deployed.json"
            stamp.write_text(stamp_json, encoding="utf-8")
            p = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "acc_stale.py"), "verdict", "--stamp", str(stamp)],
                               input=text, capture_output=True, text=True, check=False)
        return p.returncode, p.stdout.strip()

    def test_cli_d125_not_printed(self):
        self.assertEqual(self.run_cli(D125_RC3_ONLY, '{"hash":"97f7a6dd2aa1","semver":"0.11.0-rc.2"}'), (0, ""))

    def test_cli_same_version_printed(self):
        self.assertEqual(self.run_cli(new("v0.11.0-rc.2"), '{"hash":"97f7a6dd2aa1","semver":"0.11.0-rc.2"}'), (0, "PASS"))

    def test_cli_missing_stamp_not_printed(self):
        self.assertEqual(self.run_cli(new("v0.11.0-rc.2"), "{}"), (0, ""))


if __name__ == "__main__":
    unittest.main()

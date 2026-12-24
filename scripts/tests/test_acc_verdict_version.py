"""推進器 acc_verdict 判定版本閘（acc_stale.pump_verdict／verdict_applies；D-125-pump-verdict 2026-12-25）。

PASS 只有在判定段對應目前部署時有效：新格式「判定版本：」行須等於部署 semver（rc）或同版本線（vX.Y.Z）；
舊格式（沒有該行）須段標題列的部署 hash 與 deployed.json hash 相符；其餘 → 未判定（None）。FAIL 與 WITHDRAWN 行為不變。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_acc_verdict_version.py'
"""
import json
import re
import os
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

    def test_version_line_only_matches_exact_final(self):
        """PR-805 review：vX.Y.Z 只對應正式版（部署 semver 恰為 X.Y.Z），不得套用到 rc。"""
        self.assertIsNone(acc_stale.pump_verdict(new("v0.11.0"), CUR), "部署為 0.11.0-rc.2，版本線 0.11.0 不採用")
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


class PumpVerdictSlots(unittest.TestCase):
    """並行槽（lines/v*/deployed.json）與主執行檔並列判定（D-125 槽規則 2026-12-25）。槽驗證同 deploy_slots.slots。"""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = pathlib.Path(self.tmp.name)
        self.root, self.state = t / "repo", t / "state"
        self.lines = self.state / "lines"
        self.root.mkdir()
        self.git("init", "-q", "-b", "main")
        self.a = self.commit("a")
        i = 0   # 標題 hash 需含 a-f（HEX_RE）：隨機前 9 碼可能全為數字 → 在打 tag 前換 commit 直到合格（PR-805 review）
        while not re.search(r"[a-f]", self.a[:9]):
            i += 1
            self.a = self.commit(f"a-{i}")
        self.git("tag", "v0.11.0-rc.1")
        self.b = self.commit("b")
        self.git("tag", "v0.11.0-rc.2")
        self.state.mkdir()
        self.main_stamp = self.state / "deployed.json"
        self.main_stamp.write_text(json.dumps({"hash": self.b[:9], "semver": "0.11.0-rc.2"}), encoding="utf-8")

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *a):
        e = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t", "GIT_COMMITTER_NAME": "t",
             "GIT_COMMITTER_EMAIL": "t@t"}
        return subprocess.run(["git", "-C", str(self.root), *a], check=True, capture_output=True, text=True,
                              env=e).stdout.strip()

    def commit(self, msg):
        (self.root / "f.txt").write_text(msg, encoding="utf-8")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", msg)
        return self.git("rev-parse", "HEAD")

    def slot(self, sv, h, raw=None):
        d = self.lines / f"v{sv.split('-')[0]}"
        d.mkdir(parents=True, exist_ok=True)
        (d / "deployed.json").write_text(raw if raw is not None else
                                         json.dumps({"hash": h, "semver": sv, "bin": "ommd"}), encoding="utf-8")

    def judged(self, text):
        deps = [acc_stale.read_stamp(str(self.main_stamp))] + acc_stale.slot_deps(str(self.root), self.lines)
        return acc_stale.pump_verdict(text, deps)

    def cli(self, text):
        p = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "acc_stale.py"), "verdict",
                            "--stamp", str(self.main_stamp), "--root", str(self.root)],
                           input=text, capture_output=True, text=True, check=False)
        return p.returncode, p.stdout.strip()

    def test_a_slot_semver_match_judged(self):
        self.slot("0.11.0-rc.1", self.a)
        self.assertEqual(self.judged(new("v0.11.0-rc.1")), "PASS")
        self.assertEqual(self.judged(new("0.11.0-rc.1")), "PASS")
        self.assertEqual(self.cli(new("v0.11.0-rc.1")), (0, "PASS"))

    def test_a2_slot_version_line_match_judged(self):
        self.slot("0.11.0-rc.1", self.a)   # 並行槽只允許 rc 形式（deploy_slots 驗證）→ 版本線 v0.11.0 不相符
        self.assertIsNone(self.judged(new("v0.11.0")), "槽為 rc.1 不採用版本線 v0.11.0")
        self.assertEqual(self.judged(new("v0.11.0-rc.1")), "PASS", "槽 rc.1 以 rc 形式相符")

    def test_b_slot_no_match_not_judged(self):
        self.slot("0.11.0-rc.1", self.a)
        self.assertIsNone(self.judged(new("v0.11.0-rc.9")))
        self.assertIsNone(self.judged(new("v0.10.0-rc.1")))
        self.assertEqual(self.cli(new("v0.11.0-rc.9")), (0, ""))

    def test_c_unreadable_slot_stamp_never_matches(self):
        for raw in ("{not json", "", "[]", "null", "42"):   # 非物件 JSON（PR-805 review：原本 AttributeError 使 verdict 無輸出）
            with self.subTest(raw=raw):
                self.slot("0.11.0-rc.1", self.a, raw=raw)
                self.assertIsNone(self.judged(new("v0.11.0-rc.1")))
                self.assertEqual(acc_stale.slot_deps(str(self.root), self.lines), [])
        # 紀錄可讀但 tag 與 hash 不符（tag v0.11.0-rc.1 指向 a、紀錄 hash 指向 b）→ 驗證不過，不算相符
        self.slot("0.11.0-rc.1", self.b)
        self.assertIsNone(self.judged(new("v0.11.0-rc.1")))

    def test_c2_slot_hash_match_without_stamp_fail_closed(self):
        """紀錄缺 semver、或 bin 不合法 → 略過。"""
        d = self.lines / "v0.11.0"
        d.mkdir(parents=True)
        (d / "deployed.json").write_text(json.dumps({"hash": self.a, "semver": "0.11.0-rc.1", "bin": "../x"}), encoding="utf-8")
        self.assertIsNone(self.judged(new("v0.11.0-rc.1")))

    def test_nonobject_slot_does_not_hide_valid_slot(self):
        """PR-805 review：一個槽內容為 [] 不得使其他有效槽（rc.2）的 PASS 變成未判定。"""
        self.slot("0.11.0-rc.2", self.b)               # lines/v0.11.0/
        d = self.lines / "v0.10.0"                     # 另一個槽目錄（每個 X.Y.Z 一個目錄）：內容為非物件 JSON
        d.mkdir(parents=True, exist_ok=True)
        (d / "deployed.json").write_text("[]", encoding="utf-8")
        deps = acc_stale.slot_deps(str(self.root), self.lines)
        self.assertTrue(any(d["semver"] == "0.11.0-rc.2" for d in deps), deps)

    def test_e_slot_old_format_heading_hash(self):
        self.slot("0.11.0-rc.1", self.a)
        old = f"# 驗收\n## PM 判定（2026-12-25，v0.11.0-rc.1 {self.a[:9]}，rel-pm）\nACCEPTANCE PASS\n"
        self.assertEqual(self.judged(old), "PASS")
        self.assertIsNone(self.judged(old.replace(self.a[:9], "ffffff1")), "標題 hash 與主與槽都不符 → 未判定")

    def test_main_only_unchanged_without_slot(self):
        self.assertEqual(self.judged(new("v0.11.0-rc.2")), "PASS")
        self.assertIsNone(self.judged(new("v0.11.0-rc.1")))

    def test_d_template_has_verdict_version_line_in_step4(self):
        text = (SCRIPTS.parent / "handoff" / "ACCEPT-procedure-pm.md").read_text(encoding="utf-8")
        step4 = text[text.index("4. 用 Bash heredoc"):text.index("5. Read backlog")]
        self.assertIn("**判定版本：**", step4)
        self.assertLess(step4.index("**判定版本：**"), step4.index("ACCEPTANCE PASS|FAIL"))


if __name__ == "__main__":
    unittest.main()

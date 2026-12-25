#!/usr/bin/env -S python3 -I
"""regress_line.py（同一版號線的基準、驗收判定、不穩定）：暫存 git repo，不碰真 repo。"""
import importlib.util
import io
import json
import os
import subprocess
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

PY = Path(__file__).resolve().parents[1] / "py"
spec = importlib.util.spec_from_file_location("regress_line", PY / "regress_line.py")
L = importlib.util.module_from_spec(spec)
spec.loader.exec_module(L)
BOOT = "oh-my-moda/docs/bootstrap"
ACC = "oh-my-moda/docs/acceptance"
ENV = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@x", "GIT_COMMITTER_NAME": "t",
       "GIT_COMMITTER_EMAIL": "t@x", "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1"}


class Repo(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        envp = mock.patch.dict(os.environ, ENV)
        envp.start()
        self.addCleanup(envp.stop)
        self.r = Path(self.td.name)
        self.g("init", "-q", "-b", "main")
        self.n = 0
        self.commit("README", "x\n")

    def tearDown(self):
        self.td.cleanup()

    def g(self, *a):
        return subprocess.run(["git", "-C", str(self.r), *a], check=True, capture_output=True, text=True).stdout.strip()

    def commit(self, rel, text):
        self.n += 1
        p = self.r / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")
        self.g("add", rel)
        d = f"2026-12-{self.n:02d}T00:00:00+0800"   # 依序遞增的時間：報告新舊不靠同一秒的 tie
        subprocess.run(["git", "-C", str(self.r), "commit", "-q", "-m", rel], check=True,
                       env={**ENV, "GIT_AUTHOR_DATE": d, "GIT_COMMITTER_DATE": d})
        return self.g("rev-parse", "HEAD")

    def report(self, h, semver, rows, script="aaaaaaa1"):
        body = [f"# 驗收回歸 {h}（/x/lines/v9.9.9/bin/ommd oh-my-moda-cli {semver}（固定副本 sha256 abc）；2026-12-23 00:00:00；沙盒 /s）",
                "", "| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |", "|---|---|---|---|---|---|---|"]
        body += [f"| {t} | {r} | 1 | 0 | 0 | 1s | {script} |" for t, r in rows.items()]
        return self.commit(f"{BOOT}/regress-{h}.md", "\n".join(body) + "\n\nREGRESS PASS\n")

    def run_main(self, *a):
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = L.main(["--root", str(self.r), *a])
        return rc, buf.getvalue().strip()


class Base(Repo):
    def setUp(self):
        super().setUp()
        self.report("aaaaaaa01", "0.8.0-rc.18", {"T-1": "FAIL"})
        self.report("bbbbbbb02", "0.9.0-rc.8", {"T-1": "PASS"})
        self.report("ccccccc03", "0.8.0-rc.20", {"T-1": "FAIL"})

    def test_same_line_older_preferred_over_newer_other_line(self):
        rc, out = self.run_main("base", "--exclude", "ccccccc03", "--semver", "0.8.0-rc.20")
        self.assertEqual((rc, out), (0, f"{BOOT}/regress-aaaaaaa01.md"))

    def test_other_line_and_lower_line_fallback(self):
        self.assertEqual(self.run_main("base", "--exclude", "ddd", "--semver", "0.9.0-rc.9")[1], f"{BOOT}/regress-bbbbbbb02.md")
        # 新線沒有報告 → 低於本線的最高線（0.9.0），不是全部最新（0.8.0-rc.20）
        self.assertEqual(self.run_main("base", "--exclude", "ddd", "--semver", "0.10.0-rc.1")[1], f"{BOOT}/regress-bbbbbbb02.md")
        # 本線不明 → 全部最新（舊行為）
        self.assertEqual(self.run_main("base", "--exclude", "ddd")[1], f"{BOOT}/regress-ccccccc03.md")

    def test_rerun_of_older_rc_compares_to_older_not_newer(self):
        # rc.18 重跑：同線小於 rc.18 的沒有 → 同線最新（rc.20），不跨線
        self.assertEqual(self.run_main("base", "--exclude", "aaaaaaa01", "--semver", "0.8.0-rc.18")[1], f"{BOOT}/regress-ccccccc03.md")

    def test_stamp_semver_and_tag_fallback(self):
        st = self.r / "deployed.json"
        st.write_text('{"semver": "0.8.0-rc.21", "hash": "x"}', encoding="utf-8")
        self.assertEqual(self.run_main("base", "--exclude", "eee", "--stamp", str(st))[1], f"{BOOT}/regress-ccccccc03.md")
        # 首行沒有版號 → 以 tag 推
        h = self.commit("code", "1\n")
        self.g("tag", "v0.7.0-rc.2", h)
        self.commit(f"{BOOT}/regress-{h[:9]}.md", f"# 驗收回歸 {h[:9]}（ommd；x）\n")
        self.assertEqual(self.run_main("base", "--exclude", "eee", "--semver", "0.7.0-rc.3")[1], f"{BOOT}/regress-{h[:9]}.md")

    def test_no_reports(self):
        self.assertEqual(self.run_main("base", "--exclude", "fff")[1], f"{BOOT}/regress-ccccccc03.md")
        for h in ("aaaaaaa01", "bbbbbbb02", "ccccccc03"):
            self.g("rm", "-q", f"{BOOT}/regress-{h}.md")
        self.g("commit", "-q", "-m", "rm")
        self.assertEqual(self.run_main("base", "--exclude", "fff"), (0, ""))


class Verdict(Repo):
    def test_latest_for_line_and_lower_line_fallback(self):
        rc18 = self.commit("code", "a\n")
        self.g("tag", "v0.8.0-rc.6", rc18)
        self.commit(f"{ACC}/T-1.md", "\n".join([
            "# 驗收實測 T-1（部署 ommd @ 0615ce64 / 0.6.0-rc.2）",
            "## PM 判定（2026-12-15）", "ACCEPTANCE PASS",
            f"## 重驗（rc.6 {rc18}）", "## PM 判定（2026-12-20 08:40:00）", "ACCEPTANCE FAIL",
            "## 重驗（v0.9.0-rc.1，部署 ommd @ eddb77829）", "## PM 判定（2026-12-20）", "ACCEPTANCE PASS",
            "## 重驗（v0.8.0-rc.18，部署 6dda6cdcc）", "## PM 判定（2026-12-23，v0.8.0-rc.18，6dda6cdcc）",
            "交接單要求末行寫 `ACCEPTANCE PASS`；ACCEPTANCE PASS/FAIL：待補；撤回上方的 ACCEPTANCE PASS",
            "ACCEPTANCE FAIL", ""]))
        rc, out = self.run_main("verdict", "T-1", "--line", "0.8.0")
        self.assertEqual(rc, 1)
        self.assertEqual(out, "T-1 適用 v0.8.0 的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 13 行），只標 Redo")
        self.assertEqual(self.run_main("verdict", "T-1", "--line", "0.9.0"), (0, ""))
        self.assertEqual(self.run_main("verdict", "T-1", "--line", "0.10.0"), (0, ""))   # 低於本線的最高線 0.9.0
        self.assertEqual(self.run_main("verdict", "T-1", "--line", "0.7.0")[0], 0)       # 0.6.0 的 PASS
        self.assertEqual(self.run_main("verdict", "T-1")[0], 1)                          # 本線不明 → 全檔最新
        # rc.6 的標題只有 hash：以 tag v0.8.0-rc.6 推版本 → 第 6 行 FAIL 屬 0.8.0（被第 13 行取代）
        vs = L.verdicts(self.g("show", f"main:{ACC}/T-1.md"), L.Tags(self.r))
        self.assertEqual([(n, v, c) for n, v, c in vs], [(3, "PASS", "0.6.0"), (6, "FAIL", "0.8.0"),
                                                         (9, "PASS", "0.9.0"), (13, "FAIL", "0.8.0")])

    def test_missing_or_no_verdict(self):
        self.assertEqual(self.run_main("verdict", "T-9", "--line", "0.8.0"), (1, "T-9 尚未驗收通過"))
        self.commit(f"{ACC}/T-2.md", "# 驗收實測 T-2（部署 @ abc1234）\nQA 實測：PASS（待 PM 判定）\n")
        self.assertEqual(self.run_main("verdict", "T-2", "--line", "0.8.0"), (1, "T-2 尚未驗收通過"))
        self.commit(f"{ACC}/T-3.md", "# 驗收實測 T-3（部署 @ abc1234）\n整體判定 ACCEPTANCE PASS。\n")
        self.assertEqual(self.run_main("verdict", "T-3", "--line", "0.8.0"), (0, ""))   # 版本未知的判定


class Flaky(Repo):
    def test_same_line_only_and_relapse(self):
        # 0.8.0 固定 FAIL、0.9.0 固定 PASS：跨線才會像時好時壞
        for i, (sv, r) in enumerate([("0.8.0-rc.1", "FAIL"), ("0.9.0-rc.1", "PASS"), ("0.8.0-rc.2", "FAIL"),
                                     ("0.9.0-rc.2", "PASS")]):
            self.report(f"aaaaaa{i:03d}", sv, {"T-1": r})
        self.assertEqual(self.run_main("flaky", "T-1", "--exclude", "fff", "--line", "0.9.0"), (1, ""))
        self.assertEqual(self.run_main("flaky", "T-1", "--exclude", "fff", "--line", "0.8.0"), (1, ""))
        # 同線 PASS 之後又 FAIL → 不穩定
        self.report("bbbbbb001", "0.9.0-rc.3", {"T-1": "TIMEOUT"})
        self.report("bbbbbb002", "0.9.0-rc.4", {"T-1": "PASS"})
        rc, out = self.run_main("flaky", "T-1", "--exclude", "fff", "--line", "0.9.0")
        self.assertEqual((rc, out), (0, "T-1 不穩定：同線 v0.9.0 最近 4 份報告 FAIL 1、PASS 3"))
        # 本線不明、N 只取 1 份 → 不判定
        self.assertEqual(self.run_main("flaky", "T-1", "--exclude", "fff", "--line", "")[0], 1)
        self.assertEqual(self.run_main("flaky", "T-1", "--exclude", "fff", "--line", "0.9.0", "--n", "1")[0], 1)

    def test_fix_within_line_is_not_flaky_and_exclude_current(self):
        self.report("aaaaaa001", "0.9.0-rc.1", {"T-1": "FAIL"})
        self.report("aaaaaa002", "0.9.0-rc.2", {"T-1": "PASS", "T-2": "SKIP（.regress-skip：x）"})
        self.report("aaaaaa003", "0.9.0-rc.3", {"T-1": "PASS", "T-2": "PASS"})
        self.assertEqual(self.run_main("flaky", "T-1", "--exclude", "fff", "--line", "0.9.0")[0], 1)   # 先 FAIL 後一路 PASS
        self.report("aaaaaa004", "0.9.0-rc.4", {"T-1": "FAIL"})
        self.assertEqual(self.run_main("flaky", "T-1", "--exclude", "fff", "--line", "0.9.0")[0], 0)
        self.assertEqual(self.run_main("flaky", "T-1", "--exclude", "aaaaaa004", "--line", "0.9.0")[0], 1)   # 本輪不算
        self.assertEqual(self.run_main("flaky", "T-2", "--exclude", "fff", "--line", "0.9.0")[0], 1)   # SKIP 不採計 → 不足 2 份

    def test_only_same_script_commit(self):
        s1 = self.commit("oh-my-moda/tests/acceptance/T-1.sh", "echo v1\n")
        self.report("aaaaaa001", "0.8.0-rc.1", {"T-1": "PASS"}, script=s1[:9])
        self.report("aaaaaa002", "0.8.0-rc.2", {"T-1": "PASS"}, script=s1[:9])
        s2 = self.commit("oh-my-moda/tests/acceptance/T-1.sh", "echo v2\n")
        self.report("aaaaaa003", "0.8.0-rc.3", {"T-1": "FAIL"}, script=s2[:9])
        self.report("aaaaaa004", "0.8.0-rc.4", {"T-1": "PASS"}, script=s2[:9])
        sc = str(self.r / "oh-my-moda/tests/acceptance/T-1.sh")
        # 腳本改寫前的 PASS 不算：同一版腳本只有 FAIL→PASS，不是時好時壞
        self.assertEqual(self.run_main("flaky", "T-1", "--exclude", "fff", "--line", "0.8.0", "--script", sc)[0], 1)
        self.report("aaaaaa005", "0.8.0-rc.5", {"T-1": "FAIL"}, script=s2[:9])
        self.report("aaaaaa006", "0.8.0-rc.6", {"T-1": "PASS"}, script=s2[:9])
        rc, out = self.run_main("flaky", "T-1", "--exclude", "fff", "--line", "0.8.0", "--script", sc)
        self.assertEqual((rc, out), (0, f"T-1 不穩定：同線 v0.8.0、腳本 {s2[:9]} 最近 4 份報告 FAIL 2、PASS 2"))


class Regressed(Repo):
    def setUp(self):
        super().setUp()
        self.s = self.commit("oh-my-moda/tests/acceptance/T-1.sh", "echo v1\n")[:9]
        self.sc = str(self.r / "oh-my-moda/tests/acceptance/T-1.sh")

    def reg(self, base, exclude, semver):
        return self.run_main("regressed", "T-1", "--base", f"{BOOT}/regress-{base}.md", "--exclude", exclude,
                             "--semver", semver, "--script", self.sc)

    def test_lower_line_release_base_and_same_line_carryover(self):
        self.report("aaaaaa001", "0.8.0-rc.20", {"T-1": "FAIL"}, script=self.s)   # 較低線正式版的報告
        self.report("bbbbbb001", "0.9.0-rc.8", {"T-1": "PASS"}, script=self.s)
        rc, out = self.reg("aaaaaa001", "ccc", "0.9.0-rc.9")
        self.assertEqual(rc, 0)
        self.assertEqual(out, f"T-1 基準報告為 FAIL，但同線 v0.9.0 先前的 0.9.0-rc.8（regress-bbbbbb001.md）同一版腳本 {self.s} 曾 PASS，仍算新失敗")
        # 同線 rc.9 新 FAIL 沒修，rc.10 以 rc.9 為基準仍算新失敗（審查 C4）
        self.report("bbbbbb002", "0.9.0-rc.9", {"T-1": "FAIL"}, script=self.s)
        self.assertEqual(self.reg("bbbbbb002", "ddd", "0.9.0-rc.10")[0], 0)
        # 基準不是 FAIL → 不處理（走原本判斷）
        self.assertEqual(self.reg("bbbbbb001", "ddd", "0.9.0-rc.10"), (1, ""))
        # 版本不小於本次的 PASS 不算（rc.8 重跑時 rc.8 自己與更新的不算）
        self.assertEqual(self.reg("aaaaaa001", "bbbbbb001", "0.9.0-rc.8")[0], 1)

    def test_never_passed_other_script_or_flaky(self):
        self.report("aaaaaa001", "0.9.0-rc.1", {"T-1": "PASS"}, script="0000000ff")   # 舊腳本的 PASS 不算
        self.report("aaaaaa002", "0.9.0-rc.2", {"T-1": "FAIL"}, script=self.s)
        self.assertEqual(self.reg("aaaaaa002", "eee", "0.9.0-rc.3"), (1, ""))
        # 同一版腳本 FAIL→PASS→FAIL：時好時壞 → 照舊算既有失敗
        self.report("aaaaaa003", "0.9.0-rc.3", {"T-1": "PASS"}, script=self.s)
        self.report("aaaaaa004", "0.9.0-rc.4", {"T-1": "FAIL"}, script=self.s)
        self.assertEqual(self.reg("aaaaaa004", "eee", "0.9.0-rc.5"), (1, ""))
        self.assertEqual(self.run_main("regressed", "T-1", "--base", f"{BOOT}/regress-aaaaaa004.md", "--exclude", "eee")[0], 1)   # 本線不明



class MainVersion(unittest.TestCase):
    """2026-12-25：main 部署的版號 0.12.0-main.g<sha9> 不得讓 ver_key 拋例外（PR #817 review FAIL）。"""
    def test_ver_key_strips_prerelease_suffixes(self):
        self.assertEqual(L.ver_key("0.12.0-main.gabc123def"), (0, 12, 0))
        self.assertEqual(L.ver_key("0.11.0-rc.3"), (0, 11, 0))
        self.assertEqual(L.ver_key("0.11.0"), (0, 11, 0))

    def test_applicable_with_main_line_does_not_raise(self):
        vs = [("T-1", "FAIL", "0.11.0"), ("T-1", "PASS", "0.10.0")]
        self.assertEqual(L.applicable(vs, "0.12.0-main.gabc123def")[2], "0.11.0")


class NormLine(unittest.TestCase):
    """PR #818 review FAIL：main 版號的 --line 須正規化為 X.Y.Z，才能比到驗收檔自身的 0.12.0 判定。"""
    def test_norm_line(self):
        self.assertEqual(L.norm_line("0.12.0-main.gabc123def"), "0.12.0")
        self.assertEqual(L.norm_line("0.11.0-rc.3"), "0.11.0")
        self.assertEqual(L.norm_line(""), "")

    def test_main_line_prefers_same_line_verdict(self):
        vs = [("T-1", "FAIL", "0.11.0"), ("T-1", "PASS", "0.12.0")]
        self.assertEqual(L.applicable(vs, L.norm_line("0.12.0-main.gabc123def"))[1], "PASS")


class MainVerdict(Repo):
    """main 部署的 verdict 不走版本線：取檔案中最新一段判定（PR #818 review：placeholder 0.0.0 不得蓋過較新判定）。"""
    def test_main_verdict_uses_latest_section(self):
        h1, h2 = "a" * 40, "b" * 40
        self.commit(f"{ACC}/T-1.md", "\n".join([
            "# 驗收 T-1", "## 重驗（v0.11.0-rc.1）", "ACCEPTANCE PASS", "",
            f"## 重驗（部署 ommd @ {h1[:9]}）", "ACCEPTANCE FAIL", "",
            f"## 重驗（部署 ommd @ {h2[:9]}）", "ACCEPTANCE PASS", ""]))
        ph = "0.0.0-main.g" + "c" * 9
        self.assertEqual(self.run_main("verdict", "T-1", "--line", ph), (0, ""))

    def test_main_verdict_latest_fail_blocks(self):
        self.commit(f"{ACC}/T-1.md", "\n".join([
            "# 驗收 T-1", "## 重驗（v0.11.0-rc.1）", "ACCEPTANCE PASS", "",
            "## 重驗（部署 ommd @ aaaaaaaaa）", "ACCEPTANCE FAIL", ""]))
        rc, out = self.run_main("verdict", "T-1", "--line", "0.0.0-main.g" + "c" * 9)
        self.assertEqual(rc, 1)


class MainMode(Repo):
    """2026-12-25 不再管理版本：main 部署只以 hash 與 commit 祖先關係判定（不看版號、不分版本線）。"""
    def setUp(self):
        super().setUp()
        self.c1 = self.commit("src/a.txt", "1\n")
        self.report(self.c1, "0.0.0-main.g" + self.c1[:9], {"T-1": "FAIL"})
        self.c2 = self.commit("src/a.txt", "2\n")
        self.report(self.c2, "0.0.0-main.g" + self.c2[:9], {"T-1": "PASS"})
        self.c3 = self.commit("src/a.txt", "3\n")
        self.stamp = self.r / "deployed.json"
        self.stamp.write_text(json.dumps({"hash": self.c3, "semver": "0.0.0-main.g" + self.c3[:9]}), encoding="utf-8")

    def test_base_is_newest_ancestor_report(self):
        rc, out = self.run_main("base", "--stamp", str(self.stamp))
        self.assertEqual((rc, out), (0, f"{BOOT}/regress-{self.c2}.md"))

    def test_non_ancestor_report_is_ignored(self):
        self.g("checkout", "-q", "-b", "side", self.c1)
        side = self.commit("src/side.txt", "s\n")
        self.report(side, "0.0.0-main.g" + side[:9], {"T-1": "PASS"})
        self.g("checkout", "-q", "main")
        rc, out = self.run_main("base", "--stamp", str(self.stamp))
        self.assertEqual(out, f"{BOOT}/regress-{self.c2}.md")

    def test_regressed_uses_ancestry_not_version(self):
        rc, out = self.run_main("regressed", "T-1", "--base", f"{BOOT}/regress-{self.c1}.md", "--exclude", self.c3,
                                "--stamp", str(self.stamp), "--script", "")
        self.assertEqual(rc, 0)
        self.assertIn("曾 PASS", out)

    def test_main_mode_detection(self):
        self.assertTrue(L.main_mode("0.0.0-main.gabc123def"))
        self.assertFalse(L.main_mode("0.11.0-rc.3"))


if __name__ == "__main__":
    unittest.main()

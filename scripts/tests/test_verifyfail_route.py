"""推進器規則 10 verify-fail 分派（scripts/py/verifyfail_route.py＋pump.sh 接線；2026-12-24 PUMP-paused-verifyfail）。

驗收（handoff/PUMP-paused-verifyfail-coordinator.md）：
  verify-fail 有 `**暫停：**` 行 → 不推送，跑兩輪只記一行 log；移除該行 → 下一輪照常開 swe；
  其他 SKIP 原因 → 仍推 triage；`-backport-` 仍推 rel-triage。
端到端：從 pump.sh 取出規則 10 fail 分支（swe-fix-start.sh 那一行到 `esac ;;`）在暫存目錄執行，
  swe-fix-start.sh／log／push 換成樁（不連 herdr、不碰真 handoff／patrol.log）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import verifyfail_route as V  # noqa: E402

STUB = r"""#!/usr/bin/env bash
echo "$1" >> "$CALLS"
vf=$HANDOFF_DIR/$1-verify-fail.md
grep -q '^\*\*暫停：\*\*' "$vf" && { echo "SWE-FIX SKIP $1 暫停中（$(grep -m1 '^\*\*暫停：\*\*' "$vf")）"; exit 0; }
echo "${STUB_OUT:-SWE-FIX STARTED swe-9 wD:p9}"
"""
HARNESS = """set -u
declare -A PUSHED
log() { printf '%s\\n' "LOG $*" >> "$OUTF"; }
push() { printf '%s\\n' "PUSH $1 $3" >> "$OUTF"; }
case fail in fail)
{snippet}
esac
"""


def fail_branch() -> str:
    lines = (SCRIPTS / "pump.sh").read_text(encoding="utf-8").splitlines()
    i = next(n for n, x in enumerate(lines) if '/swe-fix-start.sh" "$mid"' in x)
    j = next(n for n in range(i, len(lines)) if lines[n].rstrip().endswith("esac ;;"))
    return "\n".join(lines[i:j + 1])


class Route(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.d = self.tmp.name

    def tearDown(self):
        self.tmp.cleanup()

    def test_paused_logs_once_per_change(self):
        p = "SWE-FIX SKIP D-225 暫停中（**暫停：** lead 2026-12-24）"
        self.assertEqual(V.route(self.d, "D-225", p), "skip", "第一次暫停：記 log、不推")
        self.assertEqual(V.route(self.d, "D-225", p), "quiet", "同一暫停：不記 log")
        p2 = "SWE-FIX SKIP D-225 暫停中（**暫停：** lead 2026-12-25 改理由）"
        self.assertEqual(V.route(self.d, "D-225", p2), "skip", "理由改了：再記一行")
        self.assertEqual(V.route(self.d, "D-225", "SWE-FIX STARTED swe-3 wD:p3"), "skip")
        self.assertFalse(V.state_file(self.d, "D-225").exists(), "不再暫停 → 清狀態檔")
        self.assertEqual(V.route(self.d, "D-225", p2), "skip", "恢復後再暫停：再記一行")

    def test_prefix_needs_exact_id(self):
        self.assertEqual(V.route(self.d, "D-22", "SWE-FIX SKIP D-225 暫停中（x）"), "triage", "別的任務的暫停行不算")
        self.assertEqual(V.route(self.d, "D-1", "SWE-FIX SKIP 從 origin/main 開 worktree 失敗（暫停中）"), "triage", "只含「暫停中」字樣不算")

    def test_existing_ok_results(self):
        for r in ("SWE-FIX STARTED swe-3 wD:p3", "SWE-FIX SKIP swe 已達上限 6/6，排隊", "SWE-FIX SKIP swe-4 已在修 D-1",
                  "SWE-FIX SKIP MEM LOW avail=100MB < 4000MB，暫緩 swe-fix，排隊"):
            self.assertEqual(V.route(self.d, "D-1", r), "skip", r)

    def test_other_skip_targets(self):
        r = "SWE-FIX SKIP 找不到 X 的 worktree（交 lead）"
        self.assertEqual(V.route(self.d, "D-1", r), "triage")
        for i in ("D-060-backport-v0.8.0", "RELEASE-v0.9.0-rc.1", "REGRESS-v0.9.0"):
            self.assertEqual(V.route(self.d, i, r), "rel-triage", i)
        self.assertEqual(V.route(self.d, "RELEASE-fail-x", r), "triage", "RELEASE-v* 以外不算出版線")

    def test_cli(self):
        r = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "verifyfail_route.py"), "--state-dir", self.d,
                            "D-9-backport-v1", "SWE-FIX SKIP x"], capture_output=True, text=True, timeout=30)
        self.assertEqual((r.returncode, r.stdout), (0, "rel-triage\n"))

    def test_swe_fix_start_pause_format(self):
        """暫停判定依賴 swe-fix-start.sh 暫停那一行以 `SWE-FIX SKIP $id 暫停中` 開頭。"""
        src = (SCRIPTS / "swe-fix-start.sh").read_text(encoding="utf-8")
        self.assertIn('echo "SWE-FIX SKIP $id 暫停中（', src)


class PumpFailBranch(unittest.TestCase):
    """pump.sh 規則 10 fail 分支端到端（樁）。"""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = pathlib.Path(self.tmp.name)
        self.fake, self.cd, self.hd = t / "scripts", t / "pump", t / "handoff"
        for p in (self.fake, self.cd, self.hd):
            p.mkdir()
        (self.fake / "swe-fix-start.sh").write_text(STUB, encoding="utf-8")
        self.outf, self.calls = t / "out.log", t / "calls.log"
        self.harness = HARNESS.replace("{snippet}", fail_branch())

    def tearDown(self):
        self.tmp.cleanup()

    def vf(self, mid, paused):
        body = f"**Task ID:** {mid}\n" + ("**暫停：** lead 2026-12-24 移到 v0.12.0\n" if paused else "") + "退回原因\n"
        (self.hd / f"{mid}-verify-fail.md").write_text(body, encoding="utf-8")

    def round(self, mid, stub_out=""):
        env = dict(os.environ, ROOT=str(SCRIPTS.parent), CD=str(self.cd), HANDOFF_DIR=str(self.hd), TRIAGE="wD:pF8",
                   RTRIAGE="rel-triage", NS="", mid=mid, mfact="fact", OUTF=str(self.outf), CALLS=str(self.calls), STUB_OUT=stub_out)
        r = subprocess.run(["bash", "-c", self.harness, str(self.fake / "pump.sh")], env=env, capture_output=True, text=True, timeout=60)
        self.assertEqual(r.returncode, 0, r.stderr)

    def out(self):
        return self.outf.read_text(encoding="utf-8").splitlines() if self.outf.exists() else []

    def n_calls(self):
        return len(self.calls.read_text(encoding="utf-8").splitlines()) if self.calls.exists() else 0

    def test_paused_no_push_one_log_then_resume(self):
        self.vf("D-225", paused=True)
        self.round("D-225")
        self.round("D-225")
        out = self.out()
        self.assertEqual([x for x in out if x.startswith("PUSH")], [], "暫停中不推 triage")
        self.assertEqual(len([x for x in out if x.startswith("LOG")]), 1, f"兩輪只記一行：{out}")
        self.assertIn("暫停中", out[0])
        self.vf("D-225", paused=False)   # lead 移除暫停行
        self.round("D-225")
        self.assertEqual(self.n_calls(), 3, "每輪照常呼叫 swe-fix-start.sh")
        self.assertEqual(self.out()[-1], "LOG pump verify-fail D-225：SWE-FIX STARTED swe-9 wD:p9", "移除後照常開 swe")
        self.assertEqual([x for x in self.out() if x.startswith("PUSH")], [])

    def test_other_skip_pushes_triage(self):
        self.vf("D-300", paused=False)
        self.round("D-300", "SWE-FIX SKIP 找不到 D-300 的 worktree（交 lead）")
        self.assertIn("PUSH lead-verifyfail-D-300 wD:pF8", self.out())

    def test_backport_pushes_rel_triage(self):
        self.vf("D-060-backport-v0.8.0", paused=False)
        self.round("D-060-backport-v0.8.0", "SWE-FIX SKIP 找不到 worktree（交 lead）")
        self.assertIn("PUSH lead-verifyfail-D-060-backport-v0.8.0 rel-triage", self.out())


class HoldRoute(Route):
    """SWE-hold（PR #827 review）：lead 停放的任務退回後，推進器不推 triage。"""

    def test_hold_skip_not_triage(self):
        p = "SWE-FIX SKIP D-226 停放中（lead 裁決，SWE-hold）"
        self.assertEqual(V.route(self.d, "D-226", p), "skip", "首次停放：記 log、不推 triage")
        self.assertEqual(V.route(self.d, "D-226", p), "quiet", "同一停放：不記 log")


if __name__ == "__main__":
    unittest.main()

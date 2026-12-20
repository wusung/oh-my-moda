"""scripts/py/ci_summary.py 的 unittest（rc 報告 build／test 行列判定 job 與 run 整體結論；gh 一律 mock，不連網）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_ci_summary.py'
"""
import io
import json
import pathlib
import sys
import unittest
from contextlib import redirect_stdout
from unittest import mock

sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "py"))
import ci_summary as C  # noqa: E402

URL = "https://github.com/o/r/actions/runs/50526669532"
REF = "release/v0.8.0 @ abc1234"
OLD = f"- build／test：CI PASS（GitHub Actions run 50526669532，{URL}；{REF}）"   # 舊報告行（e2e CI1／CI2e／G5c 比對前段）
HEAD = f"{OLD}；build-test PASS（判定）"
JOBS = [{"name": n, "status": "completed", "conclusion": c} for n, c in (
    ("changes", "success"), ("lint", "success"), ("scripts-e2e", "success"), ("windows-build", "failure"),
    ("build-test", "success"), ("deps", "success"), ("fmt", "success"), ("release-bin", "success"))]


def R(info, jobs):
    return C.render("50526669532", URL, REF, "build-test", info, jobs)


class Render(unittest.TestCase):
    def test_nonblocking_failure_listed(self):   # run 50526669532 實況
        self.assertEqual(R({"status": "completed", "conclusion": "failure"}, JOBS),
                         f"{HEAD}；run 整體 failure：windows-build failure（不擋出版）")

    def test_all_green(self):
        jobs = [dict(j, conclusion="success") for j in JOBS] + [{"name": "x", "status": "completed", "conclusion": "skipped"}]
        self.assertEqual(R({"status": "completed", "conclusion": "success"}, jobs), f"{HEAD}；run 整體 success")

    def test_run_in_progress(self):
        jobs = [j for j in JOBS if j["name"] != "windows-build"] + [{"name": "windows-build", "status": "in_progress", "conclusion": None}]
        self.assertEqual(R({"status": "in_progress", "conclusion": None}, jobs),
                         f"{HEAD}；run 尚未完成（in_progress）：windows-build in_progress（不擋出版）")

    def test_multiple_and_timed_out(self):
        jobs = JOBS + [{"name": "deps2", "status": "completed", "conclusion": "timed_out"}]
        self.assertIn("：windows-build failure、deps2 timed_out（不擋出版）", R({"status": "completed", "conclusion": "failure"}, jobs))

    def test_gh_unavailable_empty(self):   # 呼叫端退回舊的 $BT
        self.assertEqual(R(None, None), "")
        self.assertEqual(R({"status": "completed"}, None), "")

    def test_decide_job_missing(self):
        jobs = [j for j in JOBS if j["name"] != "build-test"]
        self.assertEqual(R({"status": "completed", "conclusion": "failure"}, jobs),
                         f"{OLD}；build-test PASS（判定，依 ci-result.sh）；run 整體 failure：windows-build failure（不擋出版）")

    def test_old_prefix_kept(self):
        self.assertTrue(R({"status": "completed", "conclusion": "success"}, JOBS).startswith(OLD + "；"))

    def test_free_text_sanitized(self):
        jobs = JOBS + [{"name": "a`b\nc", "status": "completed", "conclusion": "failure"}]
        out = R({"status": "completed", "conclusion": "failure"}, jobs)
        self.assertNotIn("`", out)
        self.assertNotIn("\n", out)


class Main(unittest.TestCase):
    def run_main(self, argv, side):
        buf = io.StringIO()
        with mock.patch.object(C.L, "run", side_effect=side) as m, redirect_stdout(buf):
            self.assertEqual(C.main(argv), 0)
        return buf.getvalue(), m

    def test_fetch_and_print(self):
        def side(cmd, *a, **k):
            return (0, json.dumps({"jobs": JOBS}), "") if cmd[2].endswith("/jobs?per_page=100") else (0, json.dumps({"status": "completed", "conclusion": "failure"}), "")
        out, m = self.run_main(["--run", "50526669532", "--url", URL, "--ref", REF, "--repo", "o/r"], side)
        self.assertEqual(out.strip(), f"{HEAD}；run 整體 failure：windows-build failure（不擋出版）")
        self.assertTrue(all(c.args[0][:2] == ["gh", "api"] for c in m.call_args_list))   # 只讀 GET

    def test_no_repo_no_gh(self):
        out, m = self.run_main(["--run", "1", "--url", "run 1", "--ref", REF], lambda *a, **k: (1, "", ""))
        self.assertEqual(out, "")
        m.assert_not_called()

    def test_gh_failure(self):
        out, _ = self.run_main(["--run", "1", "--url", "u", "--ref", REF, "--repo", "o/r"], lambda *a, **k: (1, "", "boom"))
        self.assertEqual(out, "")

    def test_bad_run_prints_nothing(self):
        out, m = self.run_main(["--run", "1;x", "--url", "u", "--ref", REF, "--repo", "o/r"], lambda *a, **k: (1, "", ""))
        self.assertEqual(out, "")
        m.assert_not_called()


if __name__ == "__main__":
    unittest.main()

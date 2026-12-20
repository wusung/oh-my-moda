"""scripts/py/promote_gate.py＋backlog.py：暫存 repo（commit 時間以 GIT_COMMITTER_DATE 固定）、暫存 deployed.json。"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "..", "py", "promote_gate.py")
sys.path.append(os.path.join(HERE, "..", "py"))
import backlog  # noqa: E402
import promote_gate as pg  # noqa: E402

BL = "oh-my-moda/docs/requirements/backlog.md"
T0 = 1_800_000_000          # 判定與部署時間的基準（epoch）
RC = "v9.2.0-rc.1"


def table(rows):
    return "| ID | Title | Status | Notes |\n|---|---|---|---|\n" + "".join(f"| {i} | {t} | {s} | {n} |\n" for i, t, s, n in rows)


class GateTest(unittest.TestCase):
    def setUp(self):
        self.t = tempfile.mkdtemp(prefix="promote-gate-test.")
        self.addCleanup(shutil.rmtree, self.t)
        self.repo = os.path.join(self.t, "repo")
        os.makedirs(os.path.join(self.repo, os.path.dirname(BL)))
        self.git(T0 - 1000, "init", "-q", "-b", "main")
        self.rows = {"SA-1": ["SA-1", "甲", "Deployed", ""], "SA-2": ["SA-2", "乙", "Deployed", ""]}
        self.commit(T0 - 900, "init")
        self.stamp = os.path.join(self.t, "deployed.json")

    def git(self, when, *args):
        env = {"PATH": os.environ.get("PATH", "/usr/bin:/bin"), "HOME": self.t, "GIT_CONFIG_GLOBAL": os.devnull,
               "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
               "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid",
               "GIT_AUTHOR_DATE": f"@{when} +0000", "GIT_COMMITTER_DATE": f"@{when} +0000"}
        return subprocess.run(["git", "-C", self.repo, *args], check=True, capture_output=True, text=True, timeout=30, env=env)

    def commit(self, when, msg):
        with open(os.path.join(self.repo, BL), "w", encoding="utf-8") as f:
            f.write(table(self.rows.values()))
        self.git(when, "add", "-A")
        self.git(when, "commit", "-qm", msg)

    def setst(self, when, task, st, note=None):
        self.rows[task][2] = st
        if note is not None:
            self.rows[task][3] = note
        self.commit(when, f"Accept {task}: {st}")

    def rc(self, tag_at, deploy_at, semver=RC[1:]):
        self.git(tag_at, "tag", "-a", RC, "-m", RC)
        d = {"hash": "abcdef12", "semver": semver, "bin": "ommd", "time": time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(deploy_at))}
        with open(self.stamp, "w", encoding="utf-8") as f:
            json.dump(d, f)

    def check(self, ids="SA-1", kind="mainline"):
        return pg.check(self.repo, "9.2.0", RC, "abcdef12", self.stamp, kind, ids.split())

    # ── 判定時間 ──
    def test_voided_mainline_counts_as_judged_even_before_rc(self):
        self.setst(T0 - 500, "SA-1", "作廢")
        self.rc(T0, T0)
        r = self.check()
        self.assertTrue(r.startswith("OK "), r)

    def test_stale_redo_before_rc_waits(self):
        self.setst(T0 - 500, "SA-1", "Redo")
        self.rc(T0, T0)
        r = self.check()
        self.assertTrue(r.startswith("WAIT SA-1 判定早於 rc（判定 "), r)
        self.assertIn(f"{RC} 部署 {pg.fmt(T0)}）", r)

    def test_verdict_after_rc_ok(self):
        self.rc(T0, T0)
        self.setst(T0 + 60, "SA-1", "Done")
        self.assertEqual(self.check(), f"OK {RC[1:]} abcdef12")

    def test_deployed_then_redo_after_rc_ok(self):
        self.setst(T0 - 500, "SA-1", "Redo")
        self.rc(T0, T0)
        self.setst(T0 + 10, "SA-1", "Deployed")
        self.setst(T0 + 20, "SA-1", "Redo")
        self.assertEqual(self.check(), f"OK {RC[1:]} abcdef12")

    def test_note_edit_after_rc_is_not_a_verdict(self):
        self.setst(T0 - 500, "SA-1", "Redo")
        self.rc(T0, T0)
        self.setst(T0 + 30, "SA-1", "Redo", note="coordinator 修復本列")   # 只改備註
        self.setst(T0 + 40, "SA-2", "Done")                                # 別列的判定
        r = self.check()
        self.assertTrue(r.startswith("WAIT SA-1 判定早於 rc（判定 "), r)
        self.assertIn(pg.fmt(T0 - 500), r)

    def test_boundary_same_second_ok_one_second_before_waits(self):
        self.setst(T0 - 1, "SA-1", "Done")
        self.setst(T0, "SA-2", "Done")
        self.rc(T0, T0)
        self.assertEqual(self.check("SA-2"), f"OK {RC[1:]} abcdef12")
        self.assertTrue(self.check("SA-1").startswith("WAIT SA-1 判定早於 rc"))

    def test_redeploy_later_uses_deploy_time(self):
        self.rc(T0, T0 + 100)                      # tag 之後重新部署同一個 rc
        self.setst(T0 + 50, "SA-1", "Done")
        r = self.check()
        self.assertTrue(r.startswith("WAIT SA-1 判定早於 rc"), r)
        self.assertIn(pg.fmt(T0 + 100), r)

    def test_tag_time_is_floor_for_early_or_missing_deploy_time(self):
        self.setst(T0 - 50, "SA-1", "Done")
        self.rc(T0, T0 - 3600)                     # 部署紀錄 time 被改早
        self.assertTrue(self.check().startswith("WAIT SA-1 判定早於 rc"))
        with open(self.stamp, "w", encoding="utf-8") as f:   # 舊紀錄沒有 time 欄
            json.dump({"hash": "abcdef12", "semver": RC[1:], "bin": "ommd"}, f)
        self.assertTrue(self.check().startswith("WAIT SA-1 判定早於 rc"))

    def test_multiple_stale_listed(self):
        self.setst(T0 - 500, "SA-1", "Redo")
        self.setst(T0 - 400, "SA-2", "Done")
        self.rc(T0, T0)
        r = self.check("SA-1 SA-2")
        self.assertIn("SA-1 判定早於 rc", r)
        self.assertIn("；SA-2 判定早於 rc", r)

    # ── 狀態 ──
    def test_unjudged_waits_with_old_message(self):
        self.rc(T0, T0)
        self.assertEqual(self.check("SA-1 SA-2"), "WAIT v9.2.0 任務尚未驗收判定：SA-1 SA-2")

    def test_hotfix_requires_done(self):
        self.rc(T0, T0)
        self.setst(T0 + 5, "SA-1", "Redo")
        self.assertEqual(self.check(kind="hotfix"), "WAIT v9.2.0 任務尚未 Done：SA-1")
        self.setst(T0 + 6, "SA-1", "Done")
        self.assertEqual(self.check(kind="hotfix"), f"OK {RC[1:]} abcdef12")

    def test_uncommitted_verdict_not_counted(self):
        self.rc(T0, T0)
        self.rows["SA-1"][2] = "Done"
        with open(os.path.join(self.repo, BL), "w", encoding="utf-8") as f:
            f.write(table(self.rows.values()))
        self.assertEqual(self.check(), "WAIT v9.2.0 任務尚未驗收判定：SA-1")

    def test_no_ids_ok(self):
        self.assertEqual(self.check(""), f"OK {RC[1:]} abcdef12")

    def test_stamp_semver_mismatch_waits(self):
        self.setst(T0 + 5, "SA-1", "Done")
        self.rc(T0, T0, semver="9.2.0-rc.2")
        self.assertTrue(self.check().startswith("WAIT v9.2.0 無法確認判定時間：部署紀錄"), self.check())

    def test_cli_single_line(self):
        self.setst(T0 - 500, "SA-1", "Redo")
        self.rc(T0, T0)
        r = subprocess.run([sys.executable, "-I", SCRIPT, "--repo", self.repo, "--line", "9.2.0", "--rc", RC, "--hash", "abcdef12",
                            "--stamp", self.stamp, "--kind", "mainline", "--ids", "SA-1 SA-1"], capture_output=True, text=True, timeout=60)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(len(r.stdout.splitlines()), 1, r.stdout)
        self.assertTrue(r.stdout.startswith("WAIT SA-1 判定早於 rc（"), r.stdout)
        self.assertEqual(r.stdout.count("SA-1 判定早於"), 1)


class BacklogTest(unittest.TestCase):
    def test_status_parity_with_task_status(self):
        text = table([("SA-1", "x", "In Progress", ""), ("SA-2", "Done 說明", "Pending-Impact", "Redo"), ("SA-10", "y", "Done", "")])
        self.assertEqual(backlog.status(text, "SA-1"), "In Progress")
        self.assertEqual(backlog.status(text, "SA-2"), "Pending-Impact")
        self.assertIsNone(backlog.status(text, "SA-3"))
        self.assertEqual(backlog.status(text, "SA-10"), "Done")
        st = backlog.statuses(text)
        self.assertEqual({k: st[k] for k in ("SA-1", "SA-2", "SA-10")}, {"SA-1": "In Progress", "SA-2": "Pending-Impact", "SA-10": "Done"})


if __name__ == "__main__":
    unittest.main()

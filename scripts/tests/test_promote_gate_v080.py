"""promote_gate.py v0.8.0 規則（2026-12-23 PROMOTE-GATE-not-delivered 第一個 PR）＋plan_undeliver.py＋release_notes／announce 的本版不交付。

暫存 repo：main 有 backlog 與任務合併（「Merge pull request #n from o/<分支>」）；release 分支的 rc 以 commit-tree 建（tree 可指定），
rc tag 時間以 GIT_COMMITTER_DATE 固定；合併清單寫在暫存 state 目錄。
"""
import contextlib
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.append(os.path.join(HERE, "..", "py"))
import announce  # noqa: E402
import plan_undeliver as pu  # noqa: E402
import promote_carry  # noqa: E402
import promote_gate as pg  # noqa: E402
import release_notes  # noqa: E402

BL = "oh-my-moda/docs/requirements/backlog.md"
T0 = 1_800_000_000
IDS = ("SA-1", "SA-060", "SA-070", "SA-118", "SA-271")


def table(rows):
    return "| ID | Title | Status | Notes |\n|---|---|---|---|\n" + "".join(f"| {i} | {t} | {s} | {n} |\n" for i, t, s, n in rows)


class Repo(unittest.TestCase):
    def setUp(self):
        self.t = tempfile.mkdtemp(prefix="promote-gate-v080.")
        self.addCleanup(shutil.rmtree, self.t)
        self.repo = os.path.join(self.t, "repo")
        self.state = os.path.join(self.t, "state")
        os.makedirs(os.path.join(self.repo, os.path.dirname(BL)))
        self.git(T0 - 5000, "init", "-q", "-b", "main")
        self.rows = {i: [i, "x", "Pending", ""] for i in IDS}
        self.commit(T0 - 4900, "init")
        self.stamp = os.path.join(self.t, "deployed.json")
        self.n = 0

    def git(self, when, *args, inp=None):
        env = {"PATH": os.environ.get("PATH", "/usr/bin:/bin"), "HOME": self.t, "GIT_CONFIG_GLOBAL": os.devnull,
               "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
               "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid",
               "GIT_AUTHOR_DATE": f"@{when} +0000", "GIT_COMMITTER_DATE": f"@{when} +0000"}
        return subprocess.run(["git", "-C", self.repo, *args], check=True, capture_output=True, text=True, timeout=30, env=env,
                              input=inp).stdout.strip()

    def write(self, rel, text):
        p = os.path.join(self.repo, rel)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "w", encoding="utf-8") as f:
            f.write(text)

    def commit(self, when, msg):
        self.write(BL, table(self.rows.values()))
        self.git(when, "add", "-A")
        self.git(when, "commit", "-qm", msg)

    def setst(self, when, task, st):
        self.rows[task][2] = st
        self.commit(when, f"Accept {task}: {st}")

    def merge(self, when, branch, rel):
        """main 上以 --no-ff 合入只改 <rel> 的分支（PR 合併標題）。"""
        self.n += 1
        self.git(when, "checkout", "-qb", branch)
        self.write(rel, f"{branch} {self.n}\n")
        self.git(when, "add", "-A")
        self.git(when, "commit", "-qm", f"{branch}: change")
        self.git(when, "checkout", "-q", "main")
        self.git(when, "merge", "-q", "--no-ff", branch, "-m", f"Merge pull request #{self.n} from o/{branch}")

    def rc(self, line, n, when, parent=None, tree="main", msg="RELEASE-v0.8.0 rc", deploy=None):
        """release 分支 rc：commit-tree <tree>（parent＝前一個 rc commit），tag v<line>-rc.<n>，部署紀錄指向它。"""
        tr = self.git(when, "rev-parse", f"{tree}^{{tree}}")
        args = ["commit-tree", tr, "-m", msg] + (["-p", parent] if parent else ["-p", "main"])
        c = self.git(when, *args)
        tag = f"v{line}-rc.{n}"
        self.git(when, "tag", "-a", tag, "-m", tag, c)
        os.makedirs(os.path.join(self.state, "release", "manifest"), exist_ok=True)
        with open(os.path.join(self.state, "release", "manifest", f"{tag}.txt"), "w", encoding="utf-8") as f:
            f.write("".join(f"{h} {h}\n" for h in self.git(when, "rev-list", "--merges", c).split()))
        with open(self.stamp, "w", encoding="utf-8") as f:
            json.dump({"hash": c[:9], "semver": tag[1:], "time": time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(deploy or when))}, f)
        return c

    def plan(self, when, lines):
        self.write("docs/releases/next.md", "# 出版計畫\n\n" + "".join(x + "\n" for x in lines))
        self.git(when, "add", "-A")
        self.git(when, "commit", "-qm", "release plan")

    def check(self, line, n, ids=" ".join(IDS), kind="mainline", explain=None):
        return pg.check(self.repo, line, f"v{line}-rc.{n}", "h", self.stamp, kind, ids.split(), state=self.state, explain=explain)


class DocOnlyAndMarkTest(Repo):
    """rc.16 情境：SA-070 只有文件合併；SA-271 有程式但驗收 FAIL；SA-060／SA-118 修正被略過（In Progress）。"""

    def build(self, line):
        self.merge(T0 - 4000, "SA-271-swe-1", "oh-my-moda/crates/a/src/review.rs")
        self.merge(T0 - 3900, "SA-060-swe-2", "oh-my-moda/crates/a/src/x.rs")
        self.merge(T0 - 3800, "SA-118-swe-3", "oh-my-moda/crates/a/src/hook.rs")
        self.merge(T0 - 3700, "SA-070-backlog-exclude", "handoff/SA-070-exclude-pm.md")
        self.setst(T0 - 3600, "SA-060", "In Progress")
        self.setst(T0 - 3500, "SA-118", "In Progress")
        self.rc(line, 16, T0)
        self.setst(T0 + 10, "SA-1", "Done")

    def test_doc_only_task_not_listed_on_v080(self):
        self.build("0.8.0")
        self.assertEqual(self.check("0.8.0", 16), "WAIT v0.8.0 任務尚未驗收判定：SA-060 SA-118 SA-271")

    def test_marks_clear_v080_but_not_other_lines(self):
        self.build("0.8.0")
        marks = [pu.fmt_line(t, "0.8.0", "PM 決定本版不交付") for t in ("SA-271", "SA-060", "SA-118")]
        self.plan(T0 + 20, marks)
        self.assertEqual(self.check("0.8.0", 16), "OK 0.8.0-rc.16 h")
        self.rc("0.9.0", 1, T0 + 30, tree="main")
        self.rc("0.10.0", 1, T0 + 31, tree="main")
        self.rc("0.11.0", 1, T0 + 32, tree="main")
        self.setst(T0 + 40, "SA-1", "Redo")
        self.setst(T0 + 50, "SA-1", "Done")
        self.assertEqual(self.check("0.9.0", 1), "WAIT v0.9.0 任務尚未驗收判定：SA-060 SA-118 SA-271")   # 0.9.0 只少文件合併的 SA-070
        self.assertEqual(self.check("0.10.0", 1), "WAIT v0.10.0 任務尚未驗收判定：SA-060 SA-118 SA-271")   # 0.10.0 於 2026-12-24 開放，同 0.9.0
        self.assertEqual(self.check("0.11.0", 1), "WAIT v0.11.0 任務尚未驗收判定：SA-060 SA-070 SA-118 SA-271")

    def test_doc_only_applied_on_v090(self):
        self.build("0.9.0")
        self.assertEqual(self.check("0.9.0", 16), "WAIT v0.9.0 任務尚未驗收判定：SA-060 SA-118 SA-271")

    def test_doc_only_applied_on_v0100(self):
        self.build("0.10.0")
        self.assertEqual(self.check("0.10.0", 16), "WAIT v0.10.0 任務尚未驗收判定：SA-060 SA-118 SA-271")

    def test_doc_only_not_applied_on_v0110(self):
        self.build("0.11.0")
        self.assertEqual(self.check("0.11.0", 16), "WAIT v0.11.0 任務尚未驗收判定：SA-060 SA-070 SA-118 SA-271")

    def test_doc_only_not_applied_on_v090_hotfix(self):
        self.build("0.9.0")
        self.assertEqual(self.check("0.9.0", 16, "SA-070", kind="hotfix"), "WAIT v0.9.0 任務尚未 Done：SA-070")

    def test_doc_only_needs_manifest(self):
        self.build("0.8.0")
        os.remove(os.path.join(self.state, "release", "manifest", "v0.8.0-rc.16.txt"))
        notes = []
        self.assertEqual(self.check("0.8.0", 16, explain=notes.append), "WAIT v0.8.0 任務尚未驗收判定：SA-060 SA-070 SA-118 SA-271")
        self.assertTrue(any("沒有 v0.8.0-rc.16 的合併清單" in x for x in notes), notes)

    def test_doc_merge_mentioned_by_code_commit_is_delivered(self):
        self.merge(T0 - 3700, "SA-070-backlog-exclude", "handoff/SA-070.md")
        self.n += 1
        self.write("oh-my-moda/crates/a/src/y.rs", "y\n")
        self.git(T0 - 3600, "add", "-A")
        self.git(T0 - 3600, "commit", "-qm", "SA-070: 直接提交的程式（舊流程）")
        self.rc("0.8.0", 1, T0)
        self.assertEqual(self.check("0.8.0", 1, "SA-070"), "WAIT v0.8.0 任務尚未驗收判定：SA-070")

    def test_deployed_task_still_blocks_even_if_marked(self):
        self.build("0.8.0")
        self.setst(T0 + 15, "SA-271", "Deployed")
        self.plan(T0 + 20, [pu.fmt_line(t, "0.8.0", "r") for t in ("SA-271", "SA-060", "SA-118")])
        self.assertEqual(self.check("0.8.0", 16), "WAIT v0.8.0 任務尚未驗收判定：SA-271")

    def test_hotfix_ignores_marks(self):
        self.build("0.8.0")
        self.plan(T0 + 20, [pu.fmt_line("SA-1", "0.8.0", "r")])
        self.assertEqual(self.check("0.8.0", 16, "SA-070", kind="hotfix"), "WAIT v0.8.0 任務尚未 Done：SA-070")


class CarryTest(Repo):
    """沿用原判定：判定當時的 rc（R_k）到有效 rc 之間沒有提到該任務的提交 → 沿用；tree 相同的 rc 併到前一個。"""

    def base(self, line):
        self.merge(T0 - 4000, "SA-1-swe-1", "oh-my-moda/crates/a/src/one.rs")
        self.c1 = self.rc(line, 1, T0)
        self.setst(T0 + 100, "SA-1", "Done")          # 對 rc.1 的判定

    def test_rc18_same_tree_carries_previous_rc_verdicts(self):
        self.base("0.8.0")
        c17 = self.rc("0.8.0", 2, T0 + 50, parent=self.c1, tree=self.c1, msg="SA-1: 合併 #617（沒有差異）")
        self.setst(T0 + 150, "SA-118", "Done")        # 對 rc.2 的判定（rc.3 部署前）
        self.rc("0.8.0", 3, T0 + 200, parent=c17, tree=c17, msg="Merge pull request #618 from o/RELEASE-v0.8.0-x (SA-118)")
        notes = []
        self.assertEqual(self.check("0.8.0", 3, "SA-1 SA-118", explain=notes.append), "OK 0.8.0-rc.3 h")
        self.assertTrue(any("SA-118 沿用 v0.8.0-rc.1 的判定 Done" in x for x in notes), notes)

    def test_unrelated_commits_carry(self):
        self.base("0.8.0")
        self.rc("0.8.0", 2, T0 + 200, parent=self.c1, tree="main", msg="Merge pull request #9 from o/SA-118-swe-9")
        self.assertEqual(self.check("0.8.0", 2, "SA-1"), "OK 0.8.0-rc.2 h")

    def test_commit_touching_task_breaks_carry(self):
        self.base("0.8.0")
        c2 = self.rc("0.8.0", 2, T0 + 200, parent=self.c1, tree="main", msg="Merge pull request #9 from o/SA-1-swe-9")
        r = self.check("0.8.0", 2, "SA-1")
        self.assertTrue(r.startswith("WAIT SA-1 判定早於 rc（判定 "), r)
        self.assertIn(f"不沿用：v0.8.0-rc.1 之後 {c2[:9]} 帶入或撤回 SA-1）", r)

    def test_revert_touching_task_breaks_carry(self):
        self.base("0.8.0")
        self.rc("0.8.0", 2, T0 + 200, parent=self.c1, tree="main", msg='Revert "Merge pull request #1 from o/SA-1-swe-1"')
        self.assertIn("帶入或撤回 SA-1", self.check("0.8.0", 2, "SA-1"))

    def test_verdict_before_first_rc_not_carried(self):
        self.merge(T0 - 4000, "SA-1-swe-1", "oh-my-moda/crates/a/src/one.rs")
        self.setst(T0 - 100, "SA-1", "Done")          # 他線 rc 或舊版時的判定
        self.rc("0.8.0", 1, T0)
        r = self.check("0.8.0", 1, "SA-1")
        self.assertIn("不沿用：判定早於本線第一個 rc v0.8.0-rc.1，不沿用他線或舊版的判定）", r)

    def test_redo_verdict_carries_too(self):
        self.base("0.8.0")
        self.setst(T0 + 110, "SA-1", "Redo")
        self.rc("0.8.0", 2, T0 + 200, parent=self.c1, tree="main")
        self.assertEqual(self.check("0.8.0", 2, "SA-1"), "OK 0.8.0-rc.2 h")

    def test_deployed_undecided_still_blocks(self):
        self.base("0.8.0")
        self.rc("0.8.0", 2, T0 + 200, parent=self.c1, tree=self.c1)
        self.setst(T0 + 210, "SA-1", "Deployed")
        self.assertEqual(self.check("0.8.0", 2, "SA-1"), "WAIT v0.8.0 任務尚未驗收判定：SA-1")

    def test_v090_mainline_carries(self):
        """v0.9.0 已開放（coordinator 2026-12-23 RELEASE-backport-ids）：tree 相同與無關提交都沿用。"""
        self.base("0.9.0")
        c2 = self.rc("0.9.0", 2, T0 + 200, parent=self.c1, tree=self.c1)
        self.assertEqual(self.check("0.9.0", 2, "SA-1"), "OK 0.9.0-rc.2 h")
        self.rc("0.9.0", 3, T0 + 300, parent=c2, tree="main", msg="Merge pull request #9 from o/SA-118-swe-9")
        self.assertEqual(self.check("0.9.0", 3, "SA-1"), "OK 0.9.0-rc.3 h")

    def test_v090_hotfix_not_carried(self):
        self.base("0.9.0")
        self.rc("0.9.0", 2, T0 + 200, parent=self.c1, tree=self.c1)
        self.assertTrue(self.check("0.9.0", 2, "SA-1", kind="hotfix").startswith("WAIT SA-1 判定早於 rc（"))

    def test_v0100_carried(self):
        """v0.10.0 開放後（2026-12-24），tree 相同、無關提交 → 沿用原判定。"""
        self.base("0.10.0")
        self.rc("0.10.0", 2, T0 + 200, parent=self.c1, tree=self.c1)
        self.assertEqual(self.check("0.10.0", 2, "SA-1"), "OK 0.10.0-rc.2 h")

    def test_v0110_output_identical_to_before(self):
        """同樣情境（tree 相同、無關提交）在未開放的 v0.11.0 照舊 WAIT，訊息與修改前同一格式。"""
        self.base("0.11.0")
        self.rc("0.11.0", 2, T0 + 200, parent=self.c1, tree=self.c1)
        v = pg.verdicts(self.repo, "main", BL, ["SA-1"])["SA-1"]
        exp = f"WAIT SA-1 判定早於 rc（判定 {pg.fmt(T0 + 100)} {v[1][:8]}，v0.11.0-rc.2 部署 {pg.fmt(T0 + 200)}）"
        self.assertEqual(self.check("0.11.0", 2, "SA-1"), exp)

    def test_carry_lines_v080_v090_v0100(self):
        self.assertEqual(promote_carry.CARRY_LINES, frozenset({"0.8.0", "0.9.0", "0.10.0"}))
        self.assertNotIn("0.11.0", promote_carry.CARRY_LINES)


class VerdictsTest(Repo):
    def test_row_moved_same_status_is_not_new_verdict(self):
        self.setst(T0 - 500, "SA-1", "Done")
        rows = list(self.rows.items())
        self.rows = dict(rows[1:] + rows[:1])          # 搬列、狀態不變
        self.commit(T0 + 10, "move rows")
        v = pg.verdicts(self.repo, "main", BL, ["SA-1", "SA-070"])
        self.assertEqual((v["SA-1"][0], v["SA-1"][2]), ("Done", T0 - 500))
        self.assertEqual((v["SA-070"][0], v["SA-070"][2]), ("Pending", T0 - 4900))

    def test_duplicate_row_above_changes_status(self):
        self.setst(T0 - 500, "SA-1", "Done")
        self.write(BL, table([("SA-1", "dup", "Redo", "")] + list(self.rows.values())))
        self.git(T0 + 10, "commit", "-qam", "dup row")
        self.assertEqual(pg.verdicts(self.repo, "main", BL, ["SA-1"])["SA-1"][0::2], ("Redo", T0 + 10))


class PlanUndeliverTest(Repo):
    def setUp(self):
        super().setUp()
        self.p = os.path.join(self.repo, "docs", "releases", "next.md")
        self.write("docs/releases/next.md", "# 出版計畫\n\n**排除：** SA-1\n")

    def set(self, *argv):
        with contextlib.redirect_stderr(io.StringIO()):
            return pu.set_markers(self.repo, os.path.join(self.repo, BL), self.p, list(argv))

    def test_add_replace_remove(self):
        out = self.set("SA-271@0.8.0", "驗收", "FAIL")
        self.assertEqual(out, "**本版不交付：** SA-271@0.8.0 驗收 FAIL")
        self.write("docs/releases/next.md", out + "\n")
        out = self.set("SA-060@0.8.0", "SA-118@0.8.0,", "修正被略過")
        self.assertEqual(pu.for_version(out, "0.8.0"), {"SA-271": "驗收 FAIL", "SA-060": "修正被略過", "SA-118": "修正被略過"})
        self.assertEqual(pu.for_version(out, "0.9.0"), {})
        self.write("docs/releases/next.md", out + "\n")
        self.assertEqual(pu.for_version(self.set("-SA-060@0.8.0"), "0.8.0"), {"SA-271": "驗收 FAIL", "SA-118": "修正被略過"})

    def test_deployed_rejected(self):
        self.setst(T0, "SA-271", "Deployed")
        with self.assertRaises(pu.Fail) as e:
            self.set("SA-271@0.8.0", "理由")
        self.assertIn("Deployed", str(e.exception))

    def test_deployed_in_worktree_rejected(self):
        self.rows["SA-271"][2] = "Deployed"
        self.write(BL, table(self.rows.values()))     # 未 commit 也擋
        with self.assertRaises(pu.Fail):
            self.set("SA-271@0.8.0", "理由")

    def test_rejects_bad_input(self):
        for argv, frag in ((["SA-271@0.8.0"], "須附理由"), (["SA-999@0.8.0", "r"], "不在 backlog"),
                           (["SA-271@0.8.1", "r"], "主線版號"), (["SA-271"], "需要")):
            with self.subTest(argv=argv), self.assertRaises(pu.Fail) as e:
                self.set(*argv)
            self.assertIn(frag, str(e.exception))
        self.git(T0, "tag", "v0.8.0")
        with self.assertRaises(pu.Fail) as e:
            self.set("SA-271@0.8.0", "r")
        self.assertIn("已打正式版", str(e.exception))

    def test_report(self):
        text = "\n".join([pu.fmt_line("SA-271", "0.8.0", "驗收 FAIL"), pu.fmt_line("SA-1", "0.9.0", "x")])
        self.assertEqual(pu.report(text, "0.8.0"), "- 本版不交付：SA-271（驗收 FAIL）")
        self.assertEqual(pu.report(text, "0.10.0"), "")

    def test_cli_set_fail_line(self):
        r = subprocess.run([sys.executable, "-I", os.path.join(HERE, "..", "py", "plan_undeliver.py"), "set", "--root", self.repo,
                            "--backlog", os.path.join(self.repo, BL), "--plan", self.p, "SA-271@0.8.0"], capture_output=True, text=True, timeout=60)
        self.assertEqual(r.returncode, 1)
        self.assertTrue(r.stdout.startswith("PLAN FAIL "), r.stdout)


class NotesTest(Repo):
    BODY = "- SA-1: 功能一\n- SA-271: 審查堆疊\n  續行\n\n### 本版不交付\n- SA-118: Interrupt hook（修正被略過）\n"

    def test_render_moves_undelivered_section_last(self):
        out = release_notes.render("v0.8.0", self.BODY, {})
        self.assertTrue(out.endswith("### 本版不交付\n以下任務經 PM 標記本版不交付（出版計畫），不是本版功能；理由見各項。\n"
                                     "- SA-118: Interrupt hook（修正被略過）"), out)
        rest, _, ids = release_notes.split_undelivered(self.BODY)
        self.assertEqual(ids, ["SA-118"])
        self.assertNotIn("SA-118", rest)

    def test_render_without_section_unchanged(self):
        body = "- SA-1: a\n\n### 未通過驗收，待重做\n- SA-2: b\n"
        self.assertEqual(release_notes.render("v0.8.0", body, {}),
                         "- SA-1: a\n\n### 未通過驗收，待重做\n以下任務本版驗收未通過（backlog：Redo），不是本版功能，下一版重做。\n- SA-2: b")

    def test_announce_fails_when_marked_task_is_a_feature(self):
        self.plan(T0, [pu.fmt_line("SA-271", "0.8.0", "驗收 FAIL")])
        main, _, _ = release_notes.split_undelivered(self.BODY)
        with self.assertRaises(announce.Fail) as e:
            announce.undelivered("v0.8.0", self.repo, main)
        self.assertIn("SA-271（驗收 FAIL）", str(e.exception))
        announce.undelivered("v0.8.0-rc.18", self.repo, main)    # rc 不檢查
        announce.undelivered("v0.9.0", self.repo, main)          # 他線不受影響


if __name__ == "__main__":
    unittest.main()

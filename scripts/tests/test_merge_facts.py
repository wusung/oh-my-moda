"""scripts/py/merge_facts.py 與 lib-roles.sh merge_facts（bash）逐字等價（PUMP-perf 2026-12-24：推進器規則 10 改批次判定）。

暫存 repo（main 分支＋worktree）放各種合併單，bash 版以 source lib-roles.sh 後覆寫 ROOT／HANDOFF_DIR 執行
（暫存 repo 的 scripts 連到本 repo 的 scripts，merge_record.py 同一份），兩者輸出逐行相同。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
T0 = 1797000000


class MergeFactsEquiv(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name) / "repo"
        self.wt = pathlib.Path(self.tmp.name) / "repo-wt"
        (self.root / "handoff").mkdir(parents=True)
        self.wt.mkdir()
        (self.root / "scripts").symlink_to(SCRIPTS)
        self.git("init", "-q", "-b", "main")
        (self.root / ".gitignore").write_text("scripts\nhandoff/\n", encoding="utf-8")
        self.commit("init")

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *a, cwd=None):
        d = f"@{T0} +0800"
        e = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t", "GIT_COMMITTER_NAME": "t",
             "GIT_COMMITTER_EMAIL": "t@t", "GIT_AUTHOR_DATE": d, "GIT_COMMITTER_DATE": d}
        return subprocess.run(["git", "-C", str(cwd or self.root), *a], check=True, capture_output=True, text=True, env=e).stdout.strip()

    def commit(self, msg, cwd=None, rel=None):
        p = pathlib.Path(cwd or self.root) / (rel or f"notes/{abs(hash(msg))}.md")
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(msg + "\n", encoding="utf-8")
        self.git("add", "-A", cwd=cwd)
        self.git("commit", "-q", "-m", msg, cwd=cwd)
        return self.git("rev-parse", "HEAD", cwd=cwd)

    def worktree(self, name, ahead=True):
        w = self.wt / name
        self.git("worktree", "add", "-q", "-b", name, str(w), "main")
        if ahead:
            self.commit(f"{name} work", cwd=w)
        return w

    def record(self, i, text, mtime=None, vf=None, vf_mtime=None):
        mr = self.root / "handoff" / f"{i}-merge-platform.md"
        mr.write_text(text, encoding="utf-8")
        if vf is not None:
            v = self.root / "handoff" / f"{i}-verify-fail.md"
            v.write_text(vf, encoding="utf-8")
            os.utime(v, (vf_mtime, vf_mtime))
        if mtime:
            os.utime(mr, (mtime, mtime))
        return str(mr)

    def bash_facts(self, mrs):
        prog = (f'. "{SCRIPTS}/lib-roles.sh"; ROOT="{self.root}"; HANDOFF_DIR="$ROOT/handoff"; RS=oh-my-moda; '
                'for mr in "$@"; do merge_facts "$mr"; done')
        return subprocess.run(["bash", "-c", prog, "x", *mrs], capture_output=True, text=True, check=True).stdout.splitlines()

    def py_facts(self, mrs):
        p = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "merge_facts.py"), "--root", str(self.root), *mrs],
                           capture_output=True, text=True, check=True)
        return [ln.split("\t", 1)[1] for ln in p.stdout.splitlines()]

    def test_equivalent_on_all_states(self):
        mrs = []
        w = self.worktree("SA-1-swe-1")                                    # pending（Worktree 欄，尾端 /oh-my-moda）
        mrs.append(self.record("SA-1", f"**Worktree:** `{w}/oh-my-moda`\n"))
        self.worktree("SA-2-swe-2", ahead=False)                           # done（分支 0 commit）
        mrs.append(self.record("SA-2", "x\n"))
        w3 = self.worktree("SA-3-swe-3")                                   # fail（verify-fail 較新）
        mrs.append(self.record("SA-3", f"**Worktree path:** {w3}/\n", mtime=T0, vf="退回\n", vf_mtime=T0 + 5))
        mrs.append(self.record("SA-4", "**已合入：** PR #4 abc（pr_merge.py）\n"))   # done（merge_record）
        self.commit("SA-5: fix", rel="oh-my-moda/crates/a.rs")              # done（main 有 crates commit）
        mrs.append(self.record("SA-5", "x\n"))
        mrs.append(self.record("SA-6", "x\n"))                             # unknown
        self.worktree("SA-7-swe-ommd")                                     # trial（分支 -swe-ommd）
        mrs.append(self.record("SA-7", "x\n"))
        self.worktree("SA-8-swe-ommd")                                     # 同 ID 有 swe-ommd 與一般 worktree → 取一般
        self.worktree("SA-8-swe-9")
        mrs.append(self.record("SA-8", "x\n"))
        h = self.git("rev-parse", "main")                                  # done（Head 已在 main）
        mrs.append(self.record("SA-9", f"**Head：** {h}\n"))
        w10 = self.worktree("SA-10-swe-10")                                # fail（refail：退回 head＝紀錄 Head，紀錄較新）
        h10 = self.git("rev-parse", "HEAD", cwd=w10)
        mrs.append(self.record("SA-10", f"**Worktree:** {w10}\n**Head：** {h10}\n", mtime=T0 + 50,
                               vf=f"**來源：** PR #10 CI FAIL（head {h10}）\n", vf_mtime=T0))
        mrs.append(self.record("SA-11", "**Worktree:** /nonexistent/SA-11-swe-1\n"))   # Worktree 欄不在清單 → unknown
        mrs.append(str(self.root / "handoff" / "SA-12-merge-platform.md"))   # 檔案不存在
        bash, py = self.bash_facts(mrs), self.py_facts(mrs)
        self.assertEqual(py, bash)
        self.assertEqual([ln.split("\t")[0] for ln in py],
                         ["pending", "done", "fail", "done", "done", "unknown", "trial", "pending", "done", "fail", "unknown", "unknown"])


if __name__ == "__main__":
    unittest.main()

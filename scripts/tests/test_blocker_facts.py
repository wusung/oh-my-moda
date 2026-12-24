"""scripts/py/blocker_facts.py 與規則 3e 逐張呼叫的 bash／Python 檢查逐項等價（PUMP-perf 第二階段 2026-12-24）。

暫存 repo（main 上有 handoff 單的加入／刪除／重加、oh-my-moda/crates 的 commit 訊息含各種 ID 寫法與時間）：
  created ＝對每張單跑 bash blk_created；
  scan    ＝對每張單跑原本的逐張呼叫（blocker_worked.py worked、blk_closed 的 git log --grep、blocker_backport.py done、
            blocker_taskpr.py done、reply_section | close_marker.py base）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_blocker_facts.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
PY = SCRIPTS / "py" / "blocker_facts.py"
NOW = 1797600000

OLD_CHECKS = r'''
while IFS=$'\t' read -r id tid f c tri; do [ -n "$id" ] || continue
  w=0; BLK_TABS_JSON="$TABS" BLK_PANES_JSON="$PANES" python3 -I "$S/py/blocker_worked.py" --root "$ROOT" worked "$f" <<<"$SLOTS" >/dev/null 2>&1 && w=1
  g=0; if blk_id_ok "$id"; then re=${id//./\\.}; git -C $ROOT log main -1 -E --since="@$(( c - 3600 ))" --grep "(^|[^A-Za-z0-9_-])$re([^A-Za-z0-9_-]|\$)" --format=%h -- "$RS/crates" 2>/dev/null | grep -q . && g=1; fi
  b=0; python3 -I "$S/py/blocker_backport.py" --root "$ROOT" done "$f" "$c" >/dev/null 2>&1 && b=1
  t=0; python3 -I "$S/py/blocker_taskpr.py" --root "$ROOT" done "$f" "$c" >/dev/null 2>&1 && t=1
  m=0; reply_section "$f" | python3 -I "$S/py/close_marker.py" base && m=1
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$id" "$f" "$c" "$w" "$g" "$b" "$t" "$m"; done <<<"$TK"
'''


class BlockerFactsEquiv(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name) / "repo"
        (self.root / "handoff").mkdir(parents=True)
        (self.root / "oh-my-moda" / "crates").mkdir(parents=True)
        self.reg = pathlib.Path(self.tmp.name) / "backports"
        self.reg.write_text("", encoding="utf-8")
        self.git("init", "-q", "-b", "main")
        self.commit("init", NOW - 30 * 86400, "README")

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *a, t=NOW):
        d = f"@{t} +0800"
        e = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t", "GIT_COMMITTER_NAME": "t",
             "GIT_COMMITTER_EMAIL": "t@t", "GIT_AUTHOR_DATE": d, "GIT_COMMITTER_DATE": d}
        return subprocess.run(["git", "-C", str(self.root), *a], check=True, capture_output=True, text=True, env=e).stdout.strip()

    def commit(self, msg, t, rel, text=None, rm=False):
        p = self.root / rel
        if rm:
            p.unlink()
        else:
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(text if text is not None else msg + "\n", encoding="utf-8")
        self.git("add", "-A", t=t)
        self.git("commit", "-q", "-m", msg, t=t)

    def ticket(self, name, text, mtime, commit_at=None):
        p = self.root / "handoff" / name
        if commit_at is not None:
            self.commit(f"handoff: {name}", commit_at, f"handoff/{name}", text)
        else:
            p.write_text(text, encoding="utf-8")
        os.utime(p, (mtime, mtime))
        return str(p)

    def bash(self, body, env=None):
        prog = (f'S="{SCRIPTS}"; . "$S/lib-roles.sh"; ROOT="{self.root}"; HANDOFF_DIR="$ROOT/handoff"; RS=oh-my-moda; '
                f'BACKLOG="$ROOT/backlog.md"; ' + body)
        return subprocess.run(["bash", "-c", prog], capture_output=True, text=True, check=True,
                              env={**os.environ, "BPREG": str(self.reg), **(env or {})}).stdout

    def py(self, *args, stdin="", env=None):
        return subprocess.run([sys.executable, "-I", str(PY), "--root", str(self.root), *args], input=stdin,
                              capture_output=True, text=True, check=True,
                              env={**os.environ, "BPREG": str(self.reg), **(env or {})}).stdout

    def test_created_equal_blk_created(self):
        lim = NOW - 7 * 86400
        # 依時間先後提交（git log --since 遇到早於起點的 commit 即停，時間倒置的情形兩邊同樣處理，另見 test_created_clock_skew）
        c_ = self.ticket("C-swe-1.md", "c\n", NOW - 50, commit_at=NOW - 10 * 86400)        # 視窗前加入、仍在 main → 0
        self.commit("E add", NOW - 9 * 86400, "handoff/E-swe-1.md", "e\n")
        self.commit("F add", NOW - 6 * 86400, "handoff/F-swe-1.md", "f\n")
        self.commit("E rm", NOW - 5 * 86400, "handoff/E-swe-1.md", rm=True)
        self.commit("F rm", NOW - 5 * 86400 + 60, "handoff/F-swe-1.md", rm=True)
        self.commit("F add2", NOW - 4 * 86400, "handoff/F-swe-1.md", "f2\n")
        e_ = self.ticket("E-swe-1.md", "e2\n", NOW - 10, commit_at=NOW - 2 * 86400)        # 視窗前加入、刪掉後重加 → 重加的時間
        fs = [
            self.ticket("A-swe-1.md", "a\n", NOW - 100, commit_at=NOW - 3600),             # 視窗內加入，mtime 較新 → commit 時間
            self.ticket("B-swe-1.md", "b\n", NOW - 7200, commit_at=NOW - 3500),            # mtime 較舊 → mtime
            c_,
            self.ticket("D-swe-1.md", "d\n", NOW - 60),                                    # 未提交 → mtime
            e_,
            str(self.root / "handoff" / "F-swe-1.md"),                                     # 視窗內兩次 A → tail -1＝較舊的
        ]
        os.symlink(self.root / "handoff" / "A-swe-1.md", self.root / "handoff" / "G-swe-1.md")
        fs.append(str(self.root / "handoff" / "G-swe-1.md"))                                 # symlink（stat 不跟隨）
        fs.append(str(self.root / "handoff" / "missing.md"))                                 # 不存在 → 0
        want = self.bash(f'for f in "$@"; do printf "%s\\t%s\\n" "$f" "$(blk_created "$f" {lim})"; done'.replace('"$@"', " ".join(f'"{x}"' for x in fs)))
        self.assertEqual(self.py("created", str(lim), *fs), want)
        got = dict(ln.split("\t") for ln in want.splitlines())
        self.assertEqual(got[fs[0]], str(NOW - 3600))
        self.assertEqual(got[fs[2]], "0")
        self.assertEqual(got[fs[1]], str(NOW - 7200))
        self.assertEqual(got[fs[4]], str(NOW - 2 * 86400))
        self.assertEqual(got[fs[5]], str(NOW - 6 * 86400))

    def test_created_clock_skew(self):
        """main 上 commit 時間倒置（較新的 commit 時間早於視窗起點）：git log 在該處停止，兩邊結果仍相同。"""
        lim = NOW - 7 * 86400
        a = self.ticket("A-swe-1.md", "a\n", NOW, commit_at=NOW - 3600)
        b = self.ticket("B-swe-1.md", "b\n", NOW, commit_at=NOW - 10 * 86400)
        c = self.ticket("C-swe-1.md", "c\n", NOW, commit_at=NOW - 60)
        fs = [a, b, c]
        want = self.bash(f'for f in {" ".join(chr(34) + x + chr(34) for x in fs)}; do printf "%s\\t%s\\n" "$f" "$(blk_created "$f" {lim})"; done')
        self.assertEqual(self.py("created", str(lim), *fs), want)

    def scan_both(self, tk, slots="", tabs='{"result":{"tabs":[]}}', panes='{"result":{"panes":[]}}'):
        env = {"TK": tk, "SLOTS": slots, "TABS": tabs, "PANES": panes}
        old = self.bash(OLD_CHECKS, env=env)
        new = self.py("--rs", "oh-my-moda", "scan", tk, stdin=slots + "\n",
                      env={"BLK_TABS_JSON": tabs, "BLK_PANES_JSON": panes})
        return old, new

    def test_scan_equal_per_ticket_checks(self):
        c = NOW - 2 * 3600
        crates = "oh-my-moda/crates/x.rs"
        self.commit("old SA-21 fix", c - 7200, crates + "3")                   # 早於 c−3600 → 不算
        self.commit("fix(SA-20): body", c - 1800, crates)                     # 在 c−3600 之後 → SA-20 成立
        self.commit("SA-203 only", c, crates + "2")                            # SA-20 不得命中 SA-203
        self.commit("multi\n\nrefs SA-22\nmore", c, crates + "4")              # 內文第二段
        self.commit("SA-23 docs only", c, "docs/x.md")                         # 不在 crates
        self.commit("D-9.1 done", c, crates + "5")                             # ID 含點
        self.commit("D-901 done", c, crates + "6")                             # D-9.1 的 . 不得當萬用字元
        self.commit("SA-24-swe-1x tail", c, crates + "7")                      # 後接 - → 不算 SA-24
        t = {}
        for i in ("SA-20", "SA-203x", "SA-21", "SA-22", "SA-23", "D-9.1", "D-9x1", "SA-24", "bad id!"):
            name = i.replace(" ", "_").replace("!", "") + "-swe-1.md"
            reply = "## Reply\n**Done：** ok\n" if i == "SA-22" else "## Reply\n\n"
            t[i] = self.ticket(name, f"**Task ID:** {i}\n**To:** swe-1\nINTEGRATE-fail-abc1234\n{reply}", c)
        # backport：分支已封存（登記 head＝tip）
        self.git("branch", "SA-30-backport-v0.2.0")
        tip = self.git("rev-parse", "SA-30-backport-v0.2.0")
        self.reg.write_text(f"SA-30-backport-v0.2.0 SA-30 0.2.0 {tip} {tip} -\n", encoding="utf-8")
        t["SA-30"] = self.ticket("SA-30-backport-v0.2.0-swe-2.md", "**Task ID:** SA-30-backport-v0.2.0\n**To:** swe-2\n## Reply\n", c)
        # task PR 紀錄屬本單分支
        self.git("branch", "SA-31-swe-3")
        (self.root / "handoff" / "SA-31-merge-platform.md").write_text("**分支：** SA-31-swe-3\n", encoding="utf-8")
        t["SA-31"] = self.ticket("SA-31-swe-3.md", "**Task ID:** SA-31\n**To:** swe-3\n## Reply\n", c)
        # worked：slots 的派工單 Task ID 相同
        disp = self.ticket("SA-32-swe-9.md", "**Task ID:** SA-32\n**To:** swe-9\n", c)
        t["SA-32"] = self.ticket("SA-32-swe-4.md", "**Task ID:** SA-32\n**To:** swe-4\n## Reply\n**完成：** x\n", c)
        # 含 NUL 的單（close_marker 走原管線）
        p = self.root / "handoff" / "SA-33-swe-5.md"
        p.write_bytes(b"**Task ID:** SA-33\n## Reply\n**Done\0:** x\n**Done:** y\n")
        t["SA-33"] = str(p)
        rows = []
        for i, f in t.items():
            own = i if i != "bad id!" else "bad id!"
            rows.append(f"{own}\t{i}\t{f}\t{c}\t0")
        rows.append("\t\t\t\t")                                                 # 空行（ID 空 → 略過）
        tk = "\n".join(rows)
        slots = f"swe-9\tdev\tSA-32\t?\t2\t0\t0\t{disp}\nswe-8\tdev\tX\t?\t2\t0\t0\t-"
        old, new = self.scan_both(tk, slots)
        self.assertEqual(new, old)
        res = {ln.split("\t")[0]: ln.split("\t")[3:] for ln in new.splitlines()}
        self.assertEqual(res["SA-20"][1], "1")
        self.assertEqual(res["SA-203x"][1], "0")
        self.assertEqual(res["SA-21"][1], "0")
        self.assertEqual(res["SA-22"][1:], ["1", "0", "0", "1"])
        self.assertEqual(res["SA-23"][1], "0")
        self.assertEqual(res["D-9.1"][1], "1")
        self.assertEqual(res["D-9x1"][1], "0")
        self.assertEqual(res["SA-24"][1], "0")
        self.assertEqual(res["SA-30"][2], "1")
        self.assertEqual(res["SA-31"][3], "1")
        self.assertEqual(res["SA-32"][0], "1")
        self.assertEqual(res["SA-32"][4], "1")

    def test_scan_batch_log_failure_falls_back(self):
        """crates 批次 git log 失敗（main 不存在）→ 逐張查詢，結果仍與逐張相同。"""
        f = self.ticket("SA-40-swe-1.md", "**Task ID:** SA-40\n## Reply\n", NOW)
        self.git("branch", "-m", "main", "trunk")
        old, new = self.scan_both(f"SA-40\tSA-40\t{f}\t{NOW}\t0")
        self.assertEqual(new, old)


if __name__ == "__main__":
    unittest.main()

"""scripts/py/release_facts.py 與 lib-release.sh 的 bash 版逐項等價（PUMP-perf 第二階段 2026-12-24：推進器規則 1／1e）。

暫存 repo（main 有任務合併、側分支、rc tag）＋暫存切點紀錄目錄（各種有效／無效紀錄）：
  cuts   ＝對每個紀錄檔跑 bash cut_check 判定有效者，內容＝$(cat 檔)；
  cut    ＝原 bash release_cut 本體（改成一行呼叫 Python 前的版本，照抄在 REF_RELEASE_CUT）；
  merges ＝對每個 sha 跑 bash main_merge。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_release_facts.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
PY = SCRIPTS / "py" / "release_facts.py"
T0 = 1797000000

# 2026-12-24 改寫前的 lib-release.sh release_cut（對照用）
REF_RELEASE_CUT = r'''ref_release_cut() {
  local t b best="" bn=-1 n f v
  for b in $(for t in $(git -C $ROOT for-each-ref --sort=-creatordate --count=20 --format='%(refname:short)' 'refs/tags/v*'); do git -C $ROOT merge-base "$t^{commit}" main 2>/dev/null; done
             for f in "$CUTD"/v*.txt; do [ -f "$f" ] || continue; v=$(basename "$f" .txt); v=${v#v}; cut_check "$v" "$(cat "$f")" >/dev/null && cut_field "$(cat "$f")" main; done); do
    n=$(git -C $ROOT rev-list --count "$b"); [ "$n" -gt "$bn" ] && { best=$b; bn=$n; }
  done; echo "$best"; }
'''


class ReleaseFactsEquiv(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name) / "repo"
        self.cut = pathlib.Path(self.tmp.name) / "cut"
        self.root.mkdir()
        self.cut.mkdir()
        self.n = 0
        self.git("init", "-q", "-b", "main")
        self.c0 = self.commit("init")

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *a, t=None):
        d = f"@{t or T0 + self.n * 60} +0800"
        e = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t", "GIT_COMMITTER_NAME": "t",
             "GIT_COMMITTER_EMAIL": "t@t", "GIT_AUTHOR_DATE": d, "GIT_COMMITTER_DATE": d}
        return subprocess.run(["git", "-C", str(self.root), *a], check=True, capture_output=True, text=True, env=e).stdout.strip()

    def commit(self, msg):
        self.n += 1
        p = self.root / f"f{self.n}.txt"
        p.write_text(msg + "\n", encoding="utf-8")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", msg)
        return self.git("rev-parse", "HEAD")

    def merge_branch(self, name):
        self.git("checkout", "-q", "-b", name)
        self.commit(f"{name} work")
        self.git("checkout", "-q", "main")
        self.n += 1
        self.git("merge", "-q", "--no-ff", "-m", f"Merge pull request #{self.n} from me/{name}", name)
        return self.git("rev-parse", "HEAD")

    def bash(self, body, *args):
        prog = (f'. "{SCRIPTS}/lib-roles.sh"; . "{SCRIPTS}/lib-release.sh"; ROOT="{self.root}"; CUTD="{self.cut}"; '
                + REF_RELEASE_CUT + body)
        return subprocess.run(["bash", "-c", prog, "x", *args], capture_output=True, check=True).stdout

    def py(self, *args):
        return subprocess.run([sys.executable, "-I", str(PY), "--root", str(self.root), *args],
                              capture_output=True, check=True).stdout

    def files(self):
        return sorted(str(p) for p in self.cut.glob("v*.txt"))   # 呼叫端以 "$CUTD"/v*.txt 展開（C 排序與本測試檔名一致）

    def record(self, name, text, mode="w"):
        p = self.cut / name
        if isinstance(text, bytes):
            p.write_bytes(text)
        else:
            p.write_text(text, encoding="utf-8")
        return p

    @staticmethod
    def rec(v, main, when="2026-12-20T18:00:00+08:00", source="release.sh", tasks="SA-1 SA-2", sep=" "):
        return f"#{sep}cut{sep}v{v}\n#{sep}main{sep}{main}\n#{sep}time{sep}{when}\n#{sep}source{sep}{source}\n#{sep}tasks{sep}{tasks}\n"

    def build_records(self):
        m1 = self.merge_branch("SA-1-swe-1")
        m2 = self.merge_branch("SA-2-swe-2")
        self.git("tag", "-a", "v0.2.0-rc.1", "-m", "rc", m1)
        self.git("checkout", "-q", "-b", "side")
        side = self.commit("side only")
        self.git("checkout", "-q", "main")
        m3 = self.merge_branch("SA-3-swe-3")
        future = time.strftime("%Y-%m-%dT%H:%M:%S+00:00", time.gmtime(time.time() + 3600))
        self.record("v0.2.0.txt", self.rec("0.2.0", m1))                                     # 有效
        self.record("v0.3.0.txt", self.rec("0.3.0", m2, tasks="SA-2") + "\n\n")              # 有效（結尾多個換行）
        self.record("v0.4.0.txt", f"#  \tcut v0.4.0 \n# main\t {m3}\n#\ttime  2026-12-20T18:00:00+08:00\n# source release.sh\n# tasks SA-3\n")   # 有效（欄位間空白＋tab）
        self.record("v0.20.0.txt", self.rec("0.20.0", m3, sep=" \t "))                        # # tasks／# source 行不是字面 → 無效
        self.record("v0.5.0.txt", self.rec("0.5.0", m3, when="2026-12-20 18:00:00"))          # 有效（非 ISO，走 date -d）
        self.record("v0.6.0.txt", self.rec("0.6.0", side))                                   # main 不是祖先
        self.record("v0.7.0.txt", self.rec("0.7.1", m2))                                     # # cut 不符
        self.record("v0.8.0.txt", self.rec("0.8.0", m2, when=future))                        # 晚於現在
        self.record("v0.9.0.txt", self.rec("0.9.0", m2, source="hand"))                      # source 不合格
        self.record("v0.10.0.txt", self.rec("0.10.0", m2).replace("# tasks", "# task"))       # 缺 # tasks
        self.record("v0.11.0.txt", self.rec("0.11.0", m2[:39]))                              # main 不是 40 位
        self.record("v0.12.1.txt", self.rec("0.12.1", m2))                                   # 版號不是 X.Y.0
        self.record("v0.13.0.txt", "")                                                       # 空檔
        self.record("v0.14.0.txt", self.rec("0.14.0", m2, when="not a date"))                 # time 解析失敗
        self.record("v0.15.0.txt", self.rec("0.15.0", m3, tasks="SA-3 — 中文"))                # 非 ASCII：Python 不判定 → bash
        self.record("v0.16.0.txt", self.rec("0.16.0", m3).replace("\n", "\r\n"))              # CRLF：Python 不判定 → bash
        self.record("v0.17.0.txt", self.rec("0.17.0", m3).encode() + b"\0\n")                 # 含 NUL：Python 不判定 → bash
        self.record("v0.18.0.txt", self.rec("0.18.0", "f" * 40))                             # 不存在的 commit
        self.record("vbad.txt", self.rec("bad", m2))                                         # 檔名不是版號
        (self.cut / "v0.19.0.txt").mkdir()                                                   # 目錄
        return m1, m2, m3, side

    def test_cuts_equal_bash_cut_check(self):
        self.build_records()
        fs = self.files()
        want = b""
        for f in fs:
            v = os.path.basename(f)[1:-4]
            if not __import__("re").fullmatch(r"[0-9]+\.[0-9]+\.0", v):
                continue
            ok = self.bash('cut_check "$1" "$(cat "$2" 2>/dev/null)" >/dev/null && printf "%s\\0%s\\0" "$1" "$(cat "$2")" || true', v, f)
            want += ok
        got = self.py("cuts", *fs)
        # Python 不判定的紀錄（非 ASCII／CRLF／NUL）不輸出：只能少、不能多；其餘逐筆相同
        undecided = {b"0.15.0", b"0.16.0", b"0.17.0"}
        w = [x for x in want.split(b"\0")]
        pairs_w = {w[i]: w[i + 1] for i in range(0, len(w) - 1, 2)}
        g = got.split(b"\0")
        pairs_g = {g[i]: g[i + 1] for i in range(0, len(g) - 1, 2)}
        self.assertEqual({k: v for k, v in pairs_w.items() if k not in undecided}, pairs_g)
        self.assertEqual(set(pairs_g), {b"0.2.0", b"0.3.0", b"0.4.0", b"0.5.0"})
        self.assertIn(b"0.15.0", pairs_w)   # bash 認為有效 → 由 bash cut_record 判定（不預填）

    def test_cut_equal_ref_release_cut(self):
        m1, m2, m3, side = self.build_records()
        fs = self.files()
        self.assertEqual(self.py("cut", *fs), self.bash("ref_release_cut"))
        # 只剩 tag：最新的 merge-base
        for f in fs:
            p = pathlib.Path(f)
            p.rmdir() if p.is_dir() else p.unlink()
        self.assertEqual(self.py("cut", *[str(self.cut / "v*.txt")]), self.bash("ref_release_cut"))
        self.assertEqual(self.py("cut", str(self.cut / "v*.txt")).decode().strip(), m1)
        # 沒有 tag 也沒有紀錄 → 空行
        self.git("tag", "-d", "v0.2.0-rc.1")
        self.assertEqual(self.py("cut", str(self.cut / "v*.txt")), self.bash("ref_release_cut"))
        self.assertEqual(self.py("cut", str(self.cut / "v*.txt")), b"\n")

    def test_cut_prefers_first_on_tie(self):
        m1 = self.merge_branch("SA-1-swe-1")
        self.git("tag", "-a", "v0.2.0-rc.1", "-m", "rc", m1)
        self.git("tag", "-a", "v0.2.0-rc.2", "-m", "rc", m1)
        self.record("v0.2.0.txt", self.rec("0.2.0", m1))
        fs = self.files()
        self.assertEqual(self.py("cut", *fs), self.bash("ref_release_cut"))

    def test_merges_equal_main_merge(self):
        m1 = self.merge_branch("SA-1-swe-1")
        plain = self.commit("plain")
        self.git("checkout", "-q", "-b", "other")
        self.git("checkout", "-q", "-b", "inner")
        self.commit("inner work")
        self.git("checkout", "-q", "other")
        self.n += 1
        self.git("merge", "-q", "--no-ff", "-m", "side merge", "inner")
        side_merge = self.git("rev-parse", "HEAD")
        self.git("checkout", "-q", "main")
        m2 = self.merge_branch("SA-2-swe-2")
        toks = [m1[:7], f"{m1[:9]}@0.2.0", m2, plain[:12], side_merge[:10], "deadbee", "0000000@0.3.0", m1[:7]]
        want = {}
        for t in toks:
            k = t.rpartition("@")[0] if "@" in t else t
            want[k] = self.bash('main_merge "$1" || true', k).decode().strip()
        got = dict(ln.split("\t") for ln in self.py("merges", *toks).decode().splitlines())
        self.assertEqual(want, got)
        self.assertEqual(got[m1[:7]], m1)
        self.assertEqual(got[plain[:12]], "")
        self.assertEqual(got[side_merge[:10]], "")
        self.assertEqual(len(self.py("merges", *toks).decode().splitlines()), len(want))   # 同一 sha 只一行


if __name__ == "__main__":
    unittest.main()

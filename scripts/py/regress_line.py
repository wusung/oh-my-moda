#!/usr/bin/env -S python3 -I
"""驗收回歸的「同一版號線」判斷（REGRESS-verdict-gate 第 10 點與 rel-triage 2026-12-23 08:28 第 1、2 點）。

起因：最新正式版 v0.6.0 沒有回歸報告時，regress-acceptance.sh 退回「上一份報告」不分版號線：v0.8.0-rc.20 比到
v0.9.0-rc.8，修正只在 v0.9.0 的項目全被列為新失敗；反過來 v0.9.0 比到 v0.8.0 時會漏報。驗收檔「任何位置有
ACCEPTANCE PASS」也把 PM 對 v0.8.0 最新判 FAIL 的 SA-173、SA-221 當成已驗收。「不穩定」若跨線合計，會把
v0.8.0 固定 FAIL、v0.9.0 固定 PASS 的項目當成時好時壞。

版號線＝semver 去掉 -rc.N 的 X.Y.Z。報告的版本：首行「# 驗收回歸 <hash>（<執行檔> <版本>；…」第一個「；」之前最後一個
semver；沒有時看指向該 hash 的 v* tag。報告新舊：main 上該檔最後一次 commit 的順序（git log，新→舊）。

用法（--root 預設本 repo；一律讀 main）：
  regress_line.py base --exclude <hash> [--line X.Y.Z] [--semver <本次 semver>] [--stamp <deployed.json>] [-v]
      印基準報告路徑（oh-my-moda/docs/bootstrap/regress-<hash>.md）：同線中版本小於本次的最新一份（版本高者優先，
      同版本取較新）；同線只有不小於本次的 → 同線最新；同線沒有 → 低於本線的最高線最新一份（新線第一個 rc 比上一條線）；
      再沒有或本線不明 → 全部報告最新一份（舊行為）。沒有報告 → 空輸出。
      --semver 未給時讀 --stamp 的 .semver；--line 未給時由 semver 推得。-v：stderr 列出理由。
  regress_line.py verdict <TaskID> [--line X.Y.Z]
      驗收檔 oh-my-moda/docs/acceptance/<TaskID>.md 的判定行（含 ACCEPTANCE PASS|FAIL；反引號內、PASS/FAIL 並列、
      含「撤回」「失效」的行不算）各歸屬於其上方最近一個帶版本的標題（標題或首行的 semver；沒有 semver 時以 hex hash
      對 v* tag 推版本；有 hash 但推不出 → 版本未知）。適用判定：本線最新；沒有 → 低於本線的最高線最新；沒有 →
      版本未知的最新；再沒有 → 全檔最新。--line 空 → 全檔最新。
      適用判定為 PASS → exit 0 無輸出；否則印一句原因（「<TaskID> 尚未驗收通過」或「<TaskID> 適用 vX.Y.Z 的最新驗收判定為
      ACCEPTANCE FAIL（驗收檔第 N 行），只標 Redo」），exit 1。
  regress_line.py flaky <TaskID> --exclude <hash> --line X.Y.Z [--script <驗收腳本路徑>] [--n N]
      只看同線、且該列「腳本 commit」與 --script 目前在 main 的最後 commit 相同的最近 N 份報告（預設 REGRESS_FLAKY_N，
      再預設 5；本輪 hash 不算；結果 FAIL／TIMEOUT 算 FAIL、PASS 算 PASS，SKIP／不在此版／未列不採計）。只比同一版腳本：
      v0.8.0 的 SA-013 等在 rc.12 前 PASS、rc.15 起 FAIL，是腳本改寫（2f4f76d48 → bbf8c4cbb）造成，不是時好時壞。
      採計 ≥ 2 份、FAIL 與 PASS 都有，且有 PASS 之後又 FAIL（舊→新；只有「先 FAIL 後一路 PASS」是同線 rc 帶入修正，
      不算不穩定，例 v0.9.0 的 SA-060 rc.1 FAIL、rc.2 起 PASS）→ 印「<TaskID> 不穩定：同線 vX.Y.Z、腳本 <commit> 最近 <k> 份報告 FAIL <a>、PASS <b>」
      exit 0；否則（含 --line 空、不足 2 份）exit 1 無輸出，照舊算新失敗。--script 不在 repo 內 → 不比對腳本 commit。
regress-acceptance.sh 一行呼叫各子命令；本檔不寫任何檔案。
"""
import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

BOOT = "oh-my-moda/docs/bootstrap"
ACC = "oh-my-moda/docs/acceptance"
RE_REP = re.compile(rf"{re.escape(BOOT)}/regress-([0-9a-f]{{7,40}})\.md")
RE_SEMVER = re.compile(r"(?<![\d.])v?(\d+)\.(\d+)\.(\d+)(?:-rc\.(\d+))?(?!\d|\.\d)")
RE_TAG = re.compile(r"v(\d+)\.(\d+)\.(\d+)(?:-rc\.(\d+))?")
RE_HEX = re.compile(r"(?<![0-9A-Za-z])(?=[0-9a-f]*[a-f])[0-9a-f]{7,40}(?![0-9A-Za-z])")
RE_VERDICT = re.compile(r"(?<![`\w])ACCEPTANCE (PASS|FAIL)(?![\w/`])")
RE_HEAD = re.compile(r"^#{1,6}\s")
NOT_VERDICT = ("撤回", "失效")


def git(root, *args):
    p = subprocess.run(["git", "-C", str(root), *args], capture_output=True, text=True, errors="replace",
                       timeout=120, check=False)
    return p.stdout if p.returncode == 0 else ""


def key(m):
    """semver match → 排序鍵 (X, Y, Z, rc)；正式版 rc＝無限大（X.Y.Z-rc.N < X.Y.Z）。"""
    return (int(m[0]), int(m[1]), int(m[2]), int(m[3]) if m[3] is not None else float("inf"))


def parse_semver(s):
    m = RE_SEMVER.search(s or "")
    return key(m.groups()) if m else None


def line_of(k):
    return f"{k[0]}.{k[1]}.{k[2]}" if k else ""


def fmt(k):
    return line_of(k) + ("" if k[3] == float("inf") else f"-rc.{k[3]}")


class Tags:
    """v* tag：完整 commit hash → [semver 鍵]（hash 前綴查詢）。"""

    def __init__(self, root):
        self.root, self._map = root, None

    def lookup(self, h):
        if self._map is None:
            self._map = {}
            out = git(self.root, "for-each-ref", "refs/tags/v*", "--format=%(objectname) %(*objectname) %(refname:short)")
            for ln in out.splitlines():
                parts = ln.split()
                if len(parts) < 2:
                    continue
                obj, name = (parts[1], parts[2]) if len(parts) == 3 else (parts[0], parts[1])
                m = RE_TAG.fullmatch(name)
                if m:
                    self._map.setdefault(obj, []).append(key(m.groups()))
        hits = [k for full, ks in self._map.items() if full.startswith(h) for k in ks]
        return max(hits) if hits else None


def reports(root):
    """main 上的回歸報告 [(路徑, hash)]，新→舊（依該檔最後一次 commit 在 git log 的順序）。"""
    present = set(git(root, "ls-tree", "--name-only", "main", f"{BOOT}/").split())
    seen, out = set(), []
    for ln in git(root, "log", "--format=", "--name-only", "main", "--", f"{BOOT}/").splitlines():
        ln = ln.strip()
        m = RE_REP.fullmatch(ln)
        if m and ln in present and ln not in seen:
            seen.add(ln)
            out.append((ln, m.group(1)))
    return out


def report_version(root, path, h, tags):
    """報告對應部署的 semver 鍵：首行第一個「；」之前最後一個 semver，否則 tag。"""
    first = git(root, "show", f"main:{path}").split("\n", 1)[0]
    head = first.split("；", 1)[0]
    found = [key(m.groups()) for m in RE_SEMVER.finditer(head)]
    return found[-1] if found else tags.lookup(h)


def same_hash(a, b):
    return bool(a and b) and (a.startswith(b) or b.startswith(a))


def pick_base(root, exclude="", line="", cur=None, explain=None):
    tags = Tags(root)
    reps = [(i, p, report_version(root, p, h, tags))
            for i, (p, h) in enumerate(r for r in reports(root) if not same_hash(r[1], exclude))]
    if not reps:
        return ""
    if line:
        same = [s for s in reps if line_of(s[2]) == line]
        older = [s for s in same if cur is None or s[2] < cur]
        if older:
            _, p, v = max(older, key=lambda s: (s[2], -s[0]))
            explain and explain(f"同線 v{line} 版本小於本次的最新一份：{fmt(v)}（{p}）")
            return p
        if same:
            explain and explain(f"同線 v{line} 沒有更早的版本，取同線最新：{fmt(same[0][2])}（{same[0][1]}）")
            return same[0][1]
        lower = [s for s in reps if s[2] and ver_key(line_of(s[2])) < ver_key(line)]
        if lower:
            top = max(ver_key(line_of(s[2])) for s in lower)
            _, p, v = next(s for s in lower if ver_key(line_of(s[2])) == top)
            explain and explain(f"同線 v{line} 沒有回歸報告，取低於本線的最高線 v{line_of(v)} 最新一份：{fmt(v)}（{p}）")
            return p
        explain and explain(f"同線 v{line} 與較低的線都沒有回歸報告，退回全部報告最新一份")
    explain and explain(f"全部報告最新一份：{reps[0][1]}")
    return reps[0][1]


def verdicts(text, tags):
    """[(行號, PASS|FAIL, 版號線或 None)]。"""
    out, ctx = [], None
    for no, ln in enumerate(text.splitlines(), 1):
        if no == 1 or RE_HEAD.match(ln):
            v = parse_semver(ln)
            if v is None:
                hexes = RE_HEX.findall(ln)
                if hexes:
                    v = next((t for t in (tags.lookup(x) for x in hexes) if t), None)
                    ctx = line_of(v) or None
            else:
                ctx = line_of(v)
        if any(w in ln for w in NOT_VERDICT):
            continue
        found = RE_VERDICT.findall(ln)
        if found:
            out.append((no, found[-1], ctx))
    return out


def ver_key(line):
    return tuple(int(x) for x in line.split("."))


def applicable(vs, line):
    if not vs:
        return None
    if line:
        same = [v for v in vs if v[2] == line]
        if same:
            return same[-1]
        lower = [v for v in vs if v[2] and ver_key(v[2]) < ver_key(line)]
        if lower:
            top = max(ver_key(v[2]) for v in lower)
            return [v for v in lower if ver_key(v[2]) == top][-1]
        unknown = [v for v in vs if v[2] is None]
        if unknown:
            return unknown[-1]
    return vs[-1]


def verdict(root, tid, line=""):
    """→ (是否 PASS, 原因句)。"""
    text = git(root, "show", f"main:{ACC}/{tid}.md")
    v = applicable(verdicts(text, Tags(root)), line)
    if v is None:
        return False, f"{tid} 尚未驗收通過"
    no, res, ctx = v
    if res == "PASS":
        return True, ""
    if line and ctx == line:
        scope = f"v{line} "
    elif line:
        scope = f"v{line}（依 v{ctx} 的判定）" if ctx else f"v{line}（依版本未知的判定）"
    else:
        scope = "本次部署"
    return False, f"{tid} 適用 {scope}的最新驗收判定為 ACCEPTANCE FAIL（驗收檔第 {no} 行），只標 Redo"


def row_of(text, tid):
    """表格列 `| <TaskID> | <結果> | … | <腳本 commit> |` → (結果, 腳本 commit)；沒有 → (None, "")。"""
    for ln in text.splitlines():
        if ln.startswith("|"):
            cells = [c.strip() for c in ln.strip().strip("|").split("|")]
            if len(cells) >= 2 and cells[0] == tid:
                return cells[1], (cells[6] if len(cells) >= 7 else "")
    return None, ""


def script_commit(root, script):
    """驗收腳本在 main 上最後一次 commit（完整 hash）；不在 repo 內或沒有紀錄 → 空字串。"""
    if not script:
        return ""
    try:
        rel = Path(script).resolve().relative_to(Path(root).resolve())
    except ValueError:
        return ""
    return git(root, "log", "-1", "--format=%H", "main", "--", str(rel)).strip()


def flaky(root, tid, exclude, line, n, commit=""):
    """→ (FAIL 數, PASS 數, 採計份數, 是否有 PASS 之後又 FAIL)：同線最近 n 份報告；commit 非空時只採計腳本 commit 相同的列。"""
    tags, seq = Tags(root), []
    for p, h in reports(root):
        if same_hash(h, exclude) or line_of(report_version(root, p, h, tags)) != line:
            continue
        r, c = row_of(git(root, "show", f"main:{p}"), tid)
        if r is None or (commit and not same_hash(c, commit)):
            continue
        if r not in ("FAIL", "TIMEOUT", "PASS"):
            continue
        seq.append(r == "PASS")
        if len(seq) >= n:
            break
    old_to_new = seq[::-1]
    relapse = any(not x for i, x in enumerate(old_to_new) if any(old_to_new[:i]))
    return seq.count(False), seq.count(True), len(seq), relapse


def stamp_semver(path):
    try:
        return json.loads(Path(path).read_text(encoding="utf-8")).get("semver") or ""
    except (OSError, ValueError, AttributeError):
        return ""


def main(argv=None):
    ap = argparse.ArgumentParser(prog="regress_line.py")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parents[2]))
    sub = ap.add_subparsers(dest="cmd", required=True)
    b = sub.add_parser("base")
    b.add_argument("--exclude", default="")
    b.add_argument("--line", default="")
    b.add_argument("--semver", default="")
    b.add_argument("--stamp", default="")
    b.add_argument("-v", action="store_true")
    v = sub.add_parser("verdict")
    v.add_argument("tid")
    v.add_argument("--line", default="")
    f = sub.add_parser("flaky")
    f.add_argument("tid")
    f.add_argument("--exclude", default="")
    f.add_argument("--line", default="")
    f.add_argument("--n", type=int, default=0)
    f.add_argument("--script", default="")
    a = ap.parse_args(argv)
    root = Path(a.root)
    if a.cmd == "base":
        cur = parse_semver(a.semver or (stamp_semver(a.stamp) if a.stamp else ""))
        line = a.line or line_of(cur)
        explain = (lambda s: print(s, file=sys.stderr)) if a.v else None
        p = pick_base(root, a.exclude, line, cur, explain)
        if p:
            print(p)
        return 0
    if a.cmd == "verdict":
        ok, why = verdict(root, a.tid, a.line)
        if not ok:
            print(why)
        return 0 if ok else 1
    try:
        n = a.n or int(os.environ.get("REGRESS_FLAKY_N") or 5)
    except ValueError:
        n = 5
    if n <= 0 or not a.line:
        return 1
    commit = script_commit(root, a.script)
    fl, ps, k, relapse = flaky(root, a.tid, a.exclude, a.line, n, commit)
    if k >= 2 and fl and ps and relapse:
        same = f"、腳本 {commit[:9]} " if commit else " "
        print(f"{a.tid} 不穩定：同線 v{a.line}{same}最近 {k} 份報告 FAIL {fl}、PASS {ps}")
        return 0
    return 1


if __name__ == "__main__":
    sys.exit(main())

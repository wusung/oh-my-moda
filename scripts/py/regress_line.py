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
      採計 ≥ 2 份、PASS／FAIL 至少交替兩次（例 PASS→FAIL→PASS；只換一次是同線 rc 帶入修正或真的退步，不算不穩定，
      例 v0.9.0 的 SA-060 rc.1 FAIL、rc.2 起 PASS）→ 印「<TaskID> 不穩定：同線 vX.Y.Z、腳本 <commit> 最近 <k> 份報告 FAIL <a>、PASS <b>」
      exit 0；否則（含 --line 空、不足 2 份）exit 1 無輸出，照舊算新失敗。--script 不在 repo 內 → 不比對腳本 commit。
  regress_line.py regressed <TaskID> --base <基準報告路徑> --exclude <hash> [--line X.Y.Z] [--stamp <deployed.json>|--semver <v>]
                  [--script <驗收腳本路徑>]
      基準報告該列為 FAIL／TIMEOUT 時再查一步（rel-triage 2026-12-23 09:10）：同線版本小於本次的任一份報告、同一版腳本
      曾 PASS → 印「<TaskID> 基準報告為 FAIL，但同線 vX.Y.Z 先前的 <版本>（<報告>）同一版腳本 <commit> 曾 PASS，仍算新失敗」
      exit 0（sh 算新失敗）；同線最近 N 份時好時壞、沒有 PASS、基準不是 FAIL、本線不明 → exit 1 無輸出（走原本判斷）。
      補兩個漏報：①較低正式版的報告當基準（v0.8.0 正式版＝f6c832a19 的報告 FAIL 的項目，v0.9.0 真壞會被當既有）；
      ②同線 rc.N 新出現的 FAIL 沒修，rc.N+1 以 rc.N 為基準就不算新（審查 C4）。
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


def norm_line(s):
    """--line 正規化為 X.Y.Z（main 版號 0.12.0-main.g<sha9> → 0.12.0；2026-12-25，PR #818 review）：驗收檔的版本線不帶後綴。"""
    k = parse_semver(s)
    return line_of(k) if k else s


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


def main_mode(semver):
    """main 部署（2026-12-25 不再管理版本）：版本欄位只是 hash 標記（X.Y.Z-main.g<sha9>，X.Y.Z 為固定佔位），
    回歸判定一律以 commit 祖先關係比對，不排序版號、不分版本線。"""
    return "-main.g" in (semver or "")


def is_anc(root, a, b):
    """a 是 b 的祖先（且不同）。"""
    if not a or not b or same_hash(a, b):
        return False
    return subprocess.run(["git", "-C", str(root), "merge-base", "--is-ancestor", a, b],
                          capture_output=True, check=False).returncode == 0


def same_hash(a, b):
    return bool(a and b) and (a.startswith(b) or b.startswith(a))


def pick_base_main(root, exclude, cur_h, explain=None):
    """main 模式：最新一份「commit 是 cur_h 祖先」的報告（報告由新到舊排列）；沒有 → ""。"""
    for p, h in reports(root):
        if same_hash(h, exclude) or not is_anc(root, h, cur_h):
            continue
        explain and explain(f"main 基準：祖先 {h[:9]} 的最新報告（{p}）")
        return p
    return ""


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
    # 去掉 -rc.N／-main.g<sha9> 等後綴，只比 X.Y.Z 主線（main 版號 0.12.0-main.g… 不得讓 int() 拋例外吞掉驗收回歸）
    return tuple(int(x) for x in line.split("-")[0].split("."))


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
    """→ (是否 PASS, 原因句)。line 空（含 main 部署）→ 檔案中最新一段判定（後寫者為準）。"""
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


def same_line_rows(root, tid, exclude, line, commit="", cur=None, cur_h=None):
    """同線報告中 tid 的列，新→舊 [(路徑, 版本鍵, 結果)]；只取 PASS／FAIL／TIMEOUT，commit 非空時只取腳本 commit 相同的列，
    cur 非 None 時只取版本小於 cur 的報告；本輪 hash（exclude）不算。"""
    tags, out = Tags(root), []
    for p, h in reports(root):
        if same_hash(h, exclude):
            continue
        if cur_h is not None:   # main 模式：祖先關係，不看版本
            if not is_anc(root, h, cur_h):
                continue
            v = None
        else:
            v = report_version(root, p, h, tags)
            if line_of(v) != line or (cur is not None and not v < cur):
                continue
        r, c = row_of(git(root, "show", f"main:{p}"), tid)
        if r in ("FAIL", "TIMEOUT", "PASS") and not (commit and not same_hash(c, commit)):
            out.append((p, v, r))
    return out


def oscillates(results):
    """新→舊的結果序列，PASS／FAIL 交替至少兩次（例 PASS→FAIL→PASS、FAIL→PASS→FAIL）才算時好時壞。
    只換一次的是修正（FAIL→PASS）或退步（PASS→FAIL），不是不穩定。"""
    seq = [r == "PASS" for r in results]
    return sum(1 for a, b in zip(seq, seq[1:]) if a != b) >= 2


def flaky(root, tid, exclude, line, n, commit="", cur_h=None):
    """→ (FAIL 數, PASS 數, 採計份數, 是否時好時壞)：同線最近 n 份報告；commit 非空時只採計腳本 commit 相同的列。"""
    res = [r for _, _, r in same_line_rows(root, tid, exclude, line, commit, cur_h=cur_h)[:n]]
    return sum(r != "PASS" for r in res), res.count("PASS"), len(res), oscillates(res)


def regressed(root, tid, base, exclude, line, commit, cur, n, cur_h=None):
    """基準報告該列為 FAIL／TIMEOUT，但同線先前（版本小於本次）同一版腳本曾 PASS → 原因句；否則 None。
    同線最近 n 份時好時壞 → None（照舊算既有失敗）。"""
    if not base or (not line and cur_h is None):
        return None
    r, _ = row_of(git(root, "show", f"main:{base}"), tid)
    if r not in ("FAIL", "TIMEOUT"):
        return None
    rows = same_line_rows(root, tid, exclude, line, commit, cur, cur_h=cur_h)
    if oscillates([x for _, _, x in rows[:n]]):
        return None
    hit = next(((p, v) for p, v, x in rows if x == "PASS"), None)
    if hit is None:
        return None
    same = f"同一版腳本 {commit[:9]} " if commit else ""
    where = f"同線 v{line} 先前的 {fmt(hit[1])}" if hit[1] is not None else "祖先 commit 的報告"
    return (f"{tid} 基準報告為 {r}，但{where}（{hit[0].rsplit('/', 1)[-1]}）{same}曾 PASS"
            "，仍算新失敗")


def stamp_hash(path):
    try:
        return json.loads(Path(path).read_text(encoding="utf-8")).get("hash") or ""
    except (OSError, ValueError, AttributeError):
        return ""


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
    f.add_argument("--stamp", default="")
    g = sub.add_parser("regressed")
    g.add_argument("tid")
    for o in ("--base", "--exclude", "--line", "--stamp", "--semver", "--script"):
        g.add_argument(o, default="")
    a = ap.parse_args(argv)
    main_line = main_mode(a.line)   # verdict：main 部署不走版本線選判定（2026-12-25 PR #818 review）
    a.line = norm_line(a.line)   # 四個子命令共用：main 版號的 --line 與驗收檔的版本線比對
    root = Path(a.root)
    # main 模式（2026-12-25 不再管理版本）：只用 stamp 的 hash 與 commit 祖先關係，不看版號與版本線
    st = getattr(a, "stamp", "")
    sv = getattr(a, "semver", "") or (stamp_semver(st) if st else "")
    cur_h = stamp_hash(st) if (st and main_mode(sv)) else None
    if a.cmd == "base":
        cur = parse_semver(sv)
        line = a.line or line_of(cur)
        explain = (lambda s: print(s, file=sys.stderr)) if a.v else None
        if cur_h:
            p = pick_base_main(root, a.exclude, cur_h, explain)
        else:
            p = pick_base(root, a.exclude, line, cur, explain)
        if p:
            print(p)
        return 0
    if a.cmd == "verdict":
        ok, why = verdict(root, a.tid, "" if main_line else a.line)
        if not ok:
            print(why)
        return 0 if ok else 1
    try:
        n = getattr(a, "n", 0) or int(os.environ.get("REGRESS_FLAKY_N") or 5)
    except ValueError:
        n = 5
    commit = script_commit(root, a.script)
    if a.cmd == "regressed":
        cur = parse_semver(sv)
        why = regressed(root, a.tid, a.base, a.exclude, "" if cur_h else (a.line or line_of(cur)), commit, cur,
                        max(n, 1), cur_h=cur_h)
        if why:
            print(why)
        return 0 if why else 1
    if n <= 0 or not (a.line or cur_h):
        return 1
    fl, ps, k, osc = flaky(root, a.tid, a.exclude, "" if cur_h else a.line, n, commit, cur_h=cur_h)
    if k >= 2 and fl and ps and osc:
        same = f"、腳本 {commit[:9]} " if commit else " "
        where = f"同線 v{a.line}" if not cur_h else f"祖先 {cur_h[:9]} 之前"
        print(f"{a.tid} 不穩定：{where}{same}最近 {k} 份報告 FAIL {fl}、PASS {ps}")
        return 0
    return 1


if __name__ == "__main__":
    sys.exit(main())

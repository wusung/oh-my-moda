#!/usr/bin/env -S python3 -I
"""待正式線套用後內容與基底 rc 相同 → 不出 rc（RELEASE-empty-rc，2026-12-23）。

起因：v0.8.0 的修正先 backport 進 rc.17，再以 RELEASE-v0.8.0-* PR 送 main；合入後 release.sh 又 cherry-pick
回本線（空 commit），出了一版 tree 與 rc.17 完全相同的 rc.18，回歸與驗收判定全部要重來。

用法（release.sh 一行呼叫）：
  rc_same_tree.py absorb --wt <出版 worktree> --base <基底 rc commit> --tag <基底 rc tag> --mani <合併清單目錄> --ledger <登記檔>
                         [--cut <切點 main commit>] [--ids <本線任務>] [--report <基底 rc 報告 docs/releases/<tag>.md>]
      stdin：「m <main 合併> <承載 commit>」（套用後的合併清單 NEWM）、「p <PICKS 項>」（merge … 或 branch <分支> <鍵> <head> …）、
      「t <main 合併> <TaskID>」（release.sh TASKMERGES）。
      worktree HEAD 的 tree ＝ 基底的 tree（且 HEAD ≠ 基底）→ 改寫 <mani>/<tag>.txt 為套用後的合併清單，採用的 backport 分支
      記「<基底> <分支> <head>」到登記檔；印一行說明，exit 0。tree 不同 → exit 1（照常出 rc）；錯誤 → exit 2（照常出 rc）。
      承載（合併清單第二欄＝release.sh 之後 revert 的對象）：這輪產生、即將丟棄的承載 commit 不可留，也不可記成基底 rc commit
      （PR #645 review：基底 rc commit 是該 rc 最後套用的那一項，revert 它會靜默拿掉別的修正）。改記基底歷史（<切點>..<基底> 第一父鏈）中
      first-parent diff 的 patch-id 與該 main 合併相同、且沒被 revert 的唯一 commit（例：先修本線的 backport 合併）；
      找不到或不唯一 → 記 `same-tree:<基底>`（MARK），之後要 revert 時由 norevert FAIL 交 triage。
      新記入、屬本線（--ids）的任務補進 <report> 的「- 任務：」並在檔尾加一行說明（release.sh 負責 commit）。
  rc_same_tree.py absorbed --root <repo> --ledger <登記檔> --base <本線基底 commit> --head <backport head>
      登記檔有該 head、且登記時的基底是目前基底（或其祖先）→ exit 0（release.sh 不再合併該 backport）；否則 exit 1。
  rc_same_tree.py norevert --ver <版號>
      stdin＝release.sh 的 REVS 行「<承載> <標籤> <main 合併> <原因>」。承載是 MARK 的項目印一段 BPERR 說明（release.sh 出版 FAIL 交
      triage：以 backport 取代該 revert；舊的同名 backport 分支仍在時先由 lead 刪除分支與 worktree），沒有就不印。
  rc_same_tree.py unknown
      stdin＝REVS 行；原樣印承載是 MARK 的行（release.sh line_state 的 NOREVS：不是 commit，REVS 排序時會被濾掉）。
  rc_same_tree.py revs-wait --ver <版號>
      stdin＝「R <REVS 行>」與「U <NOREVS 行>」。印 promote_check WAIT 的「含…」內容（沒有要拿掉的＝空）：計畫排除的任務、
      main 已 revert 的合併、承載不明須以 backport 取代 revert 的合併（PR #645 review 第 2 輪：出版 FAIL 不擋 --promote）。
"""
import argparse
import datetime
import os
import re
import subprocess
import sys
import tempfile


def git(repo, *args, check=True):
    p = subprocess.run(["git", "-C", repo, *args], capture_output=True, text=True, timeout=120, check=False)
    if check and p.returncode != 0:
        raise RuntimeError(f"git {' '.join(args[:2])}：{p.stderr.strip()[:200]}")
    return p


MARK = "same-tree:"
REVERTS = re.compile(r"This reverts commit ([0-9a-f]{7,40})")


def parse_stdin(text):
    newm, branches, n, tasks = {}, [], 0, {}
    for ln in text.splitlines():
        f = ln.split()
        if len(f) >= 3 and f[0] == "m":
            newm[f[1]] = f[2]
        elif len(f) >= 3 and f[0] == "t":
            tasks[f[1]] = f[2]
        elif len(f) >= 2 and f[0] == "p":
            n += 1
            if f[1] == "branch" and len(f) >= 5:
                branches.append((f[2], f[4]))
    return newm, branches, n, tasks


def write_atomic(path, text):
    d = os.path.dirname(path)
    os.makedirs(d, exist_ok=True)
    fd, tmp = tempfile.mkstemp(dir=d, prefix=".tmp-")
    with os.fdopen(fd, "w", encoding="utf-8") as fh:
        fh.write(text)
    os.replace(tmp, path)


def patch_ids(repo, log_text):
    p = subprocess.run(["git", "-C", repo, "patch-id", "--stable"], input=log_text, capture_output=True, text=True,
                       timeout=120, check=False)
    return [ln.split() for ln in p.stdout.splitlines() if len(ln.split()) == 2] if p.returncode == 0 else []


def carrier_index(repo, cut, base):
    """基底歷史（<切點>..<基底> 第一父鏈）→ {patch-id: [沒被 revert 的 commit…]}。"""
    log = git(repo, "log", "--first-parent", "--diff-merges=first-parent", "-p", f"{cut}..{base}").stdout
    msgs = git(repo, "log", "--first-parent", "--format=%B", f"{cut}..{base}").stdout
    reverted = REVERTS.findall(msgs)
    idx = {}
    for pid, c in patch_ids(repo, log):
        if not any(c.startswith(r) for r in reverted):
            idx.setdefault(pid, []).append(c)
    return idx


def real_carrier(repo, idx, merge):
    """main 合併的 first-parent diff 在基底歷史中唯一對應的 commit；沒有／不唯一 → None。"""
    d = git(repo, "diff", f"{merge}^1", merge, check=False)
    if d.returncode != 0 or not d.stdout.strip():
        return None
    got = patch_ids(repo, d.stdout)
    hits = idx.get(got[0][0], []) if got else []
    return hits[0] if len(hits) == 1 else None


def add_tasks(report, ids, tag, when):
    """report 的「- 任務：」補上 ids（已有的不重複；「無」換掉），檔尾加一行說明 → 實際補上的 ID。"""
    try:
        with open(report, encoding="utf-8") as fh:
            lines = fh.read().split("\n")
    except OSError:
        return []
    for i, ln in enumerate(lines):
        if ln.startswith("- 任務："):
            body, sep, rest = ln[len("- 任務："):].partition("（")   # 括號註記（rc_field 會截掉）留在尾端
            have = [] if body.split() == ["無"] else body.split()
            new = [t for t in ids if t not in have]
            if not new:
                return []
            lines[i] = "- 任務：" + " ".join(have + new) + sep + rest
            text = "\n".join(lines).rstrip("\n") + "\n"
            text += (f"\n- 內容相同記入（{when}，release.sh）：任務 {' '.join(new)} 的合併內容已含在 {tag}，"
                     f"未另出 rc；補進上方「- 任務：」（RELEASE-empty-rc）\n")
            write_atomic(report, text)
            return new
    return []


def absorb(a, stdin_text):
    head = git(a.wt, "rev-parse", "HEAD").stdout.strip()
    if head == a.base:
        return 1, ""
    t_head = git(a.wt, "rev-parse", "HEAD^{tree}").stdout.strip()
    t_base = git(a.wt, "rev-parse", f"{a.base}^{{tree}}").stdout.strip()
    if not t_head or t_head != t_base:
        return 1, ""
    newm, branches, n, tasks = parse_stdin(stdin_text)
    fresh = set(git(a.wt, "rev-list", f"{a.base}..{head}").stdout.split())
    cut = a.cut or git(a.wt, "merge-base", a.base, "main").stdout.strip()
    idx = carrier_index(a.wt, cut, a.base) if any(car in fresh for car in newm.values()) else {}
    added = []
    old = {}
    mf = os.path.join(a.mani, f"{a.tag}.txt")
    try:
        with open(mf, encoding="utf-8") as fh:
            for ln in fh:
                f = ln.split()
                if len(f) >= 2:
                    old[f[0]] = f[1]
    except OSError:
        pass
    out, marked = {}, []
    for c, car in newm.items():
        if car in fresh:
            car = real_carrier(a.wt, idx, c) or MARK + a.base
            if car.startswith(MARK):
                marked.append(c)
        out[c] = car
        if c not in old:
            added.append(c)
    write_atomic(mf, "".join(f"{c} {out[c]}\n" for c in sorted(out)))
    if branches:
        os.makedirs(os.path.dirname(a.ledger) or ".", exist_ok=True)
        with open(a.ledger, "a", encoding="utf-8") as fh:
            for br, h in branches:
                fh.write(f"{a.base} {br} {h}\n")
    ids = (a.ids or "").split()
    own = sorted({tasks[c] for c in added if tasks.get(c) in ids})
    filled = add_tasks(a.report, own, a.tag, datetime.datetime.now().strftime("%F %T")) if a.report and own else []
    what = []
    if added:
        what.append("合併 " + " ".join(c[:7] for c in sorted(added)))
    if branches:
        what.append("backport " + " ".join(br for br, _ in branches))
    if marked:
        what.append("承載不明（之後要 revert 會 FAIL 交 triage）：" + " ".join(c[:7] for c in sorted(marked)))
    if filled:
        what.append("報告任務欄補 " + " ".join(filled))
    msg = (f"內容相同，不出 rc（套用 {n} 項後 tree 與 {a.tag} 相同；不推、不打 tag，分支留在 {a.tag}；"
           f"記為已含在 {a.tag}：{'、'.join(what) or '無新增合併'}）")
    return 0, msg


def absorbed(a):
    try:
        with open(a.ledger, encoding="utf-8") as fh:
            rows = [ln.split() for ln in fh]
    except OSError:
        return 1
    for r in rows:
        if len(r) >= 3 and r[2] == a.head:
            if r[0] == a.base or git(a.root, "merge-base", "--is-ancestor", r[0], a.base, check=False).returncode == 0:
                return 0
    return 1


def norevert(a, stdin_text):
    out = []
    for ln in stdin_text.splitlines():
        f = ln.split(None, 3)
        if len(f) >= 3 and f[0].startswith(MARK):
            why = f[3] if len(f) > 3 else ""
            out.append(f"{f[1]} 的合併 {f[2][:12]}（{why}）要 revert，但它是在 {f[0][len(MARK):][:7]} 內容相同時記為已含、"
                       f"找不到帶入它的 commit（不拿基底 rc commit 代替）；請以 backport 取代："
                       f"backport-register.sh {f[2][:12]} {a.ver}（分支 {f[2][:12]}-backport-v{a.ver}——改以 TaskID 登記則 "
                       f"{f[1]}-backport-v{a.ver}——已存在時，先由 lead 刪除舊分支與 worktree 再登記），"
                       f"swe 在分支上做好 revert（內容不在本線則空 commit）後 --seal；")
    return "".join(out)


def unknown(stdin_text):
    return "".join(ln + "\n" for ln in stdin_text.splitlines() if ln.split(None, 1)[:1] and ln.split(None, 1)[0].startswith(MARK))


def revs_wait(a, stdin_text):
    ex, mr, un = set(), set(), []
    for ln in stdin_text.splitlines():
        tag, f = ln[:1], ln[2:].split(None, 3)
        if tag == "R" and len(f) >= 4:
            (ex if f[3] == "計畫排除" else mr).add(f[1])
        elif tag == "U" and len(f) >= 3:
            un.append(f"{f[1]} {f[2][:12]}（{f[3] if len(f) > 3 else ''}）")
    parts = []
    if ex:
        parts.append(f"計畫排除的任務（{' '.join(sorted(ex))}）")
    if mr:
        parts.append(f"main 已 revert 的合併（{' '.join(sorted(mr))}）")
    if un:
        parts.append(f"承載不明、須以 backport 取代 revert 的合併（{'、'.join(un)}；backport-register.sh <main 合併 sha12> {a.ver}）")
    p = "與".join(parts)
    return (" " + p if p.startswith("main") else p) + ("\n" if p else "")


def main(argv):
    ap = argparse.ArgumentParser(prog="rc_same_tree.py")
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("absorb")
    for k in ("--wt", "--base", "--tag", "--mani", "--ledger"):
        p.add_argument(k, required=True)
    for k in ("--cut", "--ids", "--report"):
        p.add_argument(k, default="")
    q = sub.add_parser("absorbed")
    for k in ("--root", "--ledger", "--base", "--head"):
        q.add_argument(k, required=True)
    r = sub.add_parser("norevert")
    r.add_argument("--ver", required=True)
    sub.add_parser("unknown")
    w = sub.add_parser("revs-wait")
    w.add_argument("--ver", required=True)
    a = ap.parse_args(argv)
    try:
        if a.cmd == "absorbed":
            return absorbed(a)
        if a.cmd in ("norevert", "unknown", "revs-wait"):
            t = sys.stdin.read()
            sys.stdout.write(norevert(a, t) if a.cmd == "norevert" else unknown(t) if a.cmd == "unknown" else revs_wait(a, t))
            return 0
        text = sys.stdin.read()   # 先讀完 stdin：tree 不同時提早結束也不讓上游 SIGPIPE
        rc, msg = absorb(a, text)
    except (RuntimeError, OSError, subprocess.TimeoutExpired) as e:
        print(f"rc_same_tree：{e}", file=sys.stderr)
        return 2
    if msg:
        print(msg)
    return rc


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

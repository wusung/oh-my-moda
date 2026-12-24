#!/usr/bin/env -S python3 -I
"""wt-cleanup.sh 的 SWEOMMD 類別：`oh-my-moda-wt/*-swe-ommd` 試跑 worktree 保留上限與清理。由 scripts/wt-cleanup.sh 呼叫。

決定：lead 2026-12-20（handoff/SWE-OMMD-WT-CLEANUP-coordinator.md；產品原則：swe-ommd 只是試跑，成果不進系統——使用者 2026-12-06）。
規則正本：.claude/skills/oh-my-moda-workflow/reference/lifecycle.md §7。
範圍：WT 目錄的直接子目錄、名稱以 -swe-ommd 結尾、git worktree list 有登記且不是 prunable（prunable 與不在 list 的目錄仍由 wt-cleanup.sh 的 ORPHAN 處理）。
動作（每個 worktree 一個，依序判定）：
  SKIP    名稱不是 ^[A-Za-z0-9._-]+$ → 不處理
  KEEP    swe-ommd tab（herdr tab label swe-ommd）任一 pane 的 cwd 在其中
  EXEMPT  其他 herdr pane 或任何行程的 cwd 在其中；分支有開著的 PR
  KEEP    其餘依「最後修改」由新到舊的前 2 個（KEEP_RECENT）
  BACKUP  其餘、有未提交改動／未追蹤檔或 HEAD 領先 main → 先備份到 handoff/backup/swe-ommd/<名稱>/（已有內容則 <名稱>.<epoch>/）：
          diff.patch（git diff --binary）、diff-cached.patch（git diff --cached --binary）、untracked.txt（未追蹤檔清單）、
          untracked.tar（未追蹤檔內容，合計 ≤ UNTRACKED_MAX；超過則不清）、format-patch/（git format-patch main..HEAD）、meta.txt
          → git worktree remove --force ＋ git branch -D（分支名以 -swe-ommd 結尾才刪）
  REMOVE  其餘、乾淨且沒有自己的 commit → git worktree remove（不加 --force）＋ git branch -D
          （git status 失敗 → SKIP）
「最後修改」與 wt-cleanup.sh 相同：max(HEAD commit 時間、worktree reflog 最後一筆時間戳、target/ 與 .git 以外檔案 mtime)。
--apply：herdr 或 gh 查詢失敗就拒絕；每個動作前重新收集事實並重查本 worktree（使用中、PR、最後修改是否晚於保留門檻、是否有改動），
  改動狀態以動作當下為準決定是否備份；備份任一步失敗就 SKIP 不刪。
輸出：每個 worktree 一行 `SWEOMMD <路徑> <分支> <大小> <動作> <理由>`；--apply 動作行 `DO …`／`SKIP <路徑> <理由>`；
  最後一行 dry-run：`SWEOMMD-TOTAL keep=<n> exempt=<n> backup=<n> remove=<n> skip=<n> freed=<GB>GB`
           --apply：`SWEOMMD-DONE removed=<n> backup=<n> skipped=<n>`（skipped>0 exit 1）| `SWEOMMD FAIL <原因>`（exit 1）
用法：wt_sweommd.py --root <主 repo> --wtd <worktree 上層目錄> [--now <epoch>] [--apply]
"""
import argparse
import json
import os
import re
import subprocess
import sys
import tarfile
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import proc_guard as PG  # noqa: E402

NAME_RE = re.compile(r"^[A-Za-z0-9._-]+$")
BRANCH_RE = re.compile(r"^[A-Za-z0-9._/-]+-swe-ommd$")
SUFFIX = "-swe-ommd"
TAB_LABEL = "swe-ommd"
KEEP_RECENT = 2
UNTRACKED_MAX = 100 * 1024 * 1024
GIT_ENV = {**os.environ, "GIT_OPTIONAL_LOCKS": "0"}


def run(cmd, cwd=None, timeout=120):
    try:
        return subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=timeout, env=GIT_ENV)
    except (OSError, subprocess.TimeoutExpired) as e:
        return subprocess.CompletedProcess(cmd, 127, "", str(e))


def git(path, *a):
    return run(["git", "-C", str(path), *a])


class Facts:
    """herdr pane cwd（含 swe-ommd tab 的）、行程 cwd、讀不到 cwd／exe 的同使用者行程（proc_guard）、開著 PR 的分支；err 非空＝查詢失敗。"""

    def __init__(self, cwds=(), tab_cwds=(), pcwds=(), open_prs=(), err="", unk=()):
        self.cwds, self.tab_cwds, self.pcwds = set(cwds), set(tab_cwds), set(pcwds)
        self.open_prs, self.err, self.unk = set(open_prs), err, list(unk)


def proc_root():
    return os.environ.get("WT_SWEOMMD_PROC") or "/proc"


def pane_cwd_map():
    """刪除前重查用：herdr pane list → {pane_id: [cwd…]}；herdr 失敗 → None（呼叫端 fail closed）。"""
    pl = run(["herdr", "pane", "list"])
    try:
        panes = json.loads(pl.stdout)["result"]["panes"] if pl.returncode == 0 else None
    except (ValueError, KeyError, TypeError):
        panes = None
    if panes is None:
        return None
    return {p["pane_id"]: sorted({c for c in (p.get("cwd"), p.get("foreground_cwd")) if c})
            for p in panes if p.get("pane_id")}


def unknown_procs(pane_cwds=None):
    """讀不到 cwd／exe 的同使用者行程（D-187）→ [proc_guard.Unknown]；pane_cwds＝{pane_id: [cwd…]}（herdr，可選）。"""
    return PG.unknowns(proc_root(), skip={str(os.getpid()), str(os.getppid())}, pane_cwds=pane_cwds)


def proc_cwds():
    skip = {str(os.getpid()), str(os.getppid())}
    out = set()
    for p in Path(proc_root()).glob("[0-9]*"):
        if p.name in skip:
            continue
        try:
            out.add(os.readlink(p / "cwd").removesuffix(" (deleted)"))
        except OSError:
            pass
    return out


def collect_facts(root):
    err, cwds, tab_cwds, pane_cwds = [], set(), set(), {}
    pl, tl = run(["herdr", "pane", "list"]), run(["herdr", "tab", "list"])
    try:
        panes = json.loads(pl.stdout)["result"]["panes"] if pl.returncode == 0 else None
        tabs = json.loads(tl.stdout)["result"]["tabs"] if tl.returncode == 0 else None
    except (ValueError, KeyError, TypeError):
        panes = tabs = None
    if panes is None or tabs is None:
        err.append("herdr pane／tab list 失敗")
    else:
        tids = {t.get("tab_id") for t in tabs if t.get("label") == TAB_LABEL}
        for p in panes:
            cs = {c for c in (p.get("cwd"), p.get("foreground_cwd")) if c}
            if p.get("pane_id"):
                pane_cwds[p["pane_id"]] = sorted(cs)
            cwds |= cs
            if p.get("tab_id") in tids:
                tab_cwds |= cs
    gh = run(["gh", "pr", "list", "--state", "open", "--limit", "500", "--json", "headRefName", "--jq", ".[].headRefName"], cwd=root)
    if gh.returncode != 0:
        err.append("gh pr list 失敗")
    return Facts(cwds, tab_cwds, proc_cwds(), gh.stdout.split() if gh.returncode == 0 else (), "；".join(err),
                 unknown_procs(pane_cwds))


def under(path, cwds):
    p = str(path)
    return any(c == p or c.startswith(p + "/") for c in cwds)


def worktrees(root):
    """→ [(路徑, 分支, prunable)]，git worktree list --porcelain -z。"""
    r = git(root, "worktree", "list", "--porcelain", "-z")
    out, cur = [], None
    for f in r.stdout.split("\0"):
        if f.startswith("worktree "):
            cur = [f[9:], "", False]
        elif cur and f.startswith("branch refs/heads/"):
            cur[1] = f[18:]
        elif cur and f.startswith("prunable"):
            cur[2] = True
        elif f == "" and cur:
            out.append(tuple(cur))
            cur = None
    return out


def last_mod(path):
    path = Path(path)
    c = git(path, "log", "-1", "--format=%ct", "HEAD").stdout.strip()
    best = int(c) if c.isdigit() else 0
    gd = git(path, "rev-parse", "--absolute-git-dir").stdout.strip()
    try:
        ln = Path(gd, "logs", "HEAD").read_text(errors="replace").splitlines()[-1].split("\t")[0].split()
        best = max(best, int(ln[-2]))
    except (OSError, IndexError, ValueError):
        pass
    for d, dirs, files in os.walk(path):
        dirs[:] = [x for x in dirs if x != ".git" and x != "target" and not x.startswith("target-")]
        for f in files:
            if f == ".git":
                continue
            try:
                best = max(best, int(os.lstat(os.path.join(d, f)).st_mtime))
            except OSError:
                pass
    return best


def changes(path):
    """→ (未提交改動／未追蹤檔行數, 領先 main 的 commit 數)；git 失敗 → None。"""
    s = git(path, "status", "--porcelain")
    a = git(path, "rev-list", "--count", "main..HEAD")
    if s.returncode != 0 or a.returncode != 0:
        return None
    return len([x for x in s.stdout.splitlines() if x.strip()]), int(a.stdout.strip() or 0)


def size_b(path):
    r = run(["du", "-sb", str(path)], timeout=600)
    try:
        return int(r.stdout.split()[0])
    except (IndexError, ValueError):
        return 0


def human(b):
    return f"{b / 1073741824:.1f}G" if b >= 1073741824 else f"{b // 1048576}M"


def exempt_reason(path, branch, facts):
    """→ (動作, 理由) 或 None。"""
    if under(path, facts.tab_cwds):
        return "KEEP", "swe-ommd tab 的 cwd 在其中"
    hit = PG.covering(facts.unk, path)
    if hit:
        return "EXEMPT", f"讀不到 cwd／exe 的同使用者行程 pid {','.join(str(u.pid) for u in hit)}（D-187，不確定就不刪）"
    if under(path, facts.cwds) or under(path, facts.pcwds):
        return "EXEMPT", "有 agent／行程的 cwd 在其中"
    if branch and branch in facts.open_prs:
        return "EXEMPT", "分支有開著的 PR"
    return None


def plan(root, wtd, facts, sizes=True):
    """→ (項目清單, 保留門檻)；項目 dict：path name branch act reason lm size。門檻＝被保留的最近 KEEP_RECENT 個中最舊的最後修改。"""
    items, pool = [], []
    for path, branch, prunable in worktrees(root):
        p = Path(path)
        if prunable or p.parent != wtd or not p.name.endswith(SUFFIX):
            continue
        it = {"path": p, "name": p.name, "branch": branch, "lm": 0, "size": 0}
        items.append(it)
        if not NAME_RE.match(p.name) or p.name in (".", ".."):
            it.update(act="SKIP", reason="名稱含不允許的字元，不處理")
            continue
        ex = exempt_reason(p, branch, facts)
        if ex:
            it.update(act=ex[0], reason=ex[1])
            continue
        it["lm"] = last_mod(p)
        pool.append(it)
    pool.sort(key=lambda x: x["lm"], reverse=True)
    cut = pool[KEEP_RECENT - 1]["lm"] if len(pool) >= KEEP_RECENT else 0
    for i, it in enumerate(pool):
        if i < KEEP_RECENT:
            it.update(act="KEEP", reason=f"最近修改第 {i + 1} 名（保留 {KEEP_RECENT} 個）")
            continue
        ch = changes(it["path"])
        if ch is None:
            it.update(act="SKIP", reason="git status／rev-list 失敗（無法確認改動）")
        elif ch[0] or ch[1]:
            it.update(act="BACKUP", reason=f"{ch[0]} 個未提交改動／未追蹤檔、領先 main {ch[1]} 個 commit → 備份後 worktree remove --force＋branch -D")
        else:
            it.update(act="REMOVE", reason="乾淨、沒有自己的 commit → worktree remove＋branch -D")
        if sizes:
            it["size"] = size_b(it["path"])
    return items, cut


def backup_dir(root, name, now):
    base = Path(root, "handoff", "backup", "swe-ommd")
    d = base / name
    if d.exists() and any(d.iterdir()):
        d = base / f"{name}.{int(now)}"
    d.mkdir(parents=True, exist_ok=True)
    return d


def backup(root, path, branch, now):
    """→ 備份目錄；任一步失敗丟 RuntimeError。"""
    d = backup_dir(root, path.name, now)
    for fn, args in (("diff.patch", ["diff", "--binary"]), ("diff-cached.patch", ["diff", "--cached", "--binary"])):
        r = git(path, *args)
        if r.returncode != 0:
            raise RuntimeError(f"git {' '.join(args)} 失敗")
        (d / fn).write_text(r.stdout)
    r = git(path, "ls-files", "--others", "--exclude-standard", "-z")
    if r.returncode != 0:
        raise RuntimeError("git ls-files --others 失敗")
    un = [x for x in r.stdout.split("\0") if x]
    (d / "untracked.txt").write_text("".join(x + "\n" for x in un))
    total = sum(os.lstat(path / x).st_size for x in un if os.path.lexists(path / x))
    if total > UNTRACKED_MAX:
        raise RuntimeError(f"未追蹤檔合計 {human(total)} 超過 {human(UNTRACKED_MAX)}，不清（請人工處理）")
    if un:
        with tarfile.open(d / "untracked.tar", "w") as tf:
            for x in un:
                tf.add(path / x, arcname=x, recursive=False)
    r = git(path, "format-patch", "--binary", "-o", str(d / "format-patch"), "main..HEAD")
    if r.returncode != 0:
        raise RuntimeError("git format-patch main..HEAD 失敗")
    head = git(path, "rev-parse", "HEAD").stdout.strip()
    main = git(path, "rev-parse", "main").stdout.strip()
    (d / "meta.txt").write_text(f"worktree: {path}\nbranch: {branch or '-'}\nHEAD: {head}\nmain: {main}\n"
                                f"backup-at: {time.strftime('%Y-%m-%dT%H:%M:%S%z', time.localtime(now))}\n")
    return d


def recheck(root, it, cut):
    """動作前重查：→ (錯誤理由或 None, 是否需備份)。"""
    facts = collect_facts(root)
    if facts.err:
        return f"執行前重查失敗（{facts.err}）", False
    ex = exempt_reason(it["path"], it["branch"], facts)
    if ex:
        return f"執行前重查變成 {ex[0]}：{ex[1]}", False
    if last_mod(it["path"]) > cut:
        return "執行前重查：最後修改晚於保留門檻（剛有人動過），不刪", False
    ch = changes(it["path"])
    if ch is None:
        return "執行前重查：git status／rev-list 失敗", False
    return None, bool(ch[0] or ch[1])


def apply_one(root, wtd, it, cut, now):
    """→ (結果 removed|skip, 是否有備份, 訊息行)。"""
    p, br = it["path"], it["branch"]
    if p.parent != wtd or not NAME_RE.match(p.name) or p.is_symlink():
        return "skip", False, [f"SKIP {p} 路徑不是 {wtd}/<合格名稱>"]
    why, need = recheck(root, it, cut)
    if why:
        return "skip", False, [f"SKIP {p} {why}"]
    lines = []
    if need:
        try:
            d = backup(root, p, br, now)
        except (RuntimeError, OSError) as e:
            return "skip", False, [f"SKIP {p} 備份失敗：{e}"]
        lines.append(f"DO backup {p} → {d}")
    r = git(root, "worktree", "remove", *(["--force"] if need else []), "--", str(p))
    if r.returncode != 0:
        return "skip", need, lines + [f"SKIP {p} git worktree remove 失敗：{(r.stderr or r.stdout).strip()[:200]}"]
    lines.append(f"DO worktree remove{' --force' if need else ''} {p}")
    if br and BRANCH_RE.match(br):
        b = git(root, "branch", "-D", "--", br)
        lines.append(f"DO branch -D {br}" if b.returncode == 0 else f"WARN branch -D {br} 失敗：{b.stderr.strip()[:200]}")
    elif br:
        lines.append(f"WARN 分支 {br} 不是 *-swe-ommd，保留不刪")
    return "removed", need, lines


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--wtd", required=True)
    ap.add_argument("--now", type=float, default=None)
    ap.add_argument("--apply", action="store_true")
    a = ap.parse_args(argv)
    root, wtd = Path(a.root), Path(a.wtd).resolve()
    now = a.now or time.time()
    facts = collect_facts(root)
    for u in facts.unk:
        print(u.line(), file=sys.stderr)
    if facts.err:
        print(f"WARN SWEOMMD {facts.err}（EXEMPT 條件無法確認）")
        if a.apply:
            print(f"SWEOMMD FAIL {facts.err}，拒絕 --apply")
            return 1
    items, cut = plan(root, wtd, facts, sizes=not a.apply)
    cnt = {k: 0 for k in ("KEEP", "EXEMPT", "BACKUP", "REMOVE", "SKIP")}
    freed = 0
    for it in items:
        cnt[it["act"]] += 1
        if it["act"] in ("BACKUP", "REMOVE"):
            freed += it["size"]
        print(f"SWEOMMD {it['path']} {it['branch'] or '-'} {human(it['size'])} {it['act']} {it['reason']}")
    if not a.apply:
        print(f"SWEOMMD-TOTAL keep={cnt['KEEP']} exempt={cnt['EXEMPT']} backup={cnt['BACKUP']} remove={cnt['REMOVE']} "
              f"skip={cnt['SKIP']} freed={freed / 1073741824:.1f}GB")
        return 0
    rm = bk = sk = 0
    for it in items:
        if it["act"] not in ("BACKUP", "REMOVE"):
            continue
        res, did_bk, lines = apply_one(root, wtd, it, cut, now)
        print("\n".join(lines))
        rm += res == "removed"
        bk += did_bk and res == "removed"
        sk += res == "skip"
    print(f"SWEOMMD-DONE removed={rm} backup={bk} skipped={sk}")
    return 1 if sk else 0


if __name__ == "__main__":
    sys.exit(main())

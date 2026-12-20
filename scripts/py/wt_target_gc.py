#!/usr/bin/env -S python3 -I
"""推進器規則 16 (c) 的 target-only 回收：已合入／PR 已關閉、閒置的任務 worktree 只刪 `<WT>/<名稱>/oh-my-moda/target`（建置產物）。
由 scripts/py/disk_gc.py 在 wt-cleanup.sh --apply 之後呼叫；coordinator 也可手動乾跑。

起因（2026-12-20 ~09:10）：根檔案系統 100%，221 個 worktree 中 94 個有 target/（每個 1.6～6.4G）。wt-cleanup.sh 只對
MERGED（乾淨、能證明分支自己的 commit 已進 main → 整個 worktree 移除）與 STALE（未合入、乾淨 → 刪 target/）動手；
分支已合入／PR 已關閉但仍有未提交改動、未結交接單、「HEAD 在 main 上但沒有自己 commit 的證據」等被判 ACTIVE／KEEP 的 worktree，
target/ 永遠留著（coordinator 手動刪了 45 個、釋出 155G）。target/ 是建置產物，刪掉只需重新編譯，不需「乾淨」條件。

判定（每個 worktree 一個；只列有 target/ 的）：
  不處理  不是 WT 的直接子目錄、名稱不符 ^[A-Za-z0-9._-]+$、未登記或 prunable、
          受保護（develop、release-v*／hotfix-v*、batch-*、*-backport-v*、*-swe-ommd、release/*・hotfix/* 分支）
  KEEP    herdr pane 或任何行程的 cwd 在其中；分支有 OPEN PR；未完成（分支不是 main 的祖先、也沒有 MERGED／CLOSED 的 PR）；
          最後修改 < TARGET_IDLE_H（預設 24）小時；target 路徑不合格（符號連結、realpath 不符）
  TARGET  其餘（分支已合入 main 或 PR 已 MERGED／CLOSED、閒置、沒人在用）→ --apply 刪 oh-my-moda/target
「最後修改」＝wt_sweommd.last_mod（HEAD commit、worktree reflog、target/ 與 .git 以外檔案 mtime）再加 target/、target/debug、target/release 的 mtime
  （有人正在編譯時 target 會更新）。
--apply：herdr 或 gh 查詢失敗就拒絕；每個刪除前重新收集事實並重判本 worktree，不再是 TARGET 就 SKIP。
輸出：每個 TARGET／有 target 的 KEEP 一行 `<TARGET|KEEP> <路徑> <分支> <理由>`；--apply 動作行 `DO rm -rf <target>`／`SKIP <路徑> <理由>`；
  最後一行 `WT-TARGET-GC DRY target=<n> keep=<n>` | `WT-TARGET-GC DONE|PARTIAL removed=<n> skipped=<n> freed=<GB>GB`（PARTIAL exit 1）
  | `WT-TARGET-GC FAIL <原因>`（exit 1）
用法：wt_target_gc.py --root <主 repo> [--wtd <worktree 上層目錄>] [--now <epoch>] [--apply]
"""
import argparse
import json
import os
import re
import shutil
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import wt_sweommd as S  # noqa: E402

PROTECT_NAME = re.compile(r"^(develop|release-v.*|hotfix-v.*|batch-.*|.*-backport-v.*|.*-swe-ommd)$")
PROTECT_BRANCH = re.compile(r"^(release/.*|hotfix/.*|develop|main)$")
GB = 1024 ** 3


def idle_hours():
    try:
        return float(os.environ.get("TARGET_IDLE_H") or 24)
    except ValueError:
        return 24.0


def pr_states(root):
    """→ ({分支: [state…]}, 錯誤)；gh pr list --state all。"""
    r = S.run(["gh", "pr", "list", "--state", "all", "--limit", "1000", "--json", "headRefName,state"], cwd=root)
    try:
        rows = json.loads(r.stdout) if r.returncode == 0 else None
    except ValueError:
        rows = None
    if not isinstance(rows, list):
        return {}, "gh pr list 失敗"
    out = {}
    for p in rows:
        if isinstance(p, dict):
            out.setdefault(p.get("headRefName") or "", []).append(p.get("state") or "")
    return out, ""


def safe_target(wtd, path):
    """嚴格的 <WTD>/<名稱>/oh-my-moda/target（真目錄、非符號連結、realpath 相同）→ Path；否則 None。"""
    name = path.name
    if path != wtd / name or path.is_symlink() or (path / "oh-my-moda").is_symlink():
        return None
    t = path / "oh-my-moda" / "target"
    if not t.is_dir() or t.is_symlink() or os.path.realpath(t) != str(wtd / name / "oh-my-moda" / "target"):
        return None
    return t


def last_mod(path, target):
    best = S.last_mod(path)
    for d in (target, target / "debug", target / "release"):
        try:
            best = max(best, int(d.stat().st_mtime))
        except OSError:
            pass
    return best


def merged(root, path, branch):
    ref = f"refs/heads/{branch}" if branch else S.git(path, "rev-parse", "HEAD").stdout.strip()
    return bool(ref) and S.git(root, "merge-base", "--is-ancestor", ref, "main").returncode == 0


def judge(root, wtd, path, branch, facts, prs, now):
    """→ (TARGET|KEEP, 理由, target) 或 None（不處理／沒有 target）。"""
    if not S.NAME_RE.match(path.name) or path.parent != wtd or PROTECT_NAME.match(path.name) or PROTECT_BRANCH.match(branch or ""):
        return None
    if not (path / "oh-my-moda" / "target").exists() and not (path / "oh-my-moda" / "target").is_symlink():
        return None
    t = safe_target(wtd, path)
    if t is None:
        return "KEEP", "target 路徑不合格（符號連結或逃逸），不刪", None
    if S.under(path, facts.cwds | facts.pcwds):
        return "KEEP", "有 agent／行程的 cwd 在其中", t
    states = prs.get(branch, []) if branch else []
    if branch and (branch in facts.open_prs or "OPEN" in states):
        return "KEEP", "分支有 OPEN PR", t
    done = "已合入 main" if merged(root, path, branch) else ("PR 已 " + "／".join(sorted({s for s in states if s in ("MERGED", "CLOSED")}))
                                                         if any(s in ("MERGED", "CLOSED") for s in states) else "")
    if not done:
        return "KEEP", "未合入且沒有已關閉的 PR（工作可能未完成）", t
    age = (now - last_mod(path, t)) / 3600
    if age < idle_hours():
        return "KEEP", f"{done}，但最後修改 {age:.0f} 小時前（< {idle_hours():g} 小時）", t
    return "TARGET", f"{done}、閒置 {age:.0f} 小時、沒人在用 → 只刪 oh-my-moda/target", t


def plan(root, wtd, facts, prs, now):
    res = []
    for w, b, prunable in S.worktrees(root):
        p = Path(w)
        if prunable or not p.is_dir():
            continue
        j = judge(root, wtd, p, b, facts, prs, now)
        if j:
            res.append((p, b) + j)
    return res


def free_bytes(p):
    try:
        return shutil.disk_usage(p).free
    except OSError:
        return 0


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--wtd")
    ap.add_argument("--now", type=float)
    ap.add_argument("--apply", action="store_true")
    a = ap.parse_args(argv)
    root = Path(a.root)
    wtd = Path(a.wtd or os.environ.get("WT_CLEANUP_DIR") or f"{root}-wt")
    if not wtd.is_dir():
        print(f"WT-TARGET-GC FAIL {wtd} 不存在")
        return 1
    wtd = Path(os.path.realpath(wtd))
    now = a.now or time.time()
    facts, (prs, perr) = S.collect_facts(root), pr_states(root)
    err = "；".join(x for x in (facts.err, perr) if x)
    if err:
        print(f"WARN {err}（相關 KEEP 條件無法確認）")
    rows = plan(root, wtd, facts, prs, now)
    for p, b, cls, why, _ in rows:
        print(f"{cls} {p} {b or '-'} {why}")
    if not a.apply:
        print(f"WT-TARGET-GC DRY target={sum(r[2] == 'TARGET' for r in rows)} keep={sum(r[2] == 'KEEP' for r in rows)}")
        return 0
    if err:
        print(f"WT-TARGET-GC FAIL {err}，拒絕 --apply")
        return 1
    before, done, skipped = free_bytes(wtd), 0, 0
    for p, b, cls, _, _ in rows:
        if cls != "TARGET":
            continue
        facts, (prs, perr) = S.collect_facts(root), pr_states(root)   # 刪除前重查（可能有人剛開工、開 PR）
        j = judge(root, wtd, p, b, facts, prs, time.time() if a.now is None else now) if not (facts.err or perr) else None
        if not j or j[0] != "TARGET":
            skipped += 1
            print(f"SKIP {p} 執行前重查：{j[1] if j else (facts.err or perr or '已無 target')}")
            continue
        try:
            shutil.rmtree(j[2])
            done += 1
            print(f"DO rm -rf {j[2]}")
        except OSError as e:
            skipped += 1
            print(f"SKIP {p} rm 失敗：{e.__class__.__name__}")
    freed = max(0, free_bytes(wtd) - before)
    print(f"WT-TARGET-GC {'PARTIAL' if skipped else 'DONE'} removed={done} skipped={skipped} freed={freed / GB:.1f}GB")
    return 1 if skipped else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

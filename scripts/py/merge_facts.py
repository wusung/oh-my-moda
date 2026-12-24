#!/usr/bin/env -S python3 -I
"""合併單狀態批次判定（推進器規則 10；lib-roles.sh merge_facts／mr_wt 的 Python 版，一次處理全部合併單）。

起因（PUMP-perf 2026-12-24）：規則 10 逐張合併單呼叫 bash merge_facts，每張各跑一次 `git worktree list`（約 270 個 worktree）、
  一次 python merge_record.py merged，加上 git branch／rev-list；handoff/ 約 280 張合併單，一輪 90～180 秒。
  本檔只取一次 worktree 清單、在同一程序內判定 merge_record，輸出與逐張呼叫 bash merge_facts 逐字相同
  （tests/test_merge_facts.py 以同一 fixture 比對 bash 版）。bash merge_facts 保留給其他呼叫端（規則 10 unk-seen 清理、smoke-test）。

判定（與 lib-roles.sh merge_facts 同序）：
  worktree（mr_wt）：①合併單 **Worktree:**／**Worktree path:** 欄（去尾端 / 與 /oh-my-moda，須在 worktree 清單）
    ②清單中 `/<ID>-<名>` 結尾者（-swe-ommd 結尾排最後）。
  worktree 的目前分支以 -swe-ommd 結尾 → trial；merge_record.merged 成立 → done（附理由）；
  有 worktree：verify-fail 存在且（mtime 比合併單新〔整數秒〕或 merge_record.refail）→ fail；分支相對 main 0 個 commit → done；否則 pending；
  沒有 worktree：main 有 --grep <ID> 的 oh-my-moda/crates commit → done；否則 unknown。

用法：merge_facts.py --root R <合併單…>
  每張一行「<合併單路徑>\\t<狀態>\\t<ID>\\t<說明>」（後三欄＝bash merge_facts 的輸出）；exit 0。
"""
import os
import re
import subprocess
import sys
from pathlib import Path

sys.path.append(os.path.dirname(os.path.abspath(__file__)))   # -I 不含腳本目錄
import merge_record as MR  # noqa: E402

RS = "oh-my-moda"
WT_FIELD = re.compile(r"^\*\*Worktree( path)?(：|:)\*\*\s*`?([^`\s]+)")


def git(*args, cwd=None):
    """→ (rc, stdout)；失敗 → (非 0, "")。"""
    try:
        p = subprocess.run(["git", *(["-C", cwd] if cwd else []), *args], capture_output=True, text=True,
                           errors="replace", timeout=120, check=False)
    except (OSError, subprocess.TimeoutExpired):
        return 1, ""
    return p.returncode, p.stdout


def worktrees(root):
    rc, o = git("worktree", "list", "--porcelain", cwd=root)
    return [ln[len("worktree "):] for ln in o.splitlines() if ln.startswith("worktree ")] if rc == 0 else []


def ere(s):
    """bash 以 grep -E 直接內插 ID：只有 . 是萬用字元，其餘照字面（ID 只含 [A-Za-z0-9._-]）。"""
    return ".".join(re.escape(p) for p in s.split("."))


def field_wt(mr):
    try:
        text = Path(mr).read_text(encoding="utf-8", errors="replace")
    except OSError:
        return ""
    for ln in text.split("\n"):
        m = WT_FIELD.match(ln)
        if m:
            return m.group(3)
    return ""


def mr_wt(mr, i, wts):
    w = field_wt(mr)
    w = w[:-1] if w.endswith("/") else w
    w = w[:-len("/oh-my-moda")] if w.endswith("/oh-my-moda") else w
    if w and w in wts:
        return w
    pat = re.compile("/" + ere(i) + "-[^/]+$")
    hits = [x for x in wts if pat.search(x)]
    return next((x for x in hits if not x.endswith("-swe-ommd")), hits[0] if hits else "")


def mtime(p):
    try:
        return int(os.stat(p).st_mtime)
    except OSError:
        return None


def facts(root, mr, wts):
    i = os.path.basename(mr)
    i = i[:-len("-merge-platform.md")] if i.endswith("-merge-platform.md") else i
    t, vf = mtime(mr), os.path.join(root, "handoff", f"{i}-verify-fail.md")
    wt = mr_wt(mr, i, wts)
    if wt and git("branch", "--show-current", cwd=wt)[1].rstrip("\n").endswith("-swe-ommd"):
        return f"trial\t{i}\tswe-ommd 試跑的合併單，不進批次（成果不進系統）"
    ok, why = MR.merged(root, mr)
    if ok:
        return f"done\t{i}\t{why}（merge_record.py）"
    if wt:
        vt = mtime(vf) if os.path.isfile(vf) else None
        if vt is not None and ((t is not None and vt > t) or MR.refail(mr)):
            return (f"fail\t{i}\t批次驗證 FAIL（{vf}）；推進器交 dev-N 在同一分支修（原 swe 還開著就由它修，否則 swe-fix-start.sh 開新 dev-N），"
                    "修完在該 worktree 內以 task_pr.py open 重推")
        rc, o = git("rev-list", "--count", "main..HEAD", cwd=wt)
        if rc == 0 and o.strip() == "0":
            return f"done\t{i}\t分支已完全合入 main（worktree 保留中，等 main 上的 test／驗收或清理）"
        return f"pending\t{i}\t待批次驗證（{wt}）"
    if git("log", "-1", "main", "--grep", i, "--format=%h", "--", f"{RS}/crates", cwd=root)[1].strip():
        return f"done\t{i}\t已合入 main、worktree 已移除"
    return f"unknown\t{i}\t合併單 {mr} 存在，但沒有 {i}-* worktree，main 也沒有 {i} 的程式碼 commit"


def main(argv):
    if len(argv) < 2 or argv[0] != "--root":
        print("用法：merge_facts.py --root R <合併單…>", file=sys.stderr)
        return 2
    root, wts = argv[1], worktrees(argv[1])
    for mr in argv[2:]:
        print(f"{mr}\t{facts(root, mr, wts)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

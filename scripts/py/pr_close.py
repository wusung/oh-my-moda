#!/usr/bin/env -S python3 -I
"""關閉非資源／決策的 task PR（使用者 2026-12-13：「非資源/決策的 PR ，自動請 sa/pm/lead 安排人員關。不要再我手動關」）。

起因：git-guard 的 gh 白名單擋 agent 直接執行 `gh pr close`（hooks-test.sh 第 291 行），被新 PR 取代或 lead 裁決作廢的 task PR
（例：PR #65 SA-208 舊分支由 #81 取代、PR #77 SA-200 lead 裁決不需改程式碼）只能等使用者手動關。比照 batch-abandon.sh：
由腳本以 subprocess 執行 gh（不經 agent hook）；hook 不變，agent 仍不得直接 `gh pr close`。
新腳本一律 Python（reference/scripts.md「撰寫新腳本：預設 Python」；bash_lint.py 擋新增 .sh），不另建 .sh 包裝。

用法：python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py <PR#> --reason "<理由>" [--superseded-by <PR#>]
  誰：lead（被新 PR 取代、輪數上限裁決作廢／排除、無程式碼可修）；pm（PR review-fail 撤下流程）；sa 經 lead 安排；coordinator（自己被取代的 pr/* PR）。
  根目錄：主 tree（pr_lib.main_root：本腳本必須是主 tree 的那一份；不收 --root；測試以環境 OMMD_TEST_ROOT 注入，git-guard 擋 agent 自設）。
  --reason        必填、不可空白；去控制字元、取前 300 字（pr_lib.safe_text）。
  --superseded-by 取代此 PR 的新 PR 編號：須為本 repo 帳號的 task PR（own_task_pr）、OPEN 或 MERGED、Task ID 與被關的 PR 相同、head 分支不同。
判定（gh pr view <n> --json number,state,headRefName,baseRefName,isCrossRepository,author）：
  - 只關 own_task_pr（本 repo 帳號、非 fork、base main、head 為 <TaskID>-… 或出版線修正分支）且 state OPEN 的 PR。
  - pr/*（coordinator 的流程 PR）：只在 --superseded-by 指向本 repo 帳號另一分支的 pr/* PR（OPEN 或 MERGED）時關閉（使用者 2026-12-14，例：#110 由 #112 取代）。
  - batch-*、其他 head、外部帳號、fork → FAIL。
  - 已 CLOSED → SKIP（exit 0）；MERGED → FAIL。
動作：gh pr close <n> --comment "<理由；取代 PR；（pr_close.py；使用者 2026-12-13 授權 agent 關閉非資源／決策 PR）>"；
  不刪分支（不帶 --delete-branch：worktree 與分支留給 lead 裁決是否續做）；關閉滿寬限期（BRANCH_GC_GRACE，預設 24 小時）且無 OPEN PR、遠端 head 未變
  → 推進器規則 16（scripts/py/pr_gc.py）自動刪遠端分支並跑 wt-cleanup.sh --apply（使用者 2026-12-14）。關閉後清推進器狀態檔（pr_lib.state_cleanup），patrol.log 記 [pr]。
最後一行：PR-CLOSE OK #<n> | PR-CLOSE SKIP #<n> 已關閉 | PR-CLOSE FAIL <原因>（exit 0／0／1；參數錯誤 exit 2）
"""
import argparse
import json
import os
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402

FIELDS = "number,state,headRefName,baseRefName,isCrossRepository,author"
TAG = "（pr_close.py；使用者 2026-12-13 授權 agent 關閉非資源／決策 PR）"


class Fail(Exception):
    pass


def view(n):
    rc, o, e = L.run(["gh", "pr", "view", str(n), "--json", FIELDS], timeout=60)
    if rc:
        raise Fail(f"gh pr view #{n} 失敗：{L.safe_text(e or o, 200)}")
    try:
        p = json.loads(o)
    except ValueError as ex:
        raise Fail(f"gh pr view #{n} 輸出不是 JSON") from ex
    if not isinstance(p, dict) or str(p.get("number")) != str(n):
        raise Fail(f"gh pr view #{n} 結果不符")
    return p


def is_own_flow_pr(p, me):
    """coordinator 的 pr/* PR（本 repo 帳號、非 fork、base main、head pr/<slug>）。"""
    return L.own_pr(p, me) and p.get("baseRefName") == "main" and bool(L.PR_RE.match(p.get("headRefName") or ""))


def check_own(p, me, n, sup):
    ref = p.get("headRefName") or ""
    if L.PR_RE.match(ref):   # pr/*：只在被同帳號另一張 pr/* 取代時由作者 coordinator 關閉（使用者 2026-12-14：「#110 這種需要 close 的，哪個適合做？」）
        if sup is None or not is_own_flow_pr(p, me):
            raise Fail(f"#{n} head {L.safe_text(ref, 80)} 是 pr/* PR：只能以 --superseded-by <取代的 pr/* PR> 關閉（coordinator；其餘由使用者合併或關閉）")
        return
    if L.BATCH_RE.match(ref):
        raise Fail(f"#{n} head {L.safe_text(ref, 80)} 是批次 PR（使用者合併），不由本腳本關閉")
    if not L.own_task_pr(p, me):
        raise Fail(f"#{n} 不是本 repo 帳號的 task PR（head {L.safe_text(ref, 80)}、author "
                   f"{L.safe_text((p.get('author') or {}).get('login'), 40)}、base {L.safe_text(p.get('baseRefName'), 40)}）")


def check_superseded(p, q, n, m):
    if q.get("state") not in ("OPEN", "MERGED"):
        raise Fail(f"取代 PR #{m} 狀態 {L.safe_text(q.get('state'), 20)}（須 OPEN 或 MERGED）")
    a, b = p.get("headRefName") or "", q.get("headRefName") or ""
    if not L.task_id(a) or L.task_id(a) != L.task_id(b):
        raise Fail(f"取代 PR #{m} 的 Task ID（{L.task_id(b) or '無'}）與 #{n}（{L.task_id(a) or '無'}）不同")
    if a == b:
        raise Fail(f"取代 PR #{m} 與 #{n} 是同一分支 {L.safe_text(a, 80)}")


def close(ctx, n, reason, sup):
    me = L.gh_login()
    if not me:
        raise Fail("查不到本 repo 帳號（gh api user）")
    p = view(n)
    st = p.get("state")
    if st == "CLOSED":
        return f"PR-CLOSE SKIP #{n} 已關閉"
    if st == "MERGED":
        raise Fail(f"#{n} 已合併，不能關閉")
    if st != "OPEN":
        raise Fail(f"#{n} 狀態 {L.safe_text(st, 20)}")
    check_own(p, me, n, sup)
    if sup is not None:
        if sup == n:
            raise Fail("--superseded-by 不能是自己")
        q = view(sup)
        if L.PR_RE.match(p.get("headRefName") or ""):
            if not is_own_flow_pr(q, me) or q.get("state") not in ("OPEN", "MERGED") or q.get("headRefName") == p.get("headRefName"):
                raise Fail(f"取代 PR #{sup} 須為本 repo 帳號另一個分支的 pr/* PR（OPEN 或 MERGED）")
        else:
            if not L.own_task_pr(q, me):
                raise Fail(f"取代 PR #{sup} 不是本 repo 帳號的 task PR")
            check_superseded(p, q, n, sup)
    comment = f"關閉理由：{reason}" + (f"\n由 #{sup} 取代。" if sup is not None else "") + f"\n{TAG}"
    rc, o, e = L.run(["gh", "pr", "close", str(n), "--comment", comment], timeout=60)
    if rc:
        raise Fail(f"gh pr close #{n} 失敗：{L.safe_text(e or o, 200)}")
    L.state_cleanup(ctx, n, p.get("headRefName") or "")
    who = L.safe_text(os.environ.get("HERDR_PANE_ID", ""), 40) or "-"
    ctx.log("pr", f"pr-close #{n} {L.safe_text(p.get('headRefName'), 80)} 已關閉（pane {who}）："
                  f"{reason}" + (f"；由 #{sup} 取代" if sup is not None else ""))
    return f"PR-CLOSE OK #{n}"


def main(argv):
    ap = argparse.ArgumentParser(prog="pr_close.py")
    ap.add_argument("n", type=int)
    ap.add_argument("--reason", default="")
    ap.add_argument("--superseded-by", type=int, dest="sup")
    a = ap.parse_args(argv)
    reason = L.safe_text(a.reason, 300).strip()
    try:
        if not reason:
            raise Fail("--reason 必填（關閉理由，不可空白）")
        if a.n <= 0 or (a.sup is not None and a.sup <= 0):
            raise Fail("PR 編號須為正整數")
        try:
            ctx = L.Ctx(L.main_root(__file__))
        except ValueError as e:
            raise Fail(str(e)) from e
        line = close(ctx, a.n, reason, a.sup)
    except Fail as e:
        print(f"PR-CLOSE FAIL {e}")
        return 1
    print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

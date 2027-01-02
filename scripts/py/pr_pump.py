#!/usr/bin/env -S python3 -I
"""推進器規則 10b（pr/* 部分）與 10c（review tab 去留判斷）的實作；pump.sh 只留一行呼叫（使用者 2026-12-09）。

規則 10b-pr：coordinator 的基礎設施 PR（head 分支 pr/<slug>）也走「review tab 判定 → 推進器以腳本合併」，與批次 PR 相同。
  scan（pump.sh 每輪前景呼叫，不阻塞）：
    - 每 PR_POLL（預設 180）秒最多在背景（setsid）啟動一次 worker；上一輪結果中任一 PR 的 review 單比結果檔新、且 Reply 區已有
      「**Review：**」行 → 立即啟動（判定寫回後不必等 180 秒）。
    - 讀上一輪 worker 的結果檔 docs/coordination/.pump/prq-scan，印推送指令（pump.sh 的 push）：每行 `<key>\\t<冷卻秒>\\t<pane>\\t<訊息>`：
        PR REJECTED（交 coordinator 單）→ 【回覆 coordinator】推 coordinator（key 含 PR 編號與 head，同一 head 一次／24 小時）；
        PR FAIL → 推 triage（同一原因 1 小時一次）。
  worker（背景，flock 單一實例）：
    - 「作者為本 repo 帳號」＝ PR author.login 等於 `gh api user` 的登入帳號（所有 agent 與 coordinator 共用使用者的 GitHub 帳號；
      外部帳號或 fork 開的同名 pr/* 分支一律不處理），且非 fork（isCrossRepository=false）、base main、head 分支符合 PR_RE。
    - 依 PR 編號由小到大：pr-merge.sh --check pr/<slug>：
        PR WAIT（無附註）且目前 head 沒有成立的判定 → review-start.sh（背景）。名額（review_slots.dispatch）：審查分頁數達 REVIEW_CAP（預設 3）、
          或批次 PR 正在等 review（--batch-state 為 WAIT 且無判定：批次優先）→ 不開，排到下一輪（依編號順序，舊的先審）；
          同一 head 每 600 秒最多試一次（review-try-<n>-<head 12>，與批次共用）；多張等 review 時等最久者先審（review-wait-<n>-<head 12> 記開始等的時間，2026-12-14）；
          同一 head 的 review tab 卡住被回收 2 次（review_stuck.gated）→ 跳過，已交 coordinator（2026-12-18）。
        PR APPROVED（review PASS、auto、PRLAND_REVIEW=1 pr-land.sh --check 為 READY）→ worker 不合併、只記錄；scan 推 platform 執行
          pr-merge.sh <分支>（使用者 2026-12-12「讓 platform 合併吧！ 開放自動合併。」；task／fix 與 pr/* 相同，見下方「PR APPROVED」）。
        PR WAIT … user-merge／pr-land：…、PR REJECTED、PR FAIL → 只記錄（狀態改變才寫 log）。
規則 10b-pr 也處理變更分支的 PR（swe 的 task PR <TaskID>-… 與出版線修正分支的 fix PR，pr_lib.is_change_branch；PR-PER-TASK，使用者 2026-12-09）：
  沿用同一個 review tab、判定保存、worker_env、節流；pr-merge.sh 的 task 流程見 pr_merge.py 檔頭。另外：
    - worker 另查已合併的變更分支 PR（gh pr list --state merged --limit 200，只取 pr_lib.own_task_pr；mergedAt 7 天內；mergedAt 解析不到 →
      記警告、跳過，不當成剛合併；2026-12-10 B8），沒有收尾標記 .pump/task-landed-<n> 的 → pr-merge.sh <分支>（一般模式：同步本機 main、
      寫 platform 收尾單、觸發出版；同一 PR 600 秒一次）。涵蓋使用者在 GitHub 按 Merge（user-merge）與合併後被中斷。
    - worker 另查合入後 main 的 CI（2026-12-10 C4）：.pump/task-landed-<n>（內容＝merge commit M，7 天內）→ ci-result.sh --sha M --timeout 0
      --baseline M^1（600 秒一次）：PASS／NOREGRESS → 記 .pump/task-mainci-<n>；FAIL／NEWFAIL（main push 的 run 失敗，且相對合併前的基準是新失敗）
      → 寫 handoff/MAIN-CI-fail-<M 前 12 碼>-triage.md 交 triage（不自動 revert）；PENDING／ERROR → 下一輪再查。
    - scan 依結果推送：PR WAIT … conflict → 開著的 swe tab 中，最新派工單（handoff/*-<label>.md）指向的分支＝此分支者（2026-12-10 B2：依派工單內容，
      不依檔名或 label）→ 推它在自己的 worktree 併 main、解衝突、以 task_pr.py 重推（同一 head 30 分鐘一次）；沒有 → 寫衝突退回單
      （<ID>-verify-fail.md 追加一段，「**退回原因：** 衝突」，同一 head 一次），推進器規則 10 以 swe-fix-start.sh 開 swe（swe_facts 階段 conflict）。
      PR REJECTED … PR-<n>-review-fail-pm.md（使用者退回）→ 推 PM（key 含 head；Reply 區有該 head 的「**裁決完成：** <head>」就停）。
      PR REJECTED … verify-fail（merge-guard／CI／review FAIL）→ 推進器規則 10 依 verify-fail 以 swe-fix-start.sh 開 swe 修；
      PR REJECTED 與 PR FAIL（變更分支）另通知 platform（只記錄、不動作，收尾時一併寫進 docs/qa；2026-12-10 C5）。
    - scan：上一輪結果為 PR APPROVED #<n>（task／fix／pr/*）→ 全部合成一則推 platform（L.PLAT_PANE；key pr-merge-batch-<sha1(排序後 n-head 清單) 前 12 碼>，
      600 秒一次；清單（PR 或 head）變了 key 就變）：依序（擋出版的先〔review_prio.priority〕、同級依編號）各執行
      `bash <ROOT>/scripts/pr-merge.sh <分支>` 並回報各自最後一行，WAIT／FAIL 不中斷、繼續下一個；不得直接 gh pr merge（閘門都在腳本內）。
      pump.sh 每輪每個 pane 只推一則，逐 PR 推時一輪只合一張（2026-12-24 #720／#725／#743 等 APPROVED 60 分鐘以上）。
      已合入的列不列：head 已是 origin/main 或本機 main 的祖先（結果檔比合併舊，2026-12-24 #711 合入後又推一次）。
      暫緩合併（PR-HOLD）在 pr-merge.sh --check 就回 WAIT、不會是 APPROVED，這裡不另查。不另寫交接單：
      handoff/*-merge-platform.md 是 task PR 紀錄／合併單的保留檔名（推進器合併單狀態機、swe_facts、work_audit 都會讀），合入後另有 PR-<n>-done-platform.md 收尾單。
    - scan 另掃 handoff/PR-<n>-done-platform.md（pr_merge.py 合入後寫）：Reply 區沒有「**收尾完成：**」→ 推 platform 執行（30 分鐘一次）。
  main-direct（規則 7b，2026-12-10 A6 由 pump.sh 的 awk 搬入）：最近 24 小時 main 第一親代上動到程式碼（<RS>/crates、Cargo.toml、Cargo.lock）的 commit，
    不是下列之一 → 印「HH:MM <hash7>「<標題前 60 字>」；」串接（空＝沒有）：
      ① 第二親代＝某張 PR 紀錄（handoff/*-merge-platform.md 與 archive/，含 BODY_MARK）的「**Head：**」——task／fix PR 的 merge commit；
      ② commit 本身或其第二親代是 .pump/task-landed-<n> 記錄的 merge commit（ff 到 GitHub 的 merge commit、本機同步 commit）；
      ③ 批次回退流程的合併（標題含 batch-<id>）與舊 develop 合併（標題 Merge branch 'develop'）——這兩類不是 PR，沿用標題判定。
      ④ 第二親代是 refs/remotes/origin/main 的祖先——本機 main 同步 commit（main_sync.py 規則 0、pr-land.sh），內容來自 GitHub main
         （GitHub main 只經 PR 或 push-remote.sh 推本機 main 更新；agent 不能 fetch／update-ref 改 origin/main，git-guard）。2026-12-10
      ⑤ 第一親代不是第二親代的祖先（第一親代那側有自己的 commit），且合併 commit 與第二親代在程式碼路徑上沒有差異
         （第一親代那側沒帶進程式碼，例：changelog 分支併入 main 後於主 tree 快轉、
         第二親代是尚未推送的本機同步 commit）——不報這個合併，改沿第二親代的第一親代歷史（扣除第一親代已含者）以同一組規則續查，
         那側直接提交的程式碼照報。不看分支名或標題。2026-12-24 PUMP-main-direct-changelog-merge（d0654a3、9ff875d 誤報）
    task PR 不再比對標題（「Merge pull request #<n> from …」可被任何人寫進 commit 訊息）。
  metrics（dashboard-data.sh 一行呼叫，2026-12-10 C7）：印一行 JSON {"open_task_prs": <上一輪 worker 看到的 OPEN 變更分支 PR 數>,
    "merged_24h": <24 小時內寫下的 .pump/task-landed-* 數>}。
  review-tabs（規則 10c 的判斷，逐分頁；pump.sh 負責 herdr 關 tab／推送）：讀分頁紀錄 → 每個分頁印一行 `<close|nudge|abort>\t<tab>\t<pane>\t<PR>\t<head>`：
    判定已成立 → close；未判定且 review pane blocked ≥ REVIEW_BLOCK_MAX（600）秒或開工 ≥ REVIEW_MAX_AGE（2700）秒 → abort
    （review_stuck.py 已擷取最後 40 行、關 tab、記次數並排到佇列最後；同一 head 2 次 → handoff/PR-<n>-review-stuck-coordinator.md，不再自動重審；pump.sh 不動作）；審查對象已不在進行中且 tab 已開 ≥120 秒 → close（批次：handoff/BATCH-<id>-platform.md 不是進行中的批次單；
    pr/*：上一輪結果中該 PR 已不是 OPEN 或 head 已變動；結果檔不存在 → 視為進行中）；未判定且已開 ≥120 秒 → nudge；其他 → none。
用法：pr_pump.py --root R scan --batch-state "<批次 PR 狀態行>"
      pr_pump.py --root R worker --batch-pending 0|1
      pr_pump.py --root R review-tabs --batch-file "<進行中的批次交接單>" [--panes-stdin]（stdin＝herdr pane list JSON；省略則自行查）
      pr_pump.py --root R main-direct --since-epoch <epoch>
      pr_pump.py --root R metrics
"""
import datetime
import fcntl
import hashlib
import json
import os
import re
import subprocess
import sys
import time
import zlib
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402
import main_broken  # noqa: E402  triage 單格式共用（MAIN-CI-fail-<sha>-triage.md）
import review_prio  # noqa: E402  審查佇列優先級：擋出版先審（2026-12-23）
import review_stuck  # noqa: E402  規則 10c：review tab blocked／逾時回收（2026-12-18）
import review_slots  # noqa: E402  審查分頁名額與去重（2026-12-24 上限 3）
import review_state as S  # noqa: E402  審查分頁狀態（.review-started）

RE_WAIT = re.compile(r"^PR WAIT #([0-9]+) \S+ ([0-9a-f]{40})$")
RE_CONFLICT = re.compile(r"^PR WAIT #([0-9]+) \S+ ([0-9a-f]{40}) conflict")
MERGED_DAYS = 7
CONFLICT_MARK = "**退回原因：** 衝突"   # 衝突退回單（verify-fail 的一段）；swe_facts.py 依此判 conflict 階段


def results_path(ctx):
    return ctx.pump_dir / "prq-scan"


def read_results(ctx):
    """[(n, 分支, head, --check 結果, 動作結果)]；沒有 → None。"""
    try:
        text = results_path(ctx).read_text(encoding="utf-8")
    except OSError:
        return None
    rows = []
    for line in text.splitlines():
        f = line.split("\t")
        if len(f) == 5 and f[0].isdigit():
            rows.append(tuple(f))
    return rows


def older_than(p, sec, now):
    try:
        return now - p.stat().st_mtime >= sec
    except OSError:
        return True


def batch_pending(ctx, state):
    m = RE_WAIT.match(state or "")
    return bool(m) and not L.review_verdict(ctx, m.group(1), m.group(2))


PANE_VARS = ("HERDR_PANE_ID", "HERDR_TAB_ID", "HERDR_ENV")


def worker_env(env=None):
    """背景子程序的環境：去掉 herdr pane 變數並標記 OMMD_PUMP_WORKER=1。
    推進器（pump.sh）常在 herdr pane 內啟動（coordinator-watch.sh），pane 變數會讓 pr_lib.review_merge_denied 拒絕
    已合併 PR 的收尾（land_merged_tasks）；去掉 pane 變數的 worker 仍被放行（2026-12-12 起 review PASS 的合併改由 platform 執行，
    worker 不再合併 APPROVED 的 PR；其他 agent 執行 pr-merge.sh pr/*／task／fix 由 git-guard 擋；moda 工作階段的 base URL 不去掉，仍被拒絕）。
    HERDR_SOCKET_PATH 保留：review-start.sh 仍可呼叫 herdr。"""
    e = {k: v for k, v in (os.environ if env is None else env).items() if k not in PANE_VARS}
    e["OMMD_PUMP_WORKER"] = "1"
    return e


def spawn(cmd, log):
    with open(log, "a") as f:
        subprocess.Popen(cmd, stdin=subprocess.DEVNULL, stdout=f, stderr=subprocess.STDOUT, start_new_session=True, close_fds=True,
                         env=worker_env())


def scan(ctx, batch_state, now=None):
    now = now or time.time()
    ctx.pump_dir.mkdir(parents=True, exist_ok=True)
    started = ctx.pump_dir / "prq-scan.started"
    rows = read_results(ctx) or []
    res = results_path(ctx)
    fresh = any(ctx.review_file(r[0]).exists() and (not res.exists() or ctx.review_file(r[0]).stat().st_mtime > res.stat().st_mtime)
                and L.has_review_line(ctx, r[0]) for r in rows)
    if (fresh and older_than(started, 30, now)) or older_than(started, int(os.environ.get("PR_POLL") or 180), now):
        started.touch()
        spawn([sys.executable, "-I", str(Path(__file__).resolve()), "--root", str(ctx.root), "worker",
               "--batch-pending", "1" if batch_pending(ctx, batch_state) else "0"], ctx.pump_dir / "prq-worker.log")
    out = []
    herdr = {}   # tab／pane 清單：本輪第一次需要時查一次（D：herdr 查詢移出迴圈）
    approved = []   # PR APPROVED → 本輪合成一則推 platform（merge_push）
    for n, br, h, chk, act in rows:
        last = act or chk
        change = L.is_change_branch(br)
        if last.startswith("PR REJECTED") and last.endswith("-review-fail-coordinator.md"):
            f = last.rsplit(" ", 1)[-1]
            out.append((f"coord-prfail-{n}-{h[:12]}", 86400, L.COORD_PANE,
                        f"【回覆 coordinator】推進器（事實核對）：你的 PR #{n}（{br}，head {h[:12]}）review 不通過：{L.safe_text(last[len('PR REJECTED '):], 200)}。"
                        f"請 Read {f} 處理：在原分支修正後以 pr-open.sh 重推（新 head 會自動重新 review），或在 GitHub 關閉。合併只由 pr-merge.sh 執行，不要自行 gh pr merge。"))
        elif last.startswith("PR REJECTED") and last.endswith("-review-fail-pm.md") and change:
            f = Path(last.rsplit(" ", 1)[-1])
            if not L.pm_done(ctx, n, h):
                out.append((f"pm-taskprfail-{n}-{h[:12]}", 3600, L.REL_PM if L.is_rel_branch(br) else L.PM_PANE,
                            f"請執行 {f}（分支 {br} 的 PR #{n} 在 head {h} 不合併：對最新一段裁決修正（寫 verify-fail＋分類）／放行（Reply 寫「**放行：** {h}」）／撤下；"
                            f"需求面問題協同 SA；完成後在 Reply 區最後寫「**裁決完成：** {h} <日期時間>」）。不要自行 gh pr merge／close。"))
        elif RE_CONFLICT.match(chk) and change:
            if not herdr:
                herdr.update(herdr_lists())
            pane, label = swe_pane(ctx, br, herdr["tabs"], herdr["panes"])
            wt = L.worktree_of(ctx, br) or f"{ctx.root}-wt/{br}"
            rid = L.task_record(ctx, br).name[:-len("-merge-platform.md")]
            if pane:
                out.append((f"swe-taskconflict-{n}-{h[:12]}", 1800, pane,
                            f"推進器（事實核對）：你的分支 {br} 的 PR #{n}（head {h[:12]}）與 main 衝突，GitHub 無法合併。{conflict_steps(ctx, wt, rid)}"))
            else:
                conflict_return(ctx, br, n, h, wt, rid)
        elif last.startswith("PR FAIL"):
            k = zlib.crc32(last.split("（", 1)[0].encode())
            who = "變更分支的" if change else "coordinator 的"
            out.append((f"triage-prfail-{n}-{k}", 3600, L.REL_TRIAGE if L.is_rel_branch(br) else L.TRIAGE_PANE,
                        f"推進器（事實核對）：{who} PR #{n}（{br}）狀態檢查失敗：{L.safe_text(last[len('PR FAIL '):], 300)}。請查明處理（bash {ctx.root}/scripts/pr-merge.sh --status {br}）；"
                        "需使用者決策者以【上報使用者】送 coordinator。不要自行 gh pr merge／close。"))
        if change and (last.startswith("PR REJECTED") or last.startswith("PR FAIL")):
            k = zlib.crc32(last.split("（", 1)[0].encode())
            out.append((f"platform-taskfail-{n}-{h[:12]}-{k}", 3600, L.PLAT_PANE,
                        f"通知（只記錄、不動作）：分支 {br} 的 PR #{n}（head {h[:12]}）{'退回' if last.startswith('PR REJECTED') else '合併失敗'}："
                        f"{L.safe_text(last.split(' ', 2)[-1], 200)}。推進器已交負責方（swe-fix／PM／triage）。platform 不修、不合併、不 gh；"
                        f"之後收尾時在 {ctx.root}/docs/qa/{L.task_rid(br)}.md 一併記下這次退回。"))
        if chk == f"PR APPROVED #{n}" and not act and not merged_head(ctx, h):
            approved.append((n, br, h))
    if approved:
        out.insert(0, merge_push(ctx, approved))   # D-447-drive：持有者 APPROVED 立即送合併指令，不等整輪；合併指令排在同一 pane 推送清單最前面（每輪每 pane 只收一則）
    for f in sorted(ctx.handoff.glob("PR-*-done-platform.md")):
        if "**收尾完成" not in (L.reply_section(f) or ""):
            out.append((f"platform-{f.stem}", 1800, L.PLAT_PANE,
                        f"請執行 {f}（task PR 已由腳本合入 main：只做收尾——報告、清理任務 worktree／分支、通知 lead；不合併、不 build／test）。完成後在 Reply 區寫「**收尾完成：**」。"))
    for k, c, p, m in out:
        print(f"{k}\t{c}\t{p}\t{m}")
    return 0


def merged_head(ctx, h):
    """head h 已是 origin/main 或本機 main 的祖先（PR 已合入、結果檔還沒更新）→ True。查不到 commit → False。"""
    return any(ctx.git("merge-base", "--is-ancestor", h, ref)[0] == 0 for ref in ("refs/remotes/origin/main", "refs/heads/main"))


def merge_push(ctx, items):
    """PR APPROVED（items：[(n, 分支, head)]）→ 一則推 platform 依序執行 pr-merge.sh（使用者 2026-12-12：platform 合併；2026-12-24 一輪一則）。
    順序：擋出版的先（review_prio.priority），同級依編號。(key, 冷卻秒, pane, 訊息)。"""
    ids = review_prio.blocker_ids(ctx)
    items = sorted(items, key=lambda x: (review_prio.priority(ctx, x[1], ids)[0], int(x[0])))
    sig = hashlib.sha1(" ".join(sorted(f"{n}-{h}" for n, _, h in items)).encode()).hexdigest()[:12]
    steps = "；".join(f"{i}. PR #{n}（head {h[:12]}）：`bash {ctx.root}/scripts/pr-merge.sh {br} 2>&1 | tail -3`" for i, (n, br, h) in enumerate(items, 1))
    return (f"pr-merge-batch-{sig}", 600, L.PLAT_PANE,
            f"推進器（事實核對）：{len(items)} 張 PR review PASS、CI 通過、可自動合併。請依序 Bash：{steps}。"
            "每張回報最後一行：PR MERGED → 完成（task PR 另有 PR-<n>-done-platform.md 收尾單）；PR WAIT／PR FAIL／PR REJECTED → 記下、繼續下一張（各張獨立，推進器會再通知或交負責方）。"
            "不要直接 gh pr merge（閘門都在 pr-merge.sh 內）；本則訊息只跑一次，但推進器之後再推同一 PR 是新一輪（WAIT 原因可能已解除），要再跑，不要以「已跑過」略過。")


def herdr_lists():
    """{"tabs": [...], "panes": [...]}（查不到 → 空清單）。"""
    tabs = ((L.run_json(["herdr", "tab", "list", "--workspace", L.WS]) or {}).get("result") or {}).get("tabs") or []
    panes = ((L.run_json(["herdr", "pane", "list", "--workspace", L.WS]) or {}).get("result") or {}).get("panes") or []
    return {"tabs": tabs if isinstance(tabs, list) else [], "panes": panes if isinstance(panes, list) else []}


def conflict_steps(ctx, wt, rid):
    return (f"在 worktree {wt} 執行 `git -C {wt} merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），"
            f"`git -C {wt} commit`，再在該 worktree 內 `python3 -I {ctx.root}/scripts/py/task_pr.py open {rid}` 重推（同一張 PR 更新，review 重審新 head）。"
            "腳本與 platform 不代解衝突；不要自行 gh。")


def dispatch_branch(ctx, lb, wts):
    """swe tab <lb> 的最新派工單（handoff/*-<lb>.md，依修改時間）指向的分支：單上「分支」欄提到、本機存在的分支 →
    「**Worktree:**」欄的 worktree 分支 → 「Task ID」＋ refs/heads/<TaskID>-<lb>。找不到 → ""。"""
    cands = sorted((p for p in ctx.handoff.glob(f"*-{lb}.md") if p.is_file() and not p.name.endswith(f"-rel-{lb}.md")), key=lambda p: p.stat().st_mtime, reverse=True)
    if not cands:
        return ""
    text = cands[0].read_text(encoding="utf-8", errors="replace")
    for m in L.RID_BRANCH_RE.finditer(text):
        if ctx.git("rev-parse", "-q", "--verify", f"refs/heads/{m.group(1)}")[0] == 0:
            return m.group(1)
    m = re.search(r"(?m)^\*\*Worktree(?: path)?(?:：|:)\*\*\s*`?([^`\s]+)", text)
    if m:
        w = m.group(1).rstrip("/")
        w = w[:-len("/" + ctx.rs)] if w.endswith("/" + ctx.rs) else w
        b = next((b for x, b in wts if x == w), "")
        if b:
            return b
    m = re.search(rf"Task ID:\**\s*({L.TASK_RE})", text)
    if m and ctx.git("rev-parse", "-q", "--verify", f"refs/heads/{m.group(1)}-{lb}")[0] == 0:
        return f"{m.group(1)}-{lb}"
    return ""


def swe_pane(ctx, br, tabs, panes):
    """負責分支 br 的 swe tab → (pane, label)；沒有 → ("", "")。只認最新派工單指向 br 的開著的 swe／rel-swe tab（swe-ommd 試跑除外；2026-12-10 B2）。"""
    wts = L.worktree_list(ctx)
    for t in tabs:
        lb = (t or {}).get("label") or "" if isinstance(t, dict) else ""
        if not re.fullmatch(r"(rel-)?swe-[A-Za-z0-9._-]+", lb) or lb == "swe-ommd" or dispatch_branch(ctx, lb, wts) != br:
            continue
        pane = next((p.get("pane_id") for p in panes if isinstance(p, dict) and p.get("tab_id") == t.get("tab_id")), "")
        if pane:
            return pane, lb
    return "", ""


def conflict_return(ctx, br, n, h, wt, rid):
    """沒有 swe tab 負責 → 在 <ID>-verify-fail.md 追加衝突退回段（同一 head 一次）；推進器規則 10 依 verify-fail 以 swe-fix-start.sh 開 swe。
    寫單（含輪數上限的 lead 單）前以 pr_live 重查 GitHub：head 已變或已可合併 → 不寫（2026-12-22 #603）。"""
    vf = L.verify_fail_of(ctx, br)
    mark = f"PR #{n} 與 main 衝突（head {h}）"
    try:
        old = vf.read_text(encoding="utf-8")
    except OSError:
        old = None
    if old is not None and mark in old:
        return
    ok = ctx.pump_dir / f"conflict-live-{n}-{h[:12]}"   # 此 head 已重查確認過衝突（輪數上限停下時每輪仍會走到這裡，不重複查 gh）
    live = (h, "CONFLICTING") if ok.exists() else pr_live(n)   # 結果檔可能是同一輪稍早、甚至上一輪的（2026-12-22 #603 重推 6367aa747 已可合併，仍對舊 head ae3fbfa95 寫退回單）
    if live[0] != h or live[1] == "MERGEABLE":
        seen = ctx.pump_dir / f"conflict-skip-{n}-{h[:12]}-{live[0][:12] or 'none'}-{live[1] or 'none'}"
        if not seen.exists():   # 同一情況只記一次 log（scan 每輪都會走到，直到 worker 更新結果檔）
            seen.touch()
            ctx.log("pump", f"{br} PR #{n} 衝突退回單不寫：重查 GitHub head {(live[0] or '查不到')[:12]}、mergeable {live[1] or '查不到'}（結果檔 head {h[:12]}）")
        return
    ok.touch()
    if old is not None and L.round_limit(ctx, vf, n, h, "與 main 衝突", br):
        return
    block = "\n".join([
        f"**來源：** 推進器（pr_pump.py scan）：分支 `{br}` 的 {mark}，GitHub 無法合併；沒有開著的 swe tab 負責此分支", CONFLICT_MARK, "",
        f"**建議修正點**：{conflict_steps(ctx, wt, rid)}", "", "**分類：** 實作缺陷", ""])
    if old is None:
        vf.write_text(f"**Task ID:** {rid}\n" + block, encoding="utf-8")
    else:
        with open(vf, "a", encoding="utf-8") as f:
            f.write(f"\n## 重驗：{mark}\n" + block)
    ctx.log("pump", f"{br} PR #{n} 與 main 衝突、沒有 swe tab → 衝突退回單 {vf}（規則 10 以 swe-fix-start.sh 開 swe）")


def pr_live(n):
    """寫衝突退回單前重查（lead 2026-12-22 23:44）：GitHub 上 PR #n 目前的 (headRefOid, mergeable)；查不到 → ("", "")。
    head 已變、mergeable＝MERGEABLE 或查不到 → 本輪不寫（下一輪重查）；head 相同且 CONFLICTING／UNKNOWN → 照寫
    （UNKNOWN 時 pr_merge.py 已以本機 merge-tree 判定衝突，2026-12-14 #129）。"""
    j = L.run_json(["gh", "pr", "view", str(n), "--json", "headRefOid,mergeable"], timeout=60)
    if not isinstance(j, dict):
        return "", ""
    return str(j.get("headRefOid") or ""), str(j.get("mergeable") or "")


def worker(ctx, pending, now=None):
    ctx.pump_dir.mkdir(parents=True, exist_ok=True)
    lock = open(ctx.pump_dir / "prq.lock", "w")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        return 0
    now = now or time.time()
    old = {r[0]: r for r in (read_results(ctx) or [])}
    me = L.gh_login()
    rc = 0 if me else 1
    prs = L.run_json(["gh", "pr", "list", "--state", "open", "--limit", "100", "--json",
                      "number,headRefName,headRefOid,author,isCrossRepository,baseRefName"], timeout=120)
    if rc or not me or not isinstance(prs, list):
        ctx.log("pump", f"pr/* PR 掃描失敗（gh api user rc={rc}、gh pr list {'OK' if isinstance(prs, list) else '失敗'}），沿用上一輪結果")
        return 1
    cand = sorted((p for p in prs if L.own_task_pr(p, me) or (L.PR_RE.match(p.get("headRefName") or "") and p.get("baseRefName") == "main" and L.own_pr(p, me))),
                  key=lambda p: int(p["number"]))
    os.environ["PR_GH_LOGIN"] = me   # 子程序（pr-merge.sh／pr-land.sh）沿用，不再各自查 gh api user／repo view
    repo = L.gh_repo()
    if repo:
        os.environ["PRLAND_REPO"] = repo
    pr_merge = str(ctx.root / "scripts" / "pr-merge.sh")
    waiting = []   # 等 review 的 (開始等的時間, 編號, n, 分支, head)
    rows = []
    for p in cand:
        n, br = str(p["number"]), p["headRefName"]
        chk = L.last_line(L.run(["bash", pr_merge, "--check", br], timeout=600)[1])
        act = ""
        m = RE_WAIT.match(chk)
        if m and m.group(1) == n and not L.review_verdict(ctx, n, m.group(2)):
            h = m.group(2)
            wmark = ctx.pump_dir / f"review-wait-{n}-{h[:12]}"   # 此 head 開始等 review 的時間（先到先審）
            if not wmark.exists():
                wmark.touch()
            waiting.append((wmark.stat().st_mtime, int(n), n, br, h))
        # PR APPROVED：不在 worker 合併（2026-12-12 改由 platform 合併）；scan 依結果列推 platform（merge_push）
        h = p.get("headRefOid") or ""
        if n not in old or old[n][3] != chk:
            ctx.log("pump", f"pr/* PR #{n}（{br}）狀態：{chk[:300]}")
        rows.append((n, br, h, chk.replace("\t", " "), act.replace("\t", " ")))
    # 審查分頁名額（REVIEW_CAP）：擋出版 → lead 優先清單 → 一般，同級等最久的先審（2026-12-14：原依 PR 編號，被退回重推的舊編號 task PR 每輪插隊，#112～#115 等 2 小時；
    # 2026-12-23 #615 擋出版卻排在 10 張一般 PR 之後 → review_prio.order；2026-12-24 REVIEW-PRIO-lead-list 加 lead 清單）
    # 審查分頁上限 REVIEW_CAP（review_slots.dispatch 在鎖內判定空位與去重）；批次待審時不開 pr/* 分頁（批次優先）。
    if waiting and not pending:
        cands = [(br, n, h) for _, _, n, br, h in review_prio.order(ctx, waiting, now) if not review_stuck.gated(ctx, n, h)]   # 同一 head 卡住被回收 2 次 → 已交 coordinator，不佔佇列
        opened, _stop = review_slots.dispatch(ctx, cands, now, lambda cmd: spawn(cmd, ctx.coord / "review-start.log"))
        for n, br in opened:
            why = review_prio.reason(ctx, n, br, now) or "等最久者先審"
            ctx.log("pump", f"pr/* PR #{n}（{br}）等 review → review-start.sh（背景；{why}）")
    rows += land_merged_tasks(ctx, me, pr_merge, now)
    main_ci(ctx, now)
    tmp = results_path(ctx).with_suffix(".tmp")
    tmp.write_text("".join("\t".join(r) + "\n" for r in rows), encoding="utf-8")
    os.replace(tmp, results_path(ctx))
    return 0


def merged_age(s, now):
    """GitHub mergedAt（ISO 8601）→ 距今秒數；解析不到 → None（2026-12-10 B8：不當成 0）。"""
    try:
        t = datetime.datetime.fromisoformat((s or "").replace("Z", "+00:00"))
    except ValueError:
        return None
    return None if t.tzinfo is None else now - t.timestamp()


def land_merged_tasks(ctx, me, pr_merge, now):
    """最近合併、還沒收尾（.pump/task-landed-<n> 不存在）的變更分支 PR → pr-merge.sh <分支>（同步本機 main、platform 收尾單、觸發出版）。
    只取 own_task_pr（head 為 task／fix 分支；pr/* 由 pr-land.sh 處理）；--limit 200（30 筆在 pr/* 合併多時會漏）。"""
    prs = L.run_json(["gh", "pr", "list", "--state", "merged", "--base", "main", "--limit", "200", "--json",
                      "number,headRefName,headRefOid,author,isCrossRepository,baseRefName,mergedAt"], timeout=120)
    rows = []
    for p in prs if isinstance(prs, list) else []:
        br, n = p.get("headRefName") or "", str(p.get("number") or "")
        if not (n.isdigit() and L.own_task_pr(p, me)) or (ctx.pump_dir / f"task-landed-{n}").exists():
            continue
        age = merged_age(p.get("mergedAt"), now)
        if age is None:
            warn = ctx.pump_dir / f"task-mergedat-warn-{n}"
            if not warn.exists():
                warn.touch()
                ctx.log("pump", f"警告：task PR #{n}（{br}）的 mergedAt 無法解析（{L.safe_text(str(p.get('mergedAt')), 40)}），不自動收尾；請 platform 查明後手動 bash {ctx.root}/scripts/pr-merge.sh {br}")
            continue
        if age > MERGED_DAYS * 86400:
            continue
        act, mtry = "", ctx.pump_dir / f"prmerge-try-{n}"
        if older_than(mtry, 600, now):
            mtry.touch()
            act = L.last_line(L.run(["bash", pr_merge, br], timeout=900)[1])
            ctx.log("pump", f"task PR #{n}（{br}）已在 GitHub 合併 → pr-merge.sh 收尾：{act[:300]}")
        rows.append((n, br, p.get("headRefOid") or "", "PR MERGED（未收尾）", act.replace("\t", " ")))
    return rows


def main_ci(ctx, now):
    """合入後 main 的 CI（2026-12-10 C4）：task-landed-<n> 記錄的 merge commit 的 main push run 失敗、且相對合併前基準是新失敗 → triage 單。不自動 revert。"""
    for mk in sorted(ctx.pump_dir.glob("task-landed-*")):
        n = mk.name[len("task-landed-"):]
        done, tr = ctx.pump_dir / f"task-mainci-{n}", ctx.pump_dir / f"task-mainci-try-{n}"
        if not n.isdigit() or done.exists() or now - mk.stat().st_mtime > MERGED_DAYS * 86400 or not older_than(tr, 600, now):
            continue
        M = mk.read_text(encoding="utf-8", errors="replace").strip()
        if not re.fullmatch(r"[0-9a-f]{40}", M):
            continue
        tr.touch()
        rc, o, e = L.run(["bash", str(ctx.root / "scripts" / "ci-result.sh"), "--sha", M, "--timeout", "0", "--baseline", f"{M}^1"], timeout=600)
        last = L.safe_text(L.last_line(o or e), 300)
        if rc == 0:
            done.write_text(f"PASS {last}\n", encoding="utf-8")
        elif rc == 1:
            t = main_broken.triage_ticket(ctx, f"MAIN-CI-fail-{M[:12]}", "推進器（pr_pump.py worker，自動）", [
                f"**Background:** task／fix PR #{n} 合入 main（merge commit {M}）後，main push 的 CI 失敗，且相對合併前的基準（{M}^1）是新失敗：",
                f"> {last}"], [
                f"Bash `bash {ctx.root}/scripts/ci-result.sh --sha {M} --timeout 0 --baseline {M}^1 2>&1 | tail -30`，貼真實輸出。",
                f"裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C {ctx.root} show --stat {M}` 看合入內容。",
                "裁決與派出的單寫在本單 Reply。"])
            if t:
                ctx.log("pump", f"main CI 在 PR #{n} 合入（{M[:7]}）後轉紅：{last} → {t}")
            done.write_text(f"FAIL {last}\n", encoding="utf-8")


def record_heads(ctx):
    """PR 紀錄（handoff/ 與 handoff/archive/ 的 *-merge-platform.md，含 BODY_MARK）的「**Head：**」集合。"""
    out = set()
    for d in (ctx.handoff, ctx.handoff / "archive"):
        for p in d.glob("*-merge-platform.md"):
            try:
                text = p.read_text(encoding="utf-8", errors="replace")
            except OSError:
                continue
            if L.BODY_MARK in text:
                out.update(re.findall(r"(?m)^\*\*Head(?:：|:)\*\*\s*([0-9a-f]{40})\s*$", text.partition(L.BODY_MARK)[0]))
    return out


def landed_merges(ctx):
    out = set()
    for p in ctx.pump_dir.glob("task-landed-*"):
        try:
            out.add(p.read_text(encoding="utf-8", errors="replace").strip())
        except OSError:
            pass
    return out


def main_direct(ctx, since):
    """規則 7b：最近 24 小時 main 第一親代上非經 PR／批次合入的程式碼變動（見檔頭 main-direct）。→ 串接的摘要（空＝沒有）。"""
    st = {"heads": None, "landed": None, "seen": set()}
    out = []
    _md_walk(ctx, since, ["main"], st, out)
    return "".join(out)


def _md_walk(ctx, since, revs, st, out):
    """沿 revs 的第一親代歷史找動到程式碼的 commit，未經 PR 者追加到 out；⑤ 合併 commit 的程式碼與第二親代相同 → 改沿第二親代那側遞迴。"""
    paths = (f"{ctx.rs}/crates", f"{ctx.rs}/Cargo.toml", f"{ctx.rs}/Cargo.lock")
    rc, o, _ = ctx.git("log", "--first-parent", "--since=24.hours", "--format=%ct%x09%H%x09%s", *revs, "--", *paths)
    if rc:
        return
    for line in o.splitlines():
        f = line.split("\t", 2)
        if len(f) < 3 or not f[0].isdigit() or int(f[0]) < since or f[1] in st["seen"]:
            continue
        ct, c, subj = int(f[0]), f[1], f[2]
        st["seen"].add(c)
        if re.search(r"batch-[0-9]{8}-[0-9]{4}", subj) or re.match(r"^Merge branch .develop.", subj):
            continue
        if st["heads"] is None:
            st["heads"], st["landed"] = record_heads(ctx), landed_merges(ctx)
        ps = ctx.git("rev-list", "--parents", "-n1", c)[1].split()[1:]
        p2 = ps[1] if len(ps) > 1 else ""
        if c in st["landed"] or p2 in st["heads"] or p2 in st["landed"]:
            continue
        if p2 and ctx.git("merge-base", "--is-ancestor", p2, "refs/remotes/origin/main")[0] == 0:
            continue   # ④ 本機 main 同步 commit（main_sync.py、pr-land.sh）：第二親代來自 GitHub main，程式碼已在 GitHub 端經 PR 合入
        if p2 and ctx.git("merge-base", "--is-ancestor", ps[0], p2)[0] and ctx.git("diff", "--quiet", p2, c, "--", *paths)[0] == 0:
            # ⑤ 第一親代那側有自己的 commit（如 changelog 分支併 main 後快轉）但沒帶進程式碼：不報這個合併，改查第二親代那側獨有的第一親代歷史
            _md_walk(ctx, since, [p2, f"^{ps[0]}"], st, out)
            continue
        out.append(f"{time.strftime('%H:%M', time.localtime(ct))} {c[:7]}「{subj[:60]}」；")


def metrics(ctx, now=None):
    now = now or time.time()
    rows = read_results(ctx) or []
    open_n = sum(1 for r in rows if L.is_change_branch(r[1]) and not r[3].startswith("PR MERGED"))
    merged = sum(1 for p in ctx.pump_dir.glob("task-landed-*") if now - p.stat().st_mtime < 86400)
    return json.dumps({"open_task_prs": open_n, "merged_24h": merged}, ensure_ascii=False)


_FETCH = object()


def review_tabs(ctx, batch_file, now=None, panes=_FETCH):
    """規則 10c 逐分頁判斷（2026-12-24 多分頁）：每個有 pane 的紀錄 → 一行 `<action>\t<tab>\t<pane>\t<n>\t<head>`，
    action：close（判定已成立，閒置或寫入滿 grace 由呼叫端判）｜nudge（開工 ≥120 秒、仍無判定且審查對象在進行中，閒置時由呼叫端催）｜close（審查對象已不在進行中）｜abort（已回收）。
    卡住／逾時在此直接回收（review_stuck.check，逐分頁；不影響其他分頁）。tab 為 -（herdr 查不到）→ 呼叫端不動作。紀錄讀不到 → 不輸出。"""
    now = now or time.time()
    try:
        recs = L.read_recs(ctx)
    except S.StateError:
        return []
    if not any(r.pane != "-" for r in recs):   # 沒有分頁 → 不查 herdr
        return []
    if panes is _FETCH:
        panes = L.herdr_panes()   # pump.sh 已取得 pane 列表時以 --panes-stdin 傳入，這裡不再呼叫
    out = []
    for rec in recs:
        if rec.pane == "-":
            continue
        tab = next((p.get("tab_id") for p in panes or [] if isinstance(p, dict) and p.get("pane_id") == rec.pane), "") or "-"
        n, h, who = rec.n, rec.head, rec.who
        age = now - rec.epoch
        if L.review_verdict(ctx, n, h):
            act = "close"
        elif review_stuck.check(ctx, rec, now, panes):   # blocked ≥ REVIEW_BLOCK_MAX 或開工 ≥ REVIEW_MAX_AGE 仍無判定 → 已擷取畫面、關該分頁、記次數
            out.append(f"abort\t{tab}\t{rec.pane}\t{n}\t{h}")
            continue
        elif age < 120:
            continue
        elif L.PR_RE.match(who) or L.is_change_branch(who):
            rows = read_results(ctx)
            act = "nudge" if rows is None or any(r[0] == n and r[2] == h for r in rows) else "close"
        else:
            act = "nudge" if batch_file == str(ctx.handoff / f"BATCH-{who}-platform.md") else "close"
        out.append(f"{act}\t{tab}\t{rec.pane}\t{n}\t{h}")
    return out


def main(argv):
    if len(argv) < 3 or argv[0] != "--root":
        print("用法：pr_pump.py --root R scan|worker|review-tabs …", file=sys.stderr)
        return 2
    ctx, cmd, a = L.Ctx(argv[1]), argv[2], argv[3:]
    if cmd == "scan" and len(a) == 2 and a[0] == "--batch-state":
        return scan(ctx, a[1])
    if cmd == "worker" and len(a) == 2 and a[0] == "--batch-pending":
        return worker(ctx, a[1] == "1")
    if cmd == "review-tabs" and (len(a) == 2 or len(a) == 3 and a[2] == "--panes-stdin") and a[0] == "--batch-file":
        panes = _FETCH
        if len(a) == 3:   # stdin：herdr pane list 的 JSON（pump.sh 本輪已有，省一次 herdr 呼叫）
            try:
                panes = (json.loads(sys.stdin.read()).get("result") or {}).get("panes")
            except (ValueError, AttributeError):
                panes = None
        for line in review_tabs(ctx, a[1], panes=panes):
            print(line)
        return 0
    if cmd == "main-direct" and len(a) == 2 and a[0] == "--since-epoch" and a[1].isdigit():
        print(main_direct(ctx, int(a[1])))
        return 0
    if cmd == "metrics" and not a:
        print(metrics(ctx))
        return 0
    print(f"pr_pump.py：未知子命令或參數不符：{cmd}", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

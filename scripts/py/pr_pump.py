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
        PR WAIT（無附註）且目前 head 沒有成立的判定 → review-start.sh（背景）。單一實例：review tab 在跑、本輪已開過一個、
          或批次 PR 正在等 review（--batch-state 為 WAIT 且無判定：批次優先）→ 不開，排到下一輪（依編號順序，舊的先審）；
          同一 head 每 600 秒最多試一次（review-try-<n>-<head 12>，與批次共用）。
        PR APPROVED（review PASS、auto、PRLAND_REVIEW=1 pr-land.sh --check 為 READY）→ pr-merge.sh pr/<slug>（一般模式：
          PRLAND_REVIEW=1 pr-land.sh <n> 合併並同步本機 main；同一 PR 每 600 秒最多一次）。
        PR WAIT … user-merge／pr-land：…、PR REJECTED、PR FAIL → 只記錄（狀態改變才寫 log）。
規則 10b-pr 也處理 swe 的 task PR（head 分支 <TaskID>-…，pr_lib.is_task_branch；PR-PER-TASK，使用者 2026-12-09）：沿用同一個 review tab、
  判定保存、worker_env、節流；pr-merge.sh 的 task 流程見 pr_merge.py 檔頭。另外：
    - worker 另查最近合併的 task PR（gh pr list --state merged，mergedAt 7 天內、本 repo 帳號、非 fork、base main），沒有收尾標記
      .pump/task-landed-<n> 的 → pr-merge.sh <分支>（一般模式：同步本機 main、寫 platform 收尾單、觸發出版；同一 PR 600 秒一次）。
      涵蓋使用者在 GitHub 按 Merge（user-merge）與合併後被中斷。
    - scan 依結果推送：PR WAIT … conflict → 推該任務的 swe tab（分支 <TaskID>-<label> 的 label tab，或有 handoff/<TaskID>-<label>.md 的開著的 swe tab）
      在自己的 worktree 併 main、解衝突、以 task_pr.py 重推；沒有 swe tab → 推 lead（同一 head 30 分鐘一次）。
      PR REJECTED … PR-<n>-review-fail-pm.md（使用者退回）→ 推 PM（Reply 區有「**裁決完成：**」就停）。
      PR REJECTED … verify-fail（merge-guard／CI／review FAIL）→ 不推：推進器規則 10 依 verify-fail 以 swe-fix-start.sh 開 swe 修。
    - scan 另掃 handoff/PR-<n>-done-platform.md（pr_merge.py 合入後寫）：Reply 區沒有「**收尾完成：**」→ 推 platform 執行（30 分鐘一次）。
  review-tab（規則 10c 的判斷；pump.sh 負責 herdr 關 tab／推送）：讀開工紀錄 → 印 close｜nudge｜none：
    判定已成立 → close；審查對象已不在進行中且 tab 已開 ≥120 秒 → close（批次：handoff/BATCH-<id>-platform.md 不是進行中的批次單；
    pr/*：上一輪結果中該 PR 已不是 OPEN 或 head 已變動；結果檔不存在 → 視為進行中）；未判定且已開 ≥120 秒 → nudge；其他 → none。
用法：pr_pump.py --root R scan --batch-state "<批次 PR 狀態行>"
      pr_pump.py --root R worker --batch-pending 0|1
      pr_pump.py --root R review-tab --batch-file "<進行中的批次交接單>"
"""
import calendar
import fcntl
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

RE_WAIT = re.compile(r"^PR WAIT #([0-9]+) \S+ ([0-9a-f]{40})$")
RE_CONFLICT = re.compile(r"^PR WAIT #([0-9]+) \S+ ([0-9a-f]{40}) conflict")
MERGED_DAYS = 7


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
    PRLAND_REVIEW；由推進器 spawn、去掉 pane 變數的 worker 是唯一能以 review PASS 合併的路徑（agent 直接執行
    pr-merge.sh pr/*／帶 PRLAND_REVIEW 的 pr-land.sh 由 git-guard 擋；moda 工作階段的 base URL 不去掉，仍被拒絕）。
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
    for n, br, h, chk, act in rows:
        last = act or chk
        if last.startswith("PR REJECTED") and last.endswith("-review-fail-coordinator.md"):
            f = last.rsplit(" ", 1)[-1]
            out.append((f"coord-prfail-{n}-{h[:12]}", 86400, L.COORD_PANE,
                        f"【回覆 coordinator】推進器（事實核對）：你的 PR #{n}（{br}，head {h[:12]}）review 不通過：{L_safe(last[len('PR REJECTED '):], 200)}。"
                        f"請 Read {f} 處理：在原分支修正後以 pr-open.sh 重推（新 head 會自動重新 review），或在 GitHub 關閉。合併只由 pr-merge.sh 執行，不要自行 gh pr merge。"))
        elif last.startswith("PR REJECTED") and last.endswith("-review-fail-pm.md") and L.is_task_branch(br):
            f = Path(last.rsplit(" ", 1)[-1])
            if "**裁決完成" not in (L.reply_section(f) or ""):
                out.append((f"pm-taskprfail-{n}", 3600, L.PM_PANE,
                            f"請執行 {f}（任務分支 {br} 的 PR #{n} 不合併：逐項裁決修正（寫 verify-fail＋分類）／放行／撤下；需求面問題協同 SA；完成後在 Reply 區最後寫「**裁決完成：**」行）。不要自行 gh pr merge／close。"))
        elif RE_CONFLICT.match(chk) and L.is_task_branch(br):
            pane, label = swe_pane(ctx, br)
            wt = L.worktree_of(ctx, br) or f"{ctx.root}-wt/{br}"
            rid = L.task_record(ctx, br).name[:-len("-merge-platform.md")]
            steps = (f"在 worktree {wt} 執行 `git -C {wt} merge main`（不要 rebase／force），解衝突（codemod 改檔），`cd {wt}/{ctx.rs} && cargo check --workspace`，"
                     f"`git -C {wt} commit`，再 `python3 -I {ctx.root}/scripts/py/task_pr.py open {rid}` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。")
            if pane:
                out.append((f"swe-taskconflict-{n}-{h[:12]}", 1800, pane,
                            f"推進器（事實核對）：你的任務分支 {br} 的 PR #{n}（head {h[:12]}）與 main 衝突，GitHub 無法合併。{steps}"))
            else:
                out.append((f"lead-taskconflict-{n}-{h[:12]}", 1800, L.LEAD_PANE,
                            f"推進器（事實核對）：任務分支 {br} 的 PR #{n}（head {h[:12]}）與 main 衝突，該任務沒有開著的 swe tab（{label or '找不到'}）。"
                            f"請派 swe（cwd＝{wt}）接手：{steps}"))
        elif last.startswith("PR FAIL"):
            k = zlib.crc32(last.split("（", 1)[0].encode())
            who = "任務分支的" if L.is_task_branch(br) else "coordinator 的"
            out.append((f"triage-prfail-{n}-{k}", 3600, L.TRIAGE_PANE,
                        f"推進器（事實核對）：{who} PR #{n}（{br}）狀態檢查失敗：{L_safe(last[len('PR FAIL '):], 300)}。請查明處理（bash {ctx.root}/scripts/pr-merge.sh --status {br}）；"
                        "需使用者決策者以【上報使用者】送 coordinator。不要自行 gh pr merge／close。"))
    for f in sorted(ctx.handoff.glob("PR-*-done-platform.md")):
        if "**收尾完成" not in (L.reply_section(f) or ""):
            out.append((f"platform-{f.stem}", 1800, L.PLAT_PANE,
                        f"請執行 {f}（task PR 已由腳本合入 main：只做收尾——報告、清理任務 worktree／分支、通知 lead；不合併、不 build／test）。完成後在 Reply 區寫「**收尾完成：**」。"))
    for k, c, p, m in out:
        print(f"{k}\t{c}\t{p}\t{m}")
    return 0


def L_safe(s, k):
    return L.safe_text(s, k)


def swe_pane(ctx, br):
    """task 分支的 swe tab → (pane, label)；沒有 → ("", "")。label＝分支結尾的 swe-*，或開著的 swe tab 有 handoff/<ID>-<label>.md 派工單（新的優先）。"""
    tabs = (L.run_json(["herdr", "tab", "list", "--workspace", L.WS]) or {}).get("result", {}).get("tabs") or []
    panes = (L.run_json(["herdr", "pane", "list", "--workspace", L.WS]) or {}).get("result", {}).get("panes") or []
    tid = L.task_id(br)
    best = None
    for t in tabs if isinstance(tabs, list) else []:
        lb = (t or {}).get("label") or ""
        if not re.fullmatch(r"swe-[A-Za-z0-9._-]+", lb) or lb == "swe-ommd":
            continue
        tk = ctx.handoff / f"{tid}-{lb}.md"
        score = 2e12 if br.endswith(f"-{lb}") else (tk.stat().st_mtime if tk.exists() else None)
        if score is not None and (best is None or score > best[0]):
            best = (score, t.get("tab_id"), lb)
    if not best:
        return "", ""
    pane = next((p.get("pane_id") for p in panes if isinstance(p, dict) and p.get("tab_id") == best[1]), "")
    return (pane or ""), best[2]


def last_line(rc_out):
    return L.last_line(rc_out[1])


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
    rc2, o, _ = L.run(["gh", "pr", "list", "--state", "open", "--limit", "100", "--json",
                       "number,headRefName,headRefOid,author,isCrossRepository,baseRefName"], timeout=120)
    try:
        prs = json.loads(o) if rc2 == 0 else None
    except ValueError:
        prs = None
    if rc or not me or not isinstance(prs, list):
        ctx.log("pump", f"pr/* PR 掃描失敗（gh api user rc={rc}、gh pr list rc={rc2}），沿用上一輪結果")
        return 1
    cand = sorted((p for p in prs if (L.PR_RE.match(p.get("headRefName") or "") or L.is_task_branch(p.get("headRefName")))
                   and p.get("isCrossRepository") is False
                   and p.get("baseRefName") == "main" and L.own_pr(p, me)),
                  key=lambda p: int(p["number"]))
    os.environ["PR_GH_LOGIN"] = me   # 子程序（pr-merge.sh／pr-land.sh）沿用，不再各自查 gh api user／repo view
    repo = L.gh_repo()
    if repo:
        os.environ["PRLAND_REPO"] = repo
    pr_merge = str(ctx.root / "scripts" / "pr-merge.sh")
    review_start = str(ctx.root / "scripts" / "review-start.sh")
    busy = None   # 單一實例：需要開 review 時才查（review_running 會呼叫 herdr）
    rows = []
    for p in cand:
        n, br = str(p["number"]), p["headRefName"]
        chk = last_line(L.run(["bash", pr_merge, "--check", br], timeout=600))
        act = ""
        m = RE_WAIT.match(chk)
        if m and m.group(1) == n and not L.review_verdict(ctx, n, m.group(2)):
            h = m.group(2)
            rtry = ctx.pump_dir / f"review-try-{n}-{h[:12]}"
            if busy is None:
                busy = pending or L.review_running(ctx)
            if busy:
                act = ""   # 單一實例：排到下一輪
            elif older_than(rtry, 600, now):
                rtry.touch()
                busy = True
                spawn(["bash", review_start, br, n, h], ctx.coord / "review-start.log")
                ctx.log("pump", f"pr/* PR #{n}（{br}）等 review → review-start.sh（背景）")
        elif chk == f"PR APPROVED #{n}":
            mtry = ctx.pump_dir / f"prmerge-try-{n}"
            if older_than(mtry, 600, now):
                mtry.touch()
                act = last_line(L.run(["bash", pr_merge, br], timeout=900))
                ctx.log("pump", f"pr/* PR #{n}（{br}）review 通過 → pr-merge.sh：{act[:300]}")
        h = p.get("headRefOid") or ""
        if n not in old or old[n][3] != chk:
            ctx.log("pump", f"pr/* PR #{n}（{br}）狀態：{chk[:300]}")
        rows.append((n, br, h, chk.replace("\t", " "), act.replace("\t", " ")))
    rows += land_merged_tasks(ctx, me, pr_merge, now)
    tmp = results_path(ctx).with_suffix(".tmp")
    tmp.write_text("".join("\t".join(r) + "\n" for r in rows), encoding="utf-8")
    os.replace(tmp, results_path(ctx))
    return 0


def land_merged_tasks(ctx, me, pr_merge, now):
    """最近合併、還沒收尾（.pump/task-landed-<n> 不存在）的 task PR → pr-merge.sh <分支>（同步本機 main、platform 收尾單、觸發出版）。"""
    rc, o, _ = L.run(["gh", "pr", "list", "--state", "merged", "--base", "main", "--limit", "30", "--json",
                      "number,headRefName,headRefOid,author,isCrossRepository,baseRefName,mergedAt"], timeout=120)
    try:
        prs = json.loads(o) if rc == 0 else []
    except ValueError:
        prs = []
    rows = []
    for p in prs if isinstance(prs, list) else []:
        br, n = p.get("headRefName") or "", str(p.get("number") or "")
        if not (n.isdigit() and L.is_task_branch(br) and p.get("isCrossRepository") is False and p.get("baseRefName") == "main" and L.own_pr(p, me)):
            continue
        try:
            age = now - calendar.timegm(time.strptime(p.get("mergedAt") or "", "%Y-%m-%dT%H:%M:%SZ"))
        except ValueError:
            age = 0
        if age > MERGED_DAYS * 86400 or (ctx.pump_dir / f"task-landed-{n}").exists():
            continue
        act, mtry = "", ctx.pump_dir / f"prmerge-try-{n}"
        if older_than(mtry, 600, now):
            mtry.touch()
            act = last_line(L.run(["bash", pr_merge, br], timeout=900))
            ctx.log("pump", f"task PR #{n}（{br}）已在 GitHub 合併 → pr-merge.sh 收尾：{act[:300]}")
        rows.append((n, br, p.get("headRefOid") or "", "PR MERGED（未收尾）", act.replace("\t", " ")))
    return rows


def review_tab(ctx, batch_file, now=None):
    rec = L.read_rec(ctx)
    if not rec or rec[2] == "-":
        return "none"
    n, h, t = rec[0], rec[1], rec[3]
    who = rec[4] if len(rec) > 4 else ""
    try:
        age = (now or time.time()) - int(t)
    except ValueError:
        age = 0
    if L.review_verdict(ctx, n, h):
        return "close"
    if L.PR_RE.match(who) or L.is_task_branch(who):
        rows = read_results(ctx)
        active = rows is None or any(r[0] == n and r[2] == h for r in rows)
    else:
        active = batch_file == str(ctx.handoff / f"BATCH-{who}-platform.md")
    if age >= 120:
        return "nudge" if active else "close"
    return "none"


def main(argv):
    if len(argv) < 3 or argv[0] != "--root":
        print("用法：pr_pump.py --root R scan|worker|review-tab …", file=sys.stderr)
        return 2
    ctx, cmd, a = L.Ctx(argv[1]), argv[2], argv[3:]
    if cmd == "scan" and len(a) == 2 and a[0] == "--batch-state":
        return scan(ctx, a[1])
    if cmd == "worker" and len(a) == 2 and a[0] == "--batch-pending":
        return worker(ctx, a[1] == "1")
    if cmd == "review-tab" and len(a) == 2 and a[0] == "--batch-file":
        print(review_tab(ctx, a[1]))
        return 0
    print(f"pr_pump.py：未知子命令或參數不符：{cmd}", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

#!/usr/bin/env -S python3 -I
"""合併結果編譯檢查（pr_merge.py 的 task／fix 流程在回 PR APPROVED／合併前呼叫 gate；2026-12-31 handoff/PROC-pr-merge-merge-compile-coordinator.md
lead 定案）。起因：PR #1059、#1060 各自 CI 通過，合併到 main 後編譯失敗。ci.yml 的 pull_request run 測的是「head＋觸發當時的 main」，
缺口只在 CI 觸發之後 main 又有新合入。

觸發條件（全部成立才檢查，否則照常合併）：
  1. PR diff（merge-base(base, head)..head）含 *.rs 或 Cargo.toml；
  2. 該 head 的 CI run 建立（created_at）之後，main 有新合入的 commit 改到 *.rs 或 Cargo.toml。「建立當時的 main」＝origin/main 第一親代上
     committer 時間不晚於 created_at 的最新 commit；之後到 origin/main 之間的 commit 即新合入。
檢查：.github/workflows/merge-check.yml（workflow_dispatch：main、head 的 40 位 SHA 與 nonce）＝checkout main、合併 head、cargo check --workspace --tests。
不阻塞：觸發後回 PR WAIT，之後各輪查結果。同一時間只有一支 Rust PR 持有檢查名額（_holder，上限 HOLD 秒）：檢查通過（result="pass"）且結果仍可沿用、未超過 HOLD、且尚未併入 main 的 PR 繼續持有名額，直到併入 main 或結果失效（過期／主線有新 Rust 改動／非 pass）為止，其他 Rust PR 得 wait。狀態 .pump/merge-check-<n>-<head12>-<main12>（JSON）；main 之後的合入沒有 Rust 改動 → 沿用該筆（含通過結果）；又合入 Rust 改動 → 重新檢查。--status 模式只讀，不 fetch、不觸發、不寫檔。
結果：
  success → 放行。
  合併衝突（「合併」步驟失敗且 log 有 CONFLICT）或編譯錯誤（「編譯」步驟失敗且 log 有 ^error）→ main 本身壞（main_broken.main_state 為
    編譯失敗）或還沒有 main CI 測到該 main commit 的 Rust 內容 → PR WAIT；否則退回（pr_merge.task_reject）。
  其他（runner、網路、工具鏈、取消、逾時、找不到 run、觸發失敗）→ PR WAIT 並重觸發，最多 RETRIES 次；仍失敗開
    handoff/PR-<n>-merge-check-<head12>-triage.md，不放行。
gate 回傳：None（放行）｜("wait", 原因)｜("reject", 退回標題, 原因清單)。
"""
import json
import re
import secrets
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))   # -I 不含腳本目錄
import main_broken  # noqa: E402
import pr_lib as L  # noqa: E402
import shared_recheck  # noqa: E402

WF = "merge-check.yml"
MERGE_STEP, BUILD_STEP = "合併", "編譯"   # merge-check.yml 的步驟名稱
RETRIES = 2          # 基礎設施失敗的重觸發次數
FIND_LIMIT = 600     # 觸發後找不到 run 的秒數上限
HOLD = 1800          # 一支 PR 佔用檢查名額的上限（秒，自其最後一次觸發起算）
RUST_SPEC = (":(glob)**/*.rs", ":(glob)**/Cargo.toml")
REJECT = "合併結果編譯 FAIL"
HEX40 = re.compile(r"^[0-9a-f]{40}$")


def _rev(ctx, ref):
    rc, o, _ = ctx.git("rev-parse", "-q", "--verify", f"{ref}^{{commit}}")
    return o.strip() if rc == 0 else ""


def _rust_commits(ctx, old, new):
    """old..new 有沒有改到 Rust 的 commit → True／False；git 失敗 → True（寧可多檢查）。"""
    rc, o, _ = ctx.git("rev-list", "-n1", "--full-history", f"{old}..{new}", "--", *RUST_SPEC)
    return rc != 0 or bool(o.strip())


def _pr_touches_rust(ctx, base, head):
    rc, o, _ = ctx.git("diff", "--name-only", "--no-renames", f"{base}...{head}", "--", *RUST_SPEC)
    return rc != 0 or bool(o.strip())


def _target(ctx, fetch):
    """要合併的 main（GitHub 的 main＝origin/main）→ (sha, "") 或 ("", 原因)。沒有 origin/main 的 repo 用本機 main。"""
    if fetch:
        rc = ctx.git("fetch", "-q", "origin", "main", timeout=120)[0]
        if rc and _rev(ctx, "refs/remotes/origin/main"):
            return "", "fetch origin main 失敗"
    sha = _rev(ctx, "refs/remotes/origin/main") or _rev(ctx, "refs/heads/main")
    return (sha, "") if sha else ("", "讀不到 main")


def _path(ctx, n, head, main):
    return ctx.pump_dir / f"merge-check-{n}-{head[:12]}-{main[:12]}"


def _save(m, n, rec):
    if m.mode == "status":
        return
    m.ctx.pump_dir.mkdir(parents=True, exist_ok=True)
    _path(m.ctx, n, rec["head"], rec["main"]).write_text(json.dumps(rec, ensure_ascii=False) + "\n", encoding="utf-8")


def release_slot(ctx, n, head):
    """釋放 PR n 的檢查名額：移除其 merge-check 紀錄，使 _holder 不再視其為持有者。

    於 conflict、暫緩合併、user-merge、review／CI FAIL、PR 已關閉時呼叫（修法 3）。
    --status 僅讀，不得呼叫（不寫任何檔案）。
    """
    prefix = f"merge-check-{int(n)}-"
    removed = False
    for p in list(ctx.pump_dir.glob(prefix + "*-*")):
        try:
            p.unlink()
            removed = True
        except OSError:
            pass
    return removed


def _reusable(ctx, n, head, target):
    """此 head 的紀錄中，main 之後到 target 沒有 Rust 改動者（最新觸發的一筆）→ dict | None。"""
    found = []
    for p in ctx.pump_dir.glob(f"merge-check-{n}-{head[:12]}-*"):
        try:
            r = json.loads(p.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            continue
        if (isinstance(r, dict) and r.get("head") == head and HEX40.match(str(r.get("main")))
                and ctx.git("merge-base", "--is-ancestor", r["main"], target)[0] == 0 and not _rust_commits(ctx, r["main"], target)):
            found.append(r)
    return max(found, key=lambda r: r.get("at") or 0, default=None)


def _holder(ctx, target):
    """正在佔用檢查名額的 PR 編號；沒有 → ""。

    同一時間只讓一支 Rust PR 檢查，其他 Rust PR 不合併：否則別支一合併，main 就多出 Rust 改動、檢查作廢重跑
    （2026-01-01 #1126 近兩小時沒進展）。持有條件：
    - result="pending"（檢查進行中），或
    - result="pass" 且結果仍可沿用（_reusable：自 record.main 到 target 無新 Rust 改動）、
      未超過 HOLD、且尚未併入 main（head 不是 target 的祖先）。
    最早開始者持有；超過 HOLD、已併入 main、或結果不再可沿用 → 立即釋放（不等 HOLD）。
    這樣通過檢查但因其他閘門（review FAIL、衝突、CI 失敗、user-merge、暫緩合併、PR 已關閉）
    合不了的 PR，其紀錄一旦被失效（result 不再為 pass、過期、不可沿用、已併入），名額即釋放給下一支 PR。
    """
    per = {}
    for p in ctx.pump_dir.glob("merge-check-*"):
        n = p.name.split("-")[2]
        try:
            per.setdefault(n, []).append(json.loads(p.read_text(encoding="utf-8")))
        except (OSError, ValueError):
            continue
    live = []
    now = time.time()
    for n, rows in per.items():
        kept = []
        for r in rows:
            if not isinstance(r, dict):
                continue
            # 修法 2：pass 紀錄的名額期限由 passed_at 起算；其餘以 at 起算
            if r.get("result") == "pass":
                t = r.get("passed_at") or r.get("at") or 0
            else:
                t = r.get("at") or 0
            if now - t < HOLD:
                kept.append(r)
        rows = kept
        if not rows:
            continue
        latest = max(rows, key=lambda r: r["at"])
        result = latest.get("result")
        if result == "pending":
            live.append((latest["at"], n))
        elif result == "pass":
            main_sha = latest.get("main")
            head = latest.get("head")
            if (main_sha and HEX40.match(str(main_sha))
                    and ctx.git("merge-base", "--is-ancestor", main_sha, target)[0] == 0
                    and not _rust_commits(ctx, main_sha, target)
                    and not (head and ctx.git("merge-base", "--is-ancestor", head, target)[0] == 0)):
                live.append((latest["at"], n))
    return min(live)[1] if live else ""


def _moved_since_ci(m, run, target):
    """CI run 建立後 main 有沒有新合入 Rust 改動 → True／False；查不到 run 建立時間 → None。"""
    created = shared_recheck.run_created(m.ctx, m.need_repo(), run, write=m.mode != "status") if run.isdigit() else None
    if not created:
        return None
    rc, o, _ = m.ctx.git("rev-list", "-n1", "--first-parent", f"--before=@{int(created)}", target)
    then = o.strip() if rc == 0 else ""
    return _rust_commits(m.ctx, then, target) if then else True


def _dispatch(m, n, head, main, tries):
    """觸發一次並寫紀錄 → 紀錄。觸發失敗記 sent=False，下一輪當基礎設施失敗處理。"""
    nonce = secrets.token_hex(6)
    rc, o, e = m.gh("workflow", "run", WF, "-R", m.need_repo(), "--ref", "main", "-f", f"main={main}", "-f", f"head={head}", "-f", f"nonce={nonce}")
    rec = {"head": head, "main": main, "nonce": nonce, "tries": tries, "at": int(time.time()), "sent": rc == 0, "run": None, "url": "",
           "result": "pending", "why": "" if rc == 0 else L.safe_text(L.last_line(e or o), 200)}
    _save(m, n, rec)
    m.ctx.log("pr", f"{m.B} PR #{n} 合併結果編譯檢查{'已觸發' if rc == 0 else '觸發失敗'}（head {head[:7]}＋main {main[:7]}，第 {tries} 次）{rec['why']}")
    return rec


def _run_info(m, rec):
    """→ gh 的 run 資料（dict）；還查不到 → None。"""
    repo = m.need_repo()
    if rec.get("run"):
        j = m.gh_json("run", "view", str(rec["run"]), "-R", repo, "--json", "databaseId,status,conclusion,url,jobs")
        return j if isinstance(j, dict) else None
    runs = m.gh_json("run", "list", "-R", repo, "--workflow", WF, "--limit", "50", "--json", "databaseId,displayTitle")
    hit = next((r for r in runs if r.get("displayTitle") == f"merge-check {rec['nonce']}"), None) if isinstance(runs, list) else None
    if not hit:
        return None
    rec["run"] = hit["databaseId"]
    return _run_info(m, rec)


def _classify(m, info):
    """完成但不是 success 的 run → ("fail", 錯誤行) | ("infra", 原因)。"""
    concl = info.get("conclusion") or "?"
    step = next((s.get("name") for j in info.get("jobs") or [] for s in j.get("steps") or [] if s.get("conclusion") == "failure"), "")
    if concl != "failure" or step not in (MERGE_STEP, BUILD_STEP):
        return "infra", f"run {concl}（失敗步驟：{step or '無'}）"
    rc, o, _ = m.gh("run", "view", str(info.get("databaseId")), "-R", m.need_repo(), "--log-failed", timeout=180)
    if rc:
        return "infra", "取不到失敗 log"
    rows = [re.sub(r"^\ufeff?\d{4}-\d\d-\d\dT\S+Z ", "", x.split("\t")[-1]) for x in o.splitlines()]
    if step == MERGE_STEP:
        hits = [x for x in rows if x.startswith("CONFLICT")]
    else:
        hits = [x for x in rows if re.match(r"error\b|\s+--> ", x)]
        hits = hits if any(x.startswith("error") for x in hits) else []
    return ("fail", [L.safe_text(x, 300) for x in hits[:12]]) if hits else ("infra", f"步驟「{step}」失敗但沒有衝突／編譯錯誤行")


def _infra(m, n, rec, why):
    if m.mode == "status":
        return "wait", f"合併結果編譯檢查基礎設施失敗：{why}"
    if rec["tries"] <= RETRIES:
        _dispatch(m, n, rec["head"], rec["main"], rec["tries"] + 1)
        return "wait", f"合併結果編譯檢查基礎設施失敗（{why}），已重新觸發（第 {rec['tries'] + 1} 次）"
    rec.update(result="giveup", why=why)
    _save(m, n, rec)
    tid = f"PR-{n}-merge-check-{rec['head'][:12]}"
    t = main_broken.triage_ticket(m.ctx, tid, "pr-merge.sh（merge_check.py，自動）", [
        f"**Background:** PR #{n}（分支 `{m.B}`，head {rec['head']}）的合併結果編譯檢查（{WF}，main {rec['main']}）連續 {rec['tries']} 次"
        f"基礎設施失敗：{why}。最後一次 run：{rec.get('url') or '（沒有 run）'}。檢查通過前不合併。"],
        [f"Bash `gh run list --workflow {WF} --limit 10` 與 `gh run view <run> --log-failed | tail -40`，貼真實輸出。",
         f"排除原因（runner、網路、workflow、gh 權限）後 `rm {_path(m.ctx, n, rec['head'], rec['main'])}`，下一輪重新觸發。不要自行合併。",
         "結論寫在本單 Reply。"])
    if t:
        m.ctx.log("pr", f"{m.B} PR #{n} 合併結果編譯檢查基礎設施失敗 {rec['tries']} 次 → {t}")
    return "wait", f"合併結果編譯檢查連續 {rec['tries']} 次基礎設施失敗，已交 triage（handoff/{tid}-triage.md）"


def _main_problem(m, main):
    """無法排除是 main 本身壞掉 → 原因；main 可編譯 → ""。"""
    st = main_broken.main_state(m.ctx, write=m.mode != "status")
    sha = str(st.get("sha") or "")
    if st.get("status") == "fail" and st.get("build"):
        return f"main 本身編譯失敗（main {sha[:12]}，run {st.get('run', '?')}）"
    if st.get("status") not in ("pass", "fail") or not HEX40.match(sha) or _rust_commits(m.ctx, sha, main):
        return f"main CI 尚未測到 main {main[:12]}，無法排除 main 本身壞掉"
    return ""


def _failed(m, n, rec):
    why = _main_problem(m, rec["main"])
    if why:
        return "wait", f"合併結果編譯檢查失敗，但{why}；不退回"
    return "reject", REJECT, [
        "併入最新 main（git merge main，不 rebase）、修正後以 task_pr.py 重推。",
        f"PR head {rec['head'][:12]} 與 main {rec['main'][:12]} 的合併結果無法通過 cargo check --workspace --tests（run {rec.get('url') or rec.get('run')}）：",
        *rec.get("errors", [])]


def _progress(m, n, rec):
    """紀錄 → gate 的回傳值。"""
    if rec["result"] == "pass":
        return None
    if rec["result"] == "fail":
        return _failed(m, n, rec)
    if rec["result"] == "giveup":
        return "wait", f"合併結果編譯檢查基礎設施失敗，已交 triage（handoff/PR-{n}-merge-check-{rec['head'][:12]}-triage.md）"
    if not rec.get("sent"):
        return _infra(m, n, rec, f"觸發失敗：{rec.get('why')}")
    info = _run_info(m, rec)
    if not info:
        if not rec.get("run") and time.time() - rec["at"] > FIND_LIMIT:
            return _infra(m, n, rec, f"觸發 {FIND_LIMIT} 秒後仍找不到 run")
        return "wait", "合併結果編譯檢查進行中（尚查不到 run）"
    rec["url"] = info.get("url") or ""
    if info.get("status") != "completed":
        _save(m, n, rec)
        return "wait", f"合併結果編譯檢查進行中 {rec['url']}"
    if info.get("conclusion") == "success":
        rec["result"] = "pass"
        rec["passed_at"] = int(time.time())   # 修法 2：名額期限由通過時點起算，不再以最後觸發時的 at
        _save(m, n, rec)
        return None
    kind, detail = _classify(m, info)
    if kind == "infra":
        return _infra(m, n, rec, detail)
    rec.update(result="fail", errors=detail)
    _save(m, n, rec)
    return _failed(m, n, rec)


def gate(m, n, base, run):
    """m＝pr_merge.Merge；run＝判定通過的 CI run id。回傳見檔頭。"""
    ctx, head = m.ctx, m.head
    if not _pr_touches_rust(ctx, base, head):
        return None
    target, err = _target(ctx, m.mode != "status")
    if err:
        return "wait", f"合併結果編譯檢查：{err}"
    holder = _holder(ctx, target)
    if holder and holder != str(n):
        return "wait", f"合併結果編譯檢查：等 PR #{holder} 的檢查完成（期間其他 Rust PR 不合併）"
    if not _rust_commits(ctx, head, target):
        return None
    rec = _reusable(ctx, n, head, target)
    if rec:
        return _progress(m, n, rec)
    moved = _moved_since_ci(m, run, target)
    if moved is None:
        return "wait", f"合併結果編譯檢查：查不到 CI run {run} 的建立時間"
    if not moved:
        return None
    if m.mode == "status":
        return "wait", "合併結果編譯檢查尚未觸發"
    _dispatch(m, n, head, target, 1)
    return "wait", f"合併結果編譯檢查已觸發（main {target[:12]} 在 CI 之後有新的 Rust 合入）"

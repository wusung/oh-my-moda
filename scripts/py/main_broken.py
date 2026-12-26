#!/usr/bin/env -S python3 -I
"""main CI 壞掉時的處理（2026-12-16 事故：PR #218 合入後 main 的 lint 失敗，所有 OPEN PR 的 CI 跟著失敗、被當成 PR 自己的錯退回；
MAIN-CI-fail 修正單 swe-fix-start.sh 找不到 worktree 而 SKIP，swe 名額又滿，main 壞了約 1 小時沒人修）。

A. PR 不背鍋（pr-land.sh 的 pr/*、pr_merge.py 的 task／fix PR）：PR 的 CI FAIL 與 main 自己的失敗相同 → PR WAIT，不寫 verify-fail、不通知作者修。
   main 狀態＝origin/main 最新一個已完成（conclusion success／failure／timed_out；cancelled 等略過）、**有跑 cargo test** 的 push／workflow_dispatch run
     （main_state，快取 MAIN_TTL 秒；2026-12-24 起納入手動 run：它一律實跑，修正的 push run 被取消時靠它解除紅燈）：
     略過 cargo test 的 run（ci.yml changes job「略過：只改文件」；ci-result.sh 的 jq .skip，印 SKIPPED 行，且擋的 job 沒失敗）不算綠也不算紅，往更舊找
     （success run 以 run_skipped：ci-result.sh --sha <commit> --branch main --timeout 0 --require '' 判，記 .pump/run-verdict-<run>＝skip／pass，永久；
     最近的 run 都略過 → unknown）。2026-12-20：815599e00／be80dd119 只改文件、cargo test skipped 被當「上次綠」，同一 d060 失敗連開 3 張 triage 單
     〔28a37c105b61、93a593a0b9cf、72d19985fa82〕。
     success（有跑 cargo test）→ pass；否則以 ci-result.sh --sha <該 run 的 commit> --timeout 0 --require scripts-e2e,lint 取 JOB／FAILED／ABORT 行。
     ci-result.sh 判 CI PASS（exit 0：只有不擋的 job 失敗，例 windows-build，不在 --require）→ 也是 pass（nonblocking 列失敗的 job），
     並記 .pump/run-verdict-<run>＝pass：green_after／red_triage 把該 run 當綠（2026-12-19：main 的 windows-build 持續失敗、CI PASS，
     red_triage 仍對每個 main commit 開 MAIN-CI-fail-<sha>-triage 單〔8eead3b2be0d、866d75a65776、7476e7acc4c3〕，triage 每張都判不需修）。
   相同（same_as_main，PR 側取 ci-result.sh 最後一行）：job=<j,…> 每個 job 在 main 也是 failure／timed_out；tests=／NEWFAIL 的失敗測試鍵都在 main 的
     FAILED 內；abort=<目標,…> 都在 main 的 ABORT 內；build（cargo build 失敗）且 main 也是 build 失敗。其他 → 不相同（照舊 FAIL／退回）。
   記錄 .pump/main-broken-<n>（PR head、main commit、main run）；main 修好（最新已完成的 main run 為 success）後同一 PR 每輪重判即不再相同，
     照舊走 FAIL／退回，訊息附 green_hint：「main 已修好，請併最新 main 後重推觸發新 CI」（PR 的舊 run 跑在壞掉的 main 上，gh run rerun 沿用舊的
     merge ref 沒用，要新 push 才有新 CI）。pr/* 由 pr-land.sh 的 FAIL 通知（pr_lib.land_fail_msg）帶到 coordinator；task／fix 寫進 verify-fail，
     推進器規則 10 以 swe-fix-start.sh 開 swe（只在 main 轉綠後才發生）。
A2. 多分支共同失敗（2026-12-19：main 的 instance 測試有跨 process 競態，但 main 近期只改文件、CI 略過 cargo test 而一直綠，
   main_state 看不到；PR #351（純腳本）與 SA-201 都被判 CI NEWFAIL 退回、task PR 被算輪數）：與 main 不相同時再查 shared_fail：
   PR 側最後一行為 tests=／NEWFAIL（失敗測試鍵 K）、ci-result 的 RUN 行有 branch=B → 本 repo 最近 pull_request run（快取 MAIN_TTL 秒）中，
   每個其他 head 分支取最新一個已完成的 run，結論 failure／timed_out 且在 SHARED_HOURS 內者（最多 SHARED_MAX_RUNS 個），以
   ci-result.sh --sha <該 run 的 head> --timeout 0 取 FAILED 鍵（以 run id 快取 .pump/run-fail-<run>）；K 的每個鍵連同 B 都在至少
   SHARED_BRANCHES 個不同分支失敗 → 視為 main 共同失敗：PR WAIT「多分支共同失敗…等 main 修好」（不退回、不寫 verify-fail、不算輪數、不通知作者），
   記 .pump/main-broken-<n>（main 欄寫 shared）、寫／追加 handoff/CI-shared-fail-lead.md（同一張單：已列過的 run 不重複追加）。
   其他分支修好（併 main 重推後最新 run 不再失敗）或超過 SHARED_HOURS → 不再成立，照舊退回並附 green_hint。
   WAIT 期間 main 已前進（origin/main 在失敗 run 建立後有 PR 沒有的 merge commit）→ shared_recheck.maybe 併 origin/main
   （merge-tree＋commit-tree）重推 PR 分支（push-remote.sh --branch，不 force）觸發新 CI（2026-12-19 #384：head 不變就永遠 WAIT；判定見 shared_recheck.py 檔頭）。
B. MAIN-CI-fail 修正單自動開 worktree、優先派：
   fix-worktree <ID> <label>：ID 為 MAIN-CI-fail-<sha> 時從 origin/main 開 <ROOT>-wt/<ID>-<label>（分支 <ID>-<label>，--no-track），印路徑
     （swe-fix-start.sh 找不到既有 worktree 時呼叫；swe 名額可超過 CAP 1 個，見 swe-fix-start.sh）。
   fix-dispatch（推進器規則 10 每輪一行）：handoff/MAIN-CI-fail-*-verify-fail.md（triage 裁決修正時寫；7 天內）由新到舊，跳過已修的單（resolved：
     ① handoff/archive/<ID>-merge-platform*.md 存在 ② 單的 mtime 之後 main 有分支 <ID>-* 的 merge commit ③ ID 帶的 commit 之後 main 有綠的 push run；
     2026-12-17：41b923d90cb2 已修且 PR 紀錄已歸檔，main 為別的原因變紅後仍連派 3 個 swe、只產出筆記 PR）；第一張未修的單沒有 PR 紀錄
     （<ID>-merge-platform.md；有了由規則 10 的一般路徑處理）、main 仍是紅的 → swe-fix-start.sh <ID>（同一 ID 每 FIX_RETRY 秒最多一次）。
     偶發（2026-12-24 PUMP-flaky-mainci-dispatch：37b292303660 的偶發測試，triage 裁決要修，下一個 main run 剛好綠 → 沒派 swe 也沒 log）：
     單有「**偶發：** <理由>」行 → ③ 不算已修（只認 ①②）、main 不是紅的也派：swe-fix-start.sh <ID> --no-overflow（一般 swe 上限，不超額；main 紅 → 照舊 CAP+1）。
     沒有此行的單照舊（2026-12-17 重複派工）；因 main 已綠（main 不是紅的且為 pass，或 ③）而不派 → patrol.log 一行（同一單一次，.pump/main-fix-green-<ID>）。
C. main 紅了卻沒有單（red_triage；fix-dispatch 沒有派 swe 時接著做，每 FIX_RETRY 秒最多一次）：main 最新已完成的 push run 失敗（commit S）、
   沒有未修的 MAIN-CI-fail-*-verify-fail／-triage 單（7 天內、resolved 判定同上）、S 不是等 pr_pump.main_ci 判定的 task PR merge commit
   → 寫 handoff/MAIN-CI-fail-<S 前 12 碼>-triage.md（格式與 pr_pump 共用 triage_ticket；內容：ci-result.sh 的失敗 job／測試行、上次綠的 run
   之後的 commit〔作者：標題〕）；同一 S 一次（.pump/main-red-triage-<S12>）。
   失敗簽章去重（2026-12-20，同上 3 張單）：簽章＝排序後的失敗測試鍵（沒有 → ABORT 目標 → build → 失敗 job），寫單時記 .pump/main-red-sig-<S12>
   （舊單沒有 → 解析單內「> FAILED／> ABORT／> JOB … failure」行）。未修的 triage 單（resolved 判定同上；Reply 寫「不需修」等 PR 仍算未修，
   直到之後有跑 cargo test 的綠 run、或修正分支合併／歸檔）：簽章相同 → MAINFIX SKIP <ID> 同一失敗已有 <單>（不開新單，patrol.log 同一 S 記一次）；
   兩邊簽章都有且不同 → 不擋（不同的壞法照開新單）；任一邊沒有簽章 → 照舊擋（已有未結的單）。2026-12-17：qa 在主 tree 直接 commit 的驗收腳本讓 lint 紅了約 1.5 小時，
   triage 單原本只在 task PR 合入後由 pr_pump 寫，沒人知道。
用法：main_broken.py --root R pr-wait <n> <head>（stdin：ci-result.sh 輸出）→ 相同：印 WAIT 原因、exit 0；不相同：exit 1（不印）
      main_broken.py --root R hint <n> <head> → 有提示就印一行
      main_broken.py --root R state | fix-worktree <ID> <label> | fix-dispatch
輸出：fix-dispatch 最後一行 MAINFIX NONE | MAINFIX SKIP <ID> <原因>（已修：MAINFIX SKIP <ID> 已修（…）；同一失敗：MAINFIX SKIP <ID> 同一失敗已有 <單>）| MAINFIX TRIAGE <ID> <單路徑> | MAINFIX <swe-fix-start.sh 最後一行>；fix-worktree 失敗 → stderr 原因、exit 1。
"""
import datetime
import glob
import json
import os
import re
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))   # -I 不含腳本目錄
import pr_lib as L  # noqa: E402
import shared_recheck  # noqa: E402

MAIN_TTL = 120
FIX_RETRY = 300
FIX_DAYS = 7
MAIN_FIX_RE = re.compile(r"^MAIN-CI-fail-[0-9a-f]{7,40}$")
FAILED_CONCL = ("failure", "timed_out")
SHARED_HOURS = 24      # 其他分支的失敗 run 多久內算數
SHARED_BRANCHES = 2    # 同一失敗測試至少在幾個不同 head 分支失敗（含本 PR）才算 main 共同失敗
SHARED_MAX_RUNS = 6    # 每次最多查幾個其他分支的失敗 run（各一次 ci-result.sh，以 run id 快取）
SHARED_TICKET = "CI-shared-fail-lead.md"


def _repo(ctx):
    r = os.environ.get("CI_REPO") or os.environ.get("PRLAND_REPO") or ""
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", r):
        rc, o, _ = L.run(["gh", "repo", "view", "--json", "nameWithOwner", "-q", ".nameWithOwner"], timeout=60, cwd=str(ctx.root))
        r = o.strip() if rc == 0 else ""
    return r if re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", r) else ""


def parse_ci(out):
    """ci-result.sh 輸出 → {jobs: 失敗的 job, tests, aborts, build, last}。"""
    jobs, tests, aborts = set(), set(), set()
    for line in (out or "").splitlines():
        p = line.split()
        if len(p) == 3 and p[0] == "JOB" and p[2] in FAILED_CONCL:
            jobs.add(p[1])
        elif len(p) == 2 and p[0] == "FAILED":
            tests.add(p[1])
        elif len(p) == 2 and p[0] == "ABORT":
            aborts.add(p[1])
    last = L.last_line(out)
    return {"jobs": sorted(jobs), "tests": sorted(tests), "aborts": sorted(aborts), "build": bool(re.match(r"^CI FAIL \S+ build ", last)), "last": last}


MAIN_EVENTS = ("push", "workflow_dispatch")
DISPATCH_RUNS = set()   # main_runs 看到的 workflow_dispatch run id：run_skipped 直接判 False（手動 run 的 ci-diff-base 為空 → code=true，一律實跑）


def main_runs(ctx, repo):
    """origin/main 最近 30 個 push／workflow_dispatch run 中已完成且有結論（success／failure／timed_out）者 → [(run id, head sha, conclusion)]（新到舊）| None。
    workflow_dispatch（2026-12-24 triage：修正的 push run 被取消、後續 push run 略過測試，手動 run 51553158228 通過也解不了紅燈）：
    手動 run 一律實跑 cargo build／test（ci-diff-base.sh 對 workflow_dispatch 為空 → 全跑），id 記進 DISPATCH_RUNS 供 run_skipped 判定。"""
    wf = os.environ.get("CI_WORKFLOW") or "ci.yml"
    j = L.run_json(["gh", "api", f"repos/{repo}/actions/workflows/{wf}/runs?branch=main&per_page=30"], cwd=str(ctx.root))
    runs = j.get("workflow_runs") if isinstance(j, dict) else None
    if not isinstance(runs, list):
        return None
    out = []
    for r in sorted((r for r in runs if isinstance(r, dict)), key=lambda r: str(r.get("created_at") or ""), reverse=True):
        if (r.get("head_repository") or {}).get("full_name") != repo or r.get("status") != "completed" or (r.get("event") or "push") not in MAIN_EVENTS:
            continue
        c, sha = r.get("conclusion") or "", str(r.get("head_sha") or "")
        if c in ("success",) + FAILED_CONCL and re.fullmatch(r"[0-9a-f]{40}", sha):
            out.append((str(r.get("id")), sha, c))
            if r.get("event") == "workflow_dispatch":
                DISPATCH_RUNS.add(str(r.get("id")))
    return out


SKIP_RE = re.compile(r"(?m)^SKIPPED [0-9]+ ")   # ci-result.sh：build-test「略過：只改文件」（jq .skip），cargo build／test 未執行


def run_skipped(ctx, run, sha, write=True):
    """success 的 main push run 是否略過 cargo test（只改文件）→ True／False；查不到 → None（呼叫端照舊當綠）。
    記 .pump/run-verdict-<run>＝skip｜pass（完成的 run 不變，永久；write=False 不寫）。"""
    v = _verdict(ctx, run)
    if v:
        return v == "skip"
    if str(run) in DISPATCH_RUNS:   # 手動 run 不會略過（且 ci-result.sh --branch 只認 push run，查不到它）
        return False
    repo = _repo(ctx)
    if not repo or not re.fullmatch(r"[0-9a-f]{40}", sha or ""):
        return None
    rc, o, _ = L.run(["bash", str(ctx.root / "scripts" / "ci-result.sh"), "--sha", sha, "--branch", "main", "--timeout", "0", "--require", ""],
                     timeout=600, env={"CI_REPO": repo})
    if rc not in (0, 1):
        return None
    skip = bool(SKIP_RE.search(o or ""))
    if write:
        _set_verdict(ctx, run, "skip" if skip else "pass")
    return skip


def latest_main_run(ctx, repo):
    """origin/main 最新一個已完成且有結論的 push run → (run id, head sha, conclusion) | None。"""
    runs = main_runs(ctx, repo)
    return runs[0] if runs else None


def main_state(ctx, now=None, write=True):
    """{status: pass|fail|unknown, sha, run, jobs, tests, aborts, build, why}；快取 .pump/main-ci-state（MAIN_TTL 秒）。"""
    now = now or time.time()
    cache = ctx.pump_dir / "main-ci-state"
    try:
        if now - cache.stat().st_mtime < MAIN_TTL:
            st = json.loads(cache.read_text(encoding="utf-8"))
            if isinstance(st, dict) and st.get("status") in ("pass", "fail"):
                return st
    except (OSError, ValueError):
        pass
    repo = _repo(ctx)
    runs = main_runs(ctx, repo) if repo else None
    if not runs:
        return {"status": "unknown", "why": "查不到 main 已完成的 push run（gh 失敗？）"}
    skipped = []   # 略過 cargo test 的 run：不算綠也不算紅，往更舊找（2026-12-20）
    for run, sha, concl in runs:
        st = {"status": "pass", "sha": sha, "run": run, "jobs": [], "tests": [], "aborts": [], "build": False}
        if concl == "success":
            if run_skipped(ctx, run, sha, write=write):
                skipped.append(run)
                continue
            break
        rc, o, e = L.run(["bash", str(ctx.root / "scripts" / "ci-result.sh"), "--sha", sha, "--timeout", "0", "--require", "scripts-e2e,lint"],
                         timeout=600, env={"CI_REPO": repo})
        if rc not in (0, 1):
            return {"status": "unknown", "why": f"main {sha[:12]} 的 ci-result：{L.safe_text(L.last_line(o or e), 200)}"}
        ci = parse_ci(o)
        if rc == 0 and SKIP_RE.search(o or ""):   # 只改文件、擋的 job 沒失敗（只有 windows-build 等不擋的失敗）
            if write:
                _set_verdict(ctx, run, "skip")
            skipped.append(run)
            continue
        if rc == 0 and ci["last"].startswith("CI PASS "):   # 只有不擋的 job 失敗（ci-result.sh 的 --require 決定擋不擋）
            st["nonblocking"] = ci["jobs"]
        else:
            st.update(ci, status="fail")
            st.pop("last", None)
        if write:
            _set_verdict(ctx, run, st["status"])
        break
    else:
        return {"status": "unknown", "why": f"main 最近 {len(runs)} 個已完成的 push run 都略過 cargo test（只改文件）"}
    if skipped:
        st["skipped"] = skipped
    if write:
        try:
            ctx.pump_dir.mkdir(parents=True, exist_ok=True)
            cache.write_text(json.dumps(st), encoding="utf-8")
        except OSError:
            pass
    return st


def _verdict_path(ctx, run):
    return ctx.pump_dir / f"run-verdict-{re.sub(r'[^0-9]', '', str(run))}"


def _verdict(ctx, run):
    try:
        return _verdict_path(ctx, run).read_text(encoding="utf-8").strip()
    except OSError:
        return ""


def _set_verdict(ctx, run, status):
    """main_state／run_skipped 以 ci-result.sh 判過的 run（完成的 run 不變，永久）→ .pump/run-verdict-<run>＝pass|fail|skip。"""
    try:
        ctx.pump_dir.mkdir(parents=True, exist_ok=True)
        _verdict_path(ctx, run).write_text(f"{status}\n", encoding="utf-8")
    except OSError:
        pass


def run_green(ctx, run, concl, sha=None):
    """main push run 算綠：ci-result.sh 判過 pass（含只有不擋的 job 失敗的 CI PASS），或 conclusion success 且沒有略過 cargo test
    （給 sha 時以 run_skipped 判；判過 skip 的 run 不算綠，2026-12-20）。"""
    v = _verdict(ctx, run)
    if v:
        return v == "pass"
    return concl == "success" and not (sha and run_skipped(ctx, run, sha))


def same_as_main(pr_out, st):
    """PR 的 ci-result 輸出（最後一行為 CI FAIL／NEWFAIL）與 main 的失敗相同 → True。"""
    if not st or st.get("status") != "fail":
        return False
    last = L.last_line(pr_out)

    def sub(csv, key):
        s = {x for x in csv.split(",") if x}
        return bool(s) and s <= set(st.get(key) or [])
    for pat, key in ((r"^CI FAIL \S+ job=(\S+)$", "jobs"), (r"^CI FAIL \S+ abort=(\S+)$", "aborts"),
                     (r"^CI FAIL \S+ tests=[0-9]+ (\S+)$", "tests"), (r"^CI NEWFAIL [0-9]+ (\S+) run=", "tests")):
        m = re.match(pat, last)
        if m:
            return sub(m.group(1), key)
    return bool(re.match(r"^CI FAIL \S+ build ", last)) and bool(st.get("build"))


def marker(ctx, n):
    return ctx.pump_dir / f"main-broken-{n}"


def pr_wait(ctx, n, head, pr_out, write=True, now=None):
    """相同 → WAIT 原因（並記錄 .pump/main-broken-<n>）；否則 ""。"""
    last = L.last_line(pr_out)
    if not re.match(r"^CI (FAIL \S+ (job=|abort=|tests=|build )|NEWFAIL )", last):   # 可比對的失敗才查 main（不浪費 gh 呼叫）
        return ""
    st = main_state(ctx, now=now, write=write)
    same = same_as_main(pr_out, st)
    shared = None if same else shared_fail(ctx, n, pr_out, write=write, now=now)   # main 看不到（例：只改文件略過 cargo test）→ 查其他分支
    if not same and not shared:
        return ""
    sha, run = ("shared", shared[0]) if shared else (st.get("sha", "?"), st.get("run", "?"))
    if write:
        rec = f"{head} {sha} {run}\n"
        mk = marker(ctx, n)
        try:
            old = mk.read_text(encoding="utf-8")
        except OSError:
            old = ""
        if old != rec:
            try:
                ctx.pump_dir.mkdir(parents=True, exist_ok=True)
                mk.write_text(rec, encoding="utf-8")
            except OSError:
                pass
            ctx.log("pr", f"PR #{n}（head {head[:7]}）CI 失敗與 {'其他分支共同失敗' if shared else 'main ' + sha[:12]}（run {run}）相同 → WAIT，不退回：{L.safe_text(last, 200)}")
    if shared:
        r = shared_recheck.maybe(ctx, n, head, pr_out, lambda: _repo(ctx), now=now) if write else ""   # main 已前進 → 併 origin/main 重推
        return (f"CI 失敗為多分支共同失敗（{shared[1]}；main CI 可能因只改文件略過 cargo test 而看不到），不是此 PR 的錯，"
                f"不必在分支修：main 有新合入後推進器自動併 origin/main 重推、重新判定（handoff/{SHARED_TICKET}）" + (f"；{r}" if r else ""))
    return f"CI 失敗與 main 相同（main {sha[:12]} 壞了，run {run}；等 main 修好後自動重新判定）"


def _cached(path, now, ttl, fetch):
    """JSON 快取（ttl=None：永久；fetch 回 None 不寫）。"""
    try:
        if ttl is None or now - path.stat().st_mtime < ttl:
            return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        pass
    v = fetch()
    if v is not None:
        try:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(json.dumps(v), encoding="utf-8")
        except OSError:
            pass
    return v


def other_failed_runs(ctx, repo, branch, now):
    """本 repo 最近 pull_request run：其他 head 分支各取最新一個已完成者，失敗且在 SHARED_HOURS 內 → [(run id, head sha, 分支)]（新到舊）| None。"""
    wf = os.environ.get("CI_WORKFLOW") or "ci.yml"
    j = _cached(ctx.pump_dir / "shared-pr-runs", now, MAIN_TTL,
                lambda: L.run_json(["gh", "api", f"repos/{repo}/actions/workflows/{wf}/runs?event=pull_request&status=completed&per_page=100"], cwd=str(ctx.root)))
    runs = j.get("workflow_runs") if isinstance(j, dict) else None
    if not isinstance(runs, list):
        return None
    seen, out = set(), []
    for r in sorted((r for r in runs if isinstance(r, dict)), key=lambda r: str(r.get("created_at") or ""), reverse=True):
        b, sha = str(r.get("head_branch") or ""), str(r.get("head_sha") or "")
        if (r.get("head_repository") or {}).get("full_name") != repo or r.get("status") != "completed" or not b or b == branch or b in seen:
            continue
        seen.add(b)
        try:
            age = now - datetime.datetime.fromisoformat(str(r.get("created_at")).replace("Z", "+00:00")).timestamp()
        except ValueError:
            continue
        if r.get("conclusion") in FAILED_CONCL and age <= SHARED_HOURS * 3600 and re.fullmatch(r"[0-9a-f]{40}", sha):
            out.append((str(r.get("id")), sha, b))
    return out[:SHARED_MAX_RUNS]


def run_fail_tests(ctx, repo, run, sha, now):
    """該 run 的 head 上 ci-result.sh 的 FAILED 鍵（完成的 run 不變，永久快取 .pump/run-fail-<run>）→ list | None。"""
    def fetch():
        rc, o, _ = L.run(["bash", str(ctx.root / "scripts" / "ci-result.sh"), "--sha", sha, "--timeout", "0"], timeout=600, env={"CI_REPO": repo})
        return parse_ci(o)["tests"] if rc in (0, 1) else None
    return _cached(ctx.pump_dir / f"run-fail-{re.sub(r'[^0-9]', '', run)}", now, None, fetch)


def shared_fail(ctx, n, pr_out, write=True, now=None):
    """PR 的失敗測試在 ≥ SHARED_BRANCHES 個不同分支（含本 PR）最近的失敗 run 都出現 → (run 清單, 說明)；否則 None。"""
    now = now or time.time()
    m = re.match(r"^CI (?:FAIL \S+ tests=[0-9]+|NEWFAIL [0-9]+) (\S+)", L.last_line(pr_out))
    b = re.search(r"^RUN [0-9]+ commit=[0-9a-f]+ branch=(\S+)", pr_out or "", re.M)
    keys = sorted({k for k in m.group(1).split(",") if k}) if m else []
    if not keys or not b or "<invalid>" in ",".join(keys):
        return None
    repo = _repo(ctx)
    others = other_failed_runs(ctx, repo, b.group(1), now) if repo else None
    hits = {}   # 鍵 → [(run, 分支)]
    for run, sha, br in others or []:
        for k in set(run_fail_tests(ctx, repo, run, sha, now) or []) & set(keys):
            hits.setdefault(k, []).append((run, br))
    if any(len({br for _, br in hits.get(k, [])}) + 1 < SHARED_BRANCHES for k in keys):
        return None
    runs = sorted({run for k in keys for run, _ in hits[k]})
    brs = sorted({br for k in keys for _, br in hits[k]})
    why = f"{','.join(keys)} 也在 {'、'.join(brs)} 失敗，run {','.join(runs)}"
    if write:
        shared_ticket(ctx, n, b.group(1), pr_out, keys, hits)
    return ",".join(runs), why


def shared_ticket(ctx, n, branch, pr_out, keys, hits):
    """handoff/CI-shared-fail-lead.md：不存在 → 建立；存在 → 只追加還沒列過的 PR／run（同一張單去重）。"""
    t = ctx.handoff / SHARED_TICKET
    run = (re.search(r"^RUN ([0-9]+) ", pr_out or "", re.M) or [None, "?"])[1]
    rows = {run: f"- PR #{n}（{branch}）run {run}：{','.join(keys)}"}
    for k in keys:
        for r, br in hits[k]:
            rows.setdefault(r, f"- {br} run {r}：" + ",".join(x for x in keys if r in {y for y, _ in hits[x]}))
    try:
        old = t.read_text(encoding="utf-8")
    except OSError:
        old = ""
    new = [x for r, x in rows.items() if f"run {r}：" not in old]   # 已列過的 run 不重複追加
    if old and not new:
        return
    if old:
        t.write_text(old.rstrip("\n") + "\n" + "\n".join(f"{x}（追加 {time.strftime('%m-%d %H:%M')}）" for x in new) + "\n", encoding="utf-8")
    else:
        t.write_text("\n".join([
            "**Task ID:** CI-shared-fail", "**From:** 推進器（main_broken.py pr-wait，自動）", f"**To:** lead（{L.LEAD_PANE}）",
            f"**Background:** 同一批測試在 ≥{SHARED_BRANCHES} 個不同分支的 PR CI 都失敗（{SHARED_HOURS} 小時內），判為 main 共同失敗"
            "（main 近期 CI 可能只改文件、略過 cargo test 而看不到）。相關 PR 一律 WAIT，不退回、不算輪數。失敗的 PR／run（新的會追加在下方）：",
            *rows.values(), "**Steps:**",
            f"1. Bash `bash {ctx.root}/scripts/ci-result.sh --sha origin/main --timeout 0 2>&1 | tail -20` 與上列 run 的 log，確認是 main 本身的問題。",
            "2. 裁決修法並派工（修正走 task PR）；修好前因此被退回的 task PR 不是實作缺陷，退回輪次一併裁決。",
            "3. 裁決與派出的單寫在本單 Reply。", "", "## Reply", ""]), encoding="utf-8")
    ctx.log("pump", f"PR #{n} CI 失敗為多分支共同失敗（{','.join(keys)}）→ {t}")


def green_hint(ctx, n, head):
    """此 head 曾因 main 壞掉而 WAIT、現在照舊判 FAIL（main 已修好）→ 提示一行；否則 ""。"""
    try:
        p = marker(ctx, n).read_text(encoding="utf-8").split()
    except OSError:
        return ""
    if len(p) < 2 or p[0] != head:
        return ""
    src = "其他分支共同失敗" if p[1] == "shared" else f"main {p[1][:12]} 相同"
    return (f"此 head 的 CI 失敗先前與{src}（main 壞了）；main 已修好，但 PR 的 CI 是在壞掉的 main 上跑的："
            "請在分支 git merge origin/main（不 rebase）後重推（pr/*：pr-open.sh；task／fix：task_pr.py open）觸發新 CI，再看是否仍失敗。")


def fix_worktree(ctx, tid, label):
    """MAIN-CI-fail-<sha> 從 origin/main 開新 worktree → 路徑 | None（原因寫 stderr）。"""
    if not MAIN_FIX_RE.match(tid or "") or not re.fullmatch(r"(rel-)?swe-[0-9]+", label or ""):
        print(f"fix-worktree 只收 MAIN-CI-fail-<sha> 與 swe-<n>：{L.safe_text(tid, 80)} {L.safe_text(label, 40)}", file=sys.stderr)
        return None
    ctx.git("fetch", "-q", "origin", "main", timeout=120)   # 失敗就用現有的 origin/main
    br = f"{tid}-{label}"
    wt = Path(f"{ctx.root}-wt") / br
    rc, _, e = ctx.git("worktree", "add", "--no-track", "-b", br, str(wt), "refs/remotes/origin/main")
    if rc:
        print(f"git worktree add 失敗：{L.safe_text(L.last_line(e), 200)}", file=sys.stderr)
        return None
    ctx.log("pump", f"{tid}：main CI 壞了，修正單從 origin/main 開 worktree {wt}（分支 {br}）")
    return str(wt)


def _tickets(ctx, now, kind):
    """handoff/MAIN-CI-fail-<sha>-<kind>.md（7 天內）→ [(mtime, ID)]，新到舊。"""
    out = []
    for p in ctx.handoff.glob(f"MAIN-CI-fail-*-{kind}.md"):
        tid = p.name[:-len(f"-{kind}.md")]
        try:
            mt = p.stat().st_mtime
        except OSError:
            continue
        if MAIN_FIX_RE.match(tid) and now - mt <= FIX_DAYS * 86400:
            out.append((mt, tid))
    return sorted(out, reverse=True)


def green_after(ctx, tid, runs):
    """ID 帶的 commit M 之後 main 有綠的 push run（run commit 是 M 的後代、不是 M）→ 說明；否則 ""。"""
    rc, o, _ = ctx.git("rev-parse", "--verify", "--quiet", f"{tid[len('MAIN-CI-fail-'):]}^{{commit}}")
    m = o.strip()
    if rc or not re.fullmatch(r"[0-9a-f]{40}", m):
        return ""
    for run, sha, c in runs or []:   # 先比 commit（本機 git），最後才 run_green（可能查 GitHub）
        if sha != m and ctx.git("merge-base", "--is-ancestor", m, sha)[0] == 0 and run_green(ctx, run, c, sha):
            return f"main {sha[:12]} 之後 CI 已綠，run {run}"
    return ""


def resolved(ctx, tid, mt, runs=None):
    """單已修（2026-12-17：41b923d90cb2 已修、PR 紀錄已歸檔，main 為別的原因變紅後仍連派 3 個 swe）→ 說明；否則 ""。
    ① handoff/archive/<ID>-merge-platform*.md 存在 ② 單的 mtime 之後 main 有分支 <ID>-* 的 merge commit ③ runs 給了時：M 之後 main 有綠的 push run。"""
    a = sorted((ctx.handoff / "archive").glob(f"{glob.escape(tid)}-merge-platform*.md"))
    if a:
        return f"PR 紀錄已歸檔 archive/{a[0].name}"
    refs = ctx.git("for-each-ref", "--format=%(refname)", "refs/heads/main", "refs/remotes/origin/main")[1].split()   # 只取存在的 ref
    rc, o, _ = ctx.git("log", "--merges", f"--since=@{int(mt)}", "--format=%h %s", "--fixed-strings", f"--grep=/{tid}-", *refs) if refs else (1, "", "")
    if rc == 0 and o.strip():
        return f"已合併 {L.safe_text(o.splitlines()[0], 100)}"
    return green_after(ctx, tid, runs) if runs is not None else ""


def flaky_reason(ctx, tid):
    """verify-fail 單的「**偶發：** <理由>」行（triage 判定偶發測試、仍要修；2026-12-24 PUMP-flaky-mainci-dispatch）→ 理由；沒有此行 → None。"""
    try:
        text = (ctx.handoff / f"{tid}-verify-fail.md").read_text(encoding="utf-8", errors="replace")
    except OSError:
        return None
    m = re.search(r"(?m)^\*\*偶發：\*\*[ \t]*(.*)$", text)
    return (L.safe_text(m.group(1).strip(), 120) or "（未寫理由）") if m else None


def green_note(ctx, tid, why):
    """有 verify-fail 單卻因 main 已綠而不派 → patrol.log 一行（同一單一次：.pump/main-fix-green-<ID>）。"""
    mk = ctx.pump_dir / f"main-fix-green-{tid}"
    if mk.exists():
        return
    ctx.pump_dir.mkdir(parents=True, exist_ok=True)
    mk.write_text(f"{why}\n", encoding="utf-8")
    ctx.log("pump", f"{tid}-verify-fail.md 不派 swe：{why}（偶發失敗仍要修 → 單上加一行「**偶發：** <理由>」）")


def fix_dispatch(ctx, now=None):
    """推進器規則 10：最新一張未修的 MAIN-CI-fail-*-verify-fail.md → swe-fix-start.sh；全部已修／沒有單而 main 紅 → red_triage。
    單有「**偶發：**」行（flaky_reason）：main 已綠／green_after 不算已修（只認 resolved 的 ① 歸檔 ② 修正分支合入）；main 不是紅的 → 照一般 swe 上限
    （swe-fix-start.sh --no-overflow，不超額）；main 紅 → 與一般單相同（CAP+1）。"""
    now = now or time.time()
    st, runs, skip, hold = None, None, "", ""
    for mt, tid in _tickets(ctx, now, "verify-fail"):
        why = resolved(ctx, tid, mt)
        if not why:
            fl = flaky_reason(ctx, tid)
            if hold and fl is None:
                continue   # 較新的單已擋住（舊碼在此返回）；main 不是紅的時只再往下找偶發單（PR #770 review）
            if (ctx.handoff / f"{tid}-merge-platform.md").exists():
                hold = hold or f"MAINFIX SKIP {tid} 已有 PR 紀錄（規則 10 一般路徑處理）"
                continue
            tr = ctx.pump_dir / f"main-fix-try-{tid}"
            if not older_than(tr, FIX_RETRY, now):
                hold = hold or f"MAINFIX SKIP {tid} {FIX_RETRY} 秒內已試過"
                continue
            ctx.pump_dir.mkdir(parents=True, exist_ok=True)
            tr.touch()   # main 已綠／gh 失敗也節流（每輪不重查 GitHub）
            st = st or main_state(ctx, now=now)
            red = st.get("status") == "fail"
            if hold and red:
                break   # main 紅：維持「只處理最新一張未修的單」
            if not red and fl is None:
                w = f"main 不是紅的（{st.get('status')}：{L.safe_text(st.get('why') or st.get('sha', '')[:12], 120)}）"
                if st.get("status") == "pass":
                    green_note(ctx, tid, w)
                hold = hold or f"MAINFIX SKIP {tid} {w}"
                continue   # 不返回：較舊的偶發單仍要派（PR #770 review）
            if fl is None and runs is None:
                repo = _repo(ctx)
                runs = main_runs(ctx, repo) if repo else None
            why = "" if fl is not None else green_after(ctx, tid, runs)
            if not why:
                cmd = ["bash", str(ctx.root / "scripts" / "swe-fix-start.sh"), tid, *([] if red else ["--no-overflow"])]
                rc, o, e = L.run(cmd, timeout=300)
                r = L.safe_text(L.last_line(o or e), 300)
                if red:
                    ctx.log("pump", f"main CI 壞了（{st.get('sha', '?')[:12]}）→ {tid} 修正單：{r}")
                else:
                    ctx.log("pump", f"偶發 main CI 失敗（{fl}；main 目前 {st.get('status')}，一般 swe 上限）→ {tid} 修正單：{r}")
                return f"MAINFIX {r}"
            green_note(ctx, tid, why)
        skip = skip or f"MAINFIX SKIP {tid} 已修（{why}）"
    if hold:
        return hold   # 有未修的單擋住：不另開 triage 單（同舊碼提前返回）
    return red_triage(ctx, now, st, runs) or skip or "MAINFIX NONE"


def older_than(p, sec, now):
    try:
        return now - p.stat().st_mtime >= sec
    except OSError:
        return True


def triage_ticket(ctx, tid, frm, background, steps):
    """handoff/<tid>-triage.md（MAIN-CI-fail 交 triage；pr_pump.main_ci 與 red_triage 共用格式）→ 路徑；已存在 → None。"""
    t = ctx.handoff / f"{tid}-triage.md"
    if t.exists():
        return None
    t.write_text("\n".join([f"**Task ID:** {tid}", f"**From:** {frm}", f"**To:** triage（{L.TRIAGE_PANE}）", *background,
                            "推進器不自動 revert。", "**Steps:**", *(f"{i}. {x}" for i, x in enumerate(steps, 1)), "", "## Reply", ""]), encoding="utf-8")
    return t


def red_triage(ctx, now, st=None, runs=None):
    """main 紅、沒有未修的 MAIN-CI-fail 單涵蓋（2026-12-17：qa 在主 tree 直接 commit 的驗收腳本讓 lint 紅了約 1.5 小時沒人知道；
    triage 單原本只在 task PR 合入後由 pr_pump 寫）→ handoff/MAIN-CI-fail-<sha12>-triage.md（同一失敗 commit 一次）→ 結果行；不動作 → ""。"""
    tr = ctx.pump_dir / "main-red-check"
    if not older_than(tr, FIX_RETRY, now):
        return ""
    ctx.pump_dir.mkdir(parents=True, exist_ok=True)
    tr.touch()
    st = st or main_state(ctx, now=now)
    sha = str(st.get("sha") or "")
    if st.get("status") != "fail" or not re.fullmatch(r"[0-9a-f]{40}", sha):
        return ""
    tid, mk = f"MAIN-CI-fail-{sha[:12]}", ctx.pump_dir / f"main-red-triage-{sha[:12]}"
    if mk.exists() or any(ctx.handoff.glob(f"{tid}-*.md")) or any((ctx.handoff / "archive").glob(f"{tid}-*.md")):
        return ""
    for p in ctx.pump_dir.glob("task-landed-*"):   # task PR 的 merge commit：pr_pump.main_ci 會以合併前為基準判定，交給它
        n = p.name[len("task-landed-"):]
        if not (ctx.pump_dir / f"task-mainci-{n}").exists() and p.read_text(encoding="utf-8", errors="replace").strip() == sha:
            return f"MAINFIX SKIP {tid} task PR #{n} 的 merge commit，等 pr_pump 判定"
    repo = _repo(ctx)
    runs = (main_runs(ctx, repo) if repo else None) if runs is None else runs
    if runs is None:
        return ""
    sig = fail_sig(st)
    for mt, t in _tickets(ctx, now, "triage"):
        if resolved(ctx, t, mt, runs):
            continue
        tsig = ticket_sig(ctx, t)
        if sig and tsig and sig != tsig:   # 不同的壞法：不擋，照開新單
            continue
        if sig and sig == tsig:
            dup = ctx.pump_dir / f"main-red-dup-{sha[:12]}"
            if not dup.exists():
                dup.write_text(f"{t}\n", encoding="utf-8")
                ctx.log("pump", f"main CI 紅（{sha[:12]}，run {st.get('run', '?')}），失敗與未修的 {t}-triage.md 相同（{len(sig[1])} 項 {sig[0]}）→ 不開新單")
            return f"MAINFIX SKIP {tid} 同一失敗已有 {t}-triage.md"
        return f"MAINFIX SKIP {tid} main 紅，已有未結的 {t}-triage.md"
    green = next((s for r, s, c in runs if s != sha and ctx.git("merge-base", "--is-ancestor", s, sha)[0] == 0 and run_green(ctx, r, c, s)), "")
    rc, o, _ = ctx.git("log", "-n", "30", "--format=%h %an：%s", f"{green}..{sha}" if green else sha)
    commits = [f"- {L.safe_text(x, 160)}" for x in o.splitlines()] if rc == 0 and o.strip() else [f"- （本機查不到 {sha[:12]}；先 git fetch origin）"]
    rc, o, e = L.run(["bash", str(ctx.root / "scripts" / "ci-result.sh"), "--sha", sha, "--timeout", "0", "--require", "scripts-e2e,lint"],
                     timeout=600, env={"CI_REPO": repo} if repo else None)
    fails = [f"> {L.safe_text(x, 200)}" for x in (o or e).splitlines() if re.match(r"^(JOB \S+ (failure|timed_out)|FAILED |ABORT |CI )", x)][-20:]
    rng = f"{green[:12]}..{sha[:12]}" if green else f"-n 30 {sha[:12]}"
    t = triage_ticket(ctx, tid, "推進器（main_broken.py fix-dispatch，自動）", [
        f"**Background:** main 最新已完成的 push run（run {st.get('run', '?')}，commit {sha}）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋"
        "（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：", *(fails or ["> （ci-result.sh 無輸出）"]),
        f"上次綠的 main push run 之後的 commit（{'上次綠 ' + green[:12] if green else '最近 30 個 run 找不到綠的，列最近 30 個 commit'}）：", *commits],
        [f"Bash `bash {ctx.root}/scripts/ci-result.sh --sha {sha} --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。",
         f"`git -C {ctx.root} log --format='%h %an %s' {rng}` 找出肇事 commit 與角色。",
         f"裁決：修正（寫 handoff/{tid}-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。",
         "裁決與派出的單寫在本單 Reply。"])
    mk.write_text(f"{sha}\n", encoding="utf-8")
    if sig:
        (ctx.pump_dir / f"main-red-sig-{sha[:12]}").write_text(json.dumps(sig), encoding="utf-8")
    if not t:
        return ""
    ctx.log("pump", f"main CI 紅（{sha[:12]}，run {st.get('run', '?')}），沒有未修的 MAIN-CI-fail 單 → {t}")
    return f"MAINFIX TRIAGE {tid} {t}"


def fail_sig(st):
    """main 失敗的簽章（同一壞法去重）→ [種類, 排序後的鍵]：失敗測試鍵 → ABORT 目標 → build → 失敗 job；都沒有 → None。"""
    for kind, keys in (("tests", st.get("tests")), ("aborts", st.get("aborts")), ("build", ["build"] if st.get("build") else []), ("jobs", st.get("jobs"))):
        if keys:
            return [kind, sorted(set(keys))]
    return None


def ticket_sig(ctx, tid):
    """既有 triage 單的簽章：.pump/main-red-sig-<sha12>（寫單時記）；沒有 → 解析單內 ci-result 行（> FAILED／> ABORT／> CI FAIL … build／> JOB … failure）。"""
    try:
        v = json.loads((ctx.pump_dir / f"main-red-sig-{tid[len('MAIN-CI-fail-'):]}").read_text(encoding="utf-8"))
        if isinstance(v, list) and len(v) == 2 and isinstance(v[1], list):
            return v
    except (OSError, ValueError):
        pass
    try:
        text = (ctx.handoff / f"{tid}-triage.md").read_text(encoding="utf-8", errors="replace")
    except OSError:
        return None
    return fail_sig({"tests": re.findall(r"(?m)^> FAILED (\S+)$", text), "aborts": re.findall(r"(?m)^> ABORT (\S+)$", text),
                     "build": bool(re.search(r"(?m)^> CI FAIL \S+ build ", text)),
                     "jobs": re.findall(r"(?m)^> JOB (\S+) (?:failure|timed_out)$", text)})


def main(argv):
    if len(argv) < 3 or argv[0] != "--root":
        print("用法：main_broken.py --root <repo> pr-wait|hint|state|fix-worktree|fix-dispatch …", file=sys.stderr)
        return 2
    ctx, cmd, a = L.Ctx(argv[1]), argv[2], argv[3:]
    if cmd == "pr-wait" and len(a) == 2:
        w = pr_wait(ctx, a[0], a[1], sys.stdin.read())
        if w:
            print(w)
        return 0 if w else 1
    if cmd == "hint" and len(a) == 2:
        h = green_hint(ctx, a[0], a[1])
        if h:
            print(h)
        return 0
    if cmd == "state" and not a:
        print(json.dumps(main_state(ctx, write=False), ensure_ascii=False))
        return 0
    if cmd == "fix-worktree" and len(a) == 2:
        w = fix_worktree(ctx, a[0], a[1])
        if w:
            print(w)
        return 0 if w else 1
    if cmd == "fix-dispatch" and not a:
        print(fix_dispatch(ctx))
        return 0
    print(f"未知指令：{L.safe_text(cmd, 40)}", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

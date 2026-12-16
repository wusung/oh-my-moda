#!/usr/bin/env -S python3 -I
"""main CI 壞掉時的處理（2026-12-16 事故：PR #218 合入後 main 的 lint 失敗，所有 OPEN PR 的 CI 跟著失敗、被當成 PR 自己的錯退回；
MAIN-CI-fail 修正單 swe-fix-start.sh 找不到 worktree 而 SKIP，swe 名額又滿，main 壞了約 1 小時沒人修）。

A. PR 不背鍋（pr-land.sh 的 pr/*、pr_merge.py 的 task／fix PR）：PR 的 CI FAIL 與 main 自己的失敗相同 → PR WAIT，不寫 verify-fail、不通知作者修。
   main 狀態＝origin/main 最新一個已完成（conclusion success／failure／timed_out；cancelled 等略過）的 push run（main_state，快取 MAIN_TTL 秒）：
     success → pass；否則以 ci-result.sh --sha <該 run 的 commit> --timeout 0 --require scripts-e2e,lint 取 JOB／FAILED／ABORT 行。
   相同（same_as_main，PR 側取 ci-result.sh 最後一行）：job=<j,…> 每個 job 在 main 也是 failure／timed_out；tests=／NEWFAIL 的失敗測試鍵都在 main 的
     FAILED 內；abort=<目標,…> 都在 main 的 ABORT 內；build（cargo build 失敗）且 main 也是 build 失敗。其他 → 不相同（照舊 FAIL／退回）。
   記錄 .pump/main-broken-<n>（PR head、main commit、main run）；main 修好（最新已完成的 main run 為 success）後同一 PR 每輪重判即不再相同，
     照舊走 FAIL／退回，訊息附 green_hint：「main 已修好，請併最新 main 後重推觸發新 CI」（PR 的舊 run 跑在壞掉的 main 上，gh run rerun 沿用舊的
     merge ref 沒用，要新 push 才有新 CI）。pr/* 由 pr-land.sh 的 FAIL 通知（pr_lib.land_fail_msg）帶到 coordinator；task／fix 寫進 verify-fail，
     推進器規則 10 以 swe-fix-start.sh 開 swe（只在 main 轉綠後才發生）。
B. MAIN-CI-fail 修正單自動開 worktree、優先派：
   fix-worktree <ID> <label>：ID 為 MAIN-CI-fail-<sha> 時從 origin/main 開 <ROOT>-wt/<ID>-<label>（分支 <ID>-<label>，--no-track），印路徑
     （swe-fix-start.sh 找不到既有 worktree 時呼叫；swe 名額可超過 CAP 1 個，見 swe-fix-start.sh）。
   fix-dispatch（推進器規則 10 每輪一行）：最新的 handoff/MAIN-CI-fail-*-verify-fail.md（triage 裁決修正時寫；7 天內）沒有 PR 紀錄
     （<ID>-merge-platform.md；有了由規則 10 的一般路徑處理）、main 仍是紅的 → swe-fix-start.sh <ID>（同一 ID 每 FIX_RETRY 秒最多一次）。
用法：main_broken.py --root R pr-wait <n> <head>（stdin：ci-result.sh 輸出）→ 相同：印 WAIT 原因、exit 0；不相同：exit 1（不印）
      main_broken.py --root R hint <n> <head> → 有提示就印一行
      main_broken.py --root R state | fix-worktree <ID> <label> | fix-dispatch
輸出：fix-dispatch 最後一行 MAINFIX NONE | MAINFIX SKIP <原因> | MAINFIX <swe-fix-start.sh 最後一行>；fix-worktree 失敗 → stderr 原因、exit 1。
"""
import json
import os
import re
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))   # -I 不含腳本目錄
import pr_lib as L  # noqa: E402

MAIN_TTL = 120
FIX_RETRY = 300
FIX_DAYS = 7
MAIN_FIX_RE = re.compile(r"^MAIN-CI-fail-[0-9a-f]{7,40}$")
FAILED_CONCL = ("failure", "timed_out")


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


def latest_main_run(ctx, repo):
    """origin/main 最新一個已完成且有結論的 push run → (run id, head sha, conclusion) | None。"""
    wf = os.environ.get("CI_WORKFLOW") or "ci.yml"
    j = L.run_json(["gh", "api", f"repos/{repo}/actions/workflows/{wf}/runs?branch=main&event=push&per_page=30"], cwd=str(ctx.root))
    runs = j.get("workflow_runs") if isinstance(j, dict) else None
    if not isinstance(runs, list):
        return None
    for r in sorted((r for r in runs if isinstance(r, dict)), key=lambda r: str(r.get("created_at") or ""), reverse=True):
        if (r.get("head_repository") or {}).get("full_name") != repo or r.get("status") != "completed":
            continue
        c, sha = r.get("conclusion") or "", str(r.get("head_sha") or "")
        if c in ("success",) + FAILED_CONCL and re.fullmatch(r"[0-9a-f]{40}", sha):
            return str(r.get("id")), sha, c
    return None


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
    lr = latest_main_run(ctx, repo) if repo else None
    if not lr:
        return {"status": "unknown", "why": "查不到 main 已完成的 push run（gh 失敗？）"}
    run, sha, concl = lr
    st = {"status": "pass", "sha": sha, "run": run, "jobs": [], "tests": [], "aborts": [], "build": False}
    if concl != "success":
        rc, o, e = L.run(["bash", str(ctx.root / "scripts" / "ci-result.sh"), "--sha", sha, "--timeout", "0", "--require", "scripts-e2e,lint"],
                         timeout=600, env={"CI_REPO": repo})
        if rc not in (0, 1):
            return {"status": "unknown", "why": f"main {sha[:12]} 的 ci-result：{L.safe_text(L.last_line(o or e), 200)}"}
        st.update(parse_ci(o), status="fail")
        st.pop("last", None)
    if write:
        try:
            ctx.pump_dir.mkdir(parents=True, exist_ok=True)
            cache.write_text(json.dumps(st), encoding="utf-8")
        except OSError:
            pass
    return st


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
    if not same_as_main(pr_out, st):
        return ""
    sha, run = st.get("sha", "?"), st.get("run", "?")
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
            ctx.log("pr", f"PR #{n}（head {head[:7]}）CI 失敗與 main {sha[:12]}（run {run}）相同 → WAIT，不退回：{L.safe_text(last, 200)}")
    return f"CI 失敗與 main 相同（main {sha[:12]} 壞了，run {run}；等 main 修好後自動重新判定）"


def green_hint(ctx, n, head):
    """此 head 曾因 main 壞掉而 WAIT、現在照舊判 FAIL（main 已修好）→ 提示一行；否則 ""。"""
    try:
        p = marker(ctx, n).read_text(encoding="utf-8").split()
    except OSError:
        return ""
    if len(p) < 2 or p[0] != head:
        return ""
    return (f"此 head 的 CI 失敗先前與 main {p[1][:12]} 相同（main 壞了）；main 已修好，但 PR 的 CI 是在壞掉的 main 上跑的："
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


def fix_dispatch(ctx, now=None):
    now = now or time.time()
    vfs = []
    for p in ctx.handoff.glob("MAIN-CI-fail-*-verify-fail.md"):
        try:
            vfs.append((p.stat().st_mtime, p))
        except OSError:
            pass
    if not vfs:
        return "MAINFIX NONE"
    mt, vf = max(vfs)
    tid = vf.name[:-len("-verify-fail.md")]
    if not MAIN_FIX_RE.match(tid) or now - mt > FIX_DAYS * 86400:
        return "MAINFIX NONE"
    if (ctx.handoff / f"{tid}-merge-platform.md").exists():
        return f"MAINFIX SKIP {tid} 已有 PR 紀錄（規則 10 一般路徑處理）"
    tr = ctx.pump_dir / f"main-fix-try-{tid}"
    try:
        if now - tr.stat().st_mtime < FIX_RETRY:
            return f"MAINFIX SKIP {tid} {FIX_RETRY} 秒內已試過"
    except OSError:
        pass
    ctx.pump_dir.mkdir(parents=True, exist_ok=True)
    tr.touch()   # main 已綠／gh 失敗也節流（每輪不重查 GitHub）
    st = main_state(ctx, now=now)
    if st.get("status") != "fail":
        return f"MAINFIX SKIP {tid} main 不是紅的（{st.get('status')}：{L.safe_text(st.get('why') or st.get('sha', '')[:12], 120)}）"
    rc, o, e = L.run(["bash", str(ctx.root / "scripts" / "swe-fix-start.sh"), tid], timeout=300)
    r = L.safe_text(L.last_line(o or e), 300)
    ctx.log("pump", f"main CI 壞了（{st.get('sha', '?')[:12]}）→ {tid} 修正單：{r}")
    return f"MAINFIX {r}"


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

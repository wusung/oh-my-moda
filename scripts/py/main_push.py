#!/usr/bin/env -S python3 -I
"""推進器規則 11b：主 tree 本機 main 領先 origin/main 且超過寬限 → push-remote.sh 一般模式推上 GitHub（只用標準庫；外部指令一律陣列、不經 shell）。

背景（2026-12-23，同日 3 次）：pm／rel-pm／lead 在主 tree 的本機 main commit（changelog、usage、backlog、交接單）後沒推；
規則 11 只自動 commit 交接單、不推送，本機 main 只在 pr-land.sh 合併 PR 或有人手動執行 push-remote.sh 時才推。
GitHub Release 頁面（release-notes-sync workflow 讀 origin/main 的 docs/changelog.md）因此落後，【版本更新】已發出但頁面缺新的已知限制。

用法：main_push.py --root <repo> [--every <秒>]
  呼叫端：pump.sh 規則 11b（每輪一行呼叫，緊接規則 11；--every 預設 MAIN_PUSH_EVERY＝60）；人工可直接執行（不帶 --every 不節流）。

流程（任一步不成立即停）：
  1. --every：距上次執行（.pump/main-push-last 的 mtime）不足 → SKIP throttled（不連網）。
  2. 主 tree HEAD 須是 refs/heads/main、沒有進行中的 merge（MERGE_HEAD）→ 否則 SKIP（只推 main，不推其他分支）。
  3. timeout 60 git fetch -q origin main；失敗 → ERROR。
  4. git rev-list --count origin/main..main ＝ 0 → OK up-to-date（清除失敗狀態）。
  5. origin/main 不是本機 main 的祖先（遠端領先／分岔）→ 不 pull／merge（同步是規則 0 main_sync.py 的事，通常 180 秒內解掉）；
     同一個 origin/main sha 的分岔持續 ≥ MAIN_PUSH_DIVERGE（600 秒，約規則 0 三輪）仍未解 → 通知 coordinator（key 帶 origin/main sha，冷卻 1800 秒）。
  6. 最舊未推 commit（origin/main..main 最早一筆的 committer 時間）距今 < MAIN_PUSH_GRACE（120 秒）→ SKIP grace（讓 commit 的角色自己推、避免撞車）。
  7. 上次推送失敗距今 < MAIN_PUSH_RETRY（1800 秒）→ SKIP，**不論本機 main sha 是否已變**；SKIP 仍以同一 key 重送失敗通知行
     （pump.sh push 只推 idle pane、不排隊，靠冷卻去重；coordinator 忙碌時下一輪再送），SKIP 訊息不含經過秒數（note() 只記一行）（PR #708 review：規則 11 幾乎每輪自動 commit 交接單、
     sha 每輪換新，以 sha 相等節流等於每輪重跑 push-remote.sh，其 fail() 每次 prompt triage）。push-remote.sh 每 RETRY 秒最多跑一次，triage 也最多被推一次。
  8. bash <root>/scripts/push-remote.sh（一般模式：pr-land 持鎖 → PUSH SKIP；push_policy 敏感路徑閘、gitleaks；不 force）。
     exit 0＋PUSH OK → OK；exit 0＋PUSH SKIP → SKIP（記原因）；其他 → FAIL：記失敗狀態（.pump/main-push-fail，JSON：失敗時刻、原因 key、失敗行、commit 數、sha）、
     通知 coordinator（key `coord-mainpush-fail-<原因 key>`：失敗行去掉 sha 與數字後的 sha1 前 12 碼，不隨 commit 變動；冷卻 1800 秒）。

stdout（pump 模式契約，同 pr_gc.py／work_audit.py）：每行 `<key>\\t<冷卻秒>\\t<pane>\\t<訊息>`，由 pump.sh 的 push 送出（只推 idle 的 pane）。
stderr 最後一行（狀態）：MAIN-PUSH OK <範圍>｜MAIN-PUSH SKIP <原因>｜MAIN-PUSH FAIL <原因>｜MAIN-PUSH ERROR <原因>。
log：patrol.log [main-push]，記 OK、FAIL、通知；SKIP／ERROR 原因改變才記（.pump/main-push-note）。
"""
import hashlib
import json
import os
import re
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402


def env_int(name, default):
    try:
        return int(os.environ.get(name, "") or default)
    except ValueError:
        return default


GRACE = env_int("MAIN_PUSH_GRACE", 120)
RETRY = env_int("MAIN_PUSH_RETRY", 1800)
DIVERGE = env_int("MAIN_PUSH_DIVERGE", 600)
COOLDOWN = 1800
FETCH_TIMEOUT = 60
PUSH_TIMEOUT = 600   # push-remote.sh：等 .push-remote.lock 最多 300 秒＋gitleaks＋push 180 秒


def git1(ctx, *a):
    rc, o, _ = ctx.git(*a)
    return o.strip() if rc == 0 else ""


def read_state(p):
    try:
        return p.read_text(encoding="utf-8").split()
    except OSError:
        return []


def write_state(p, *vals):
    try:
        p.write_text(" ".join(str(v) for v in vals) + "\n", encoding="utf-8")
    except OSError:
        pass


def drop(p):
    try:
        p.unlink()
    except OSError:
        pass


def note(ctx, kind, msg):
    """SKIP／ERROR：原因字串改變才記 log。"""
    st = ctx.pump_dir / "main-push-note"
    one = f"{kind} {msg}"
    try:
        if st.read_text(encoding="utf-8").strip() == one:
            return
    except OSError:
        pass
    ctx.log("main-push", one)
    write_state(st, one)


def diverged(ctx, target, local, now):
    """遠端領先／分岔：→ 通知清單（持續 ≥ DIVERGE 秒才通知）。"""
    st = ctx.pump_dir / "main-push-diverged"
    s = read_state(st)
    if len(s) != 2 or s[0] != target or not s[1].isdigit():
        write_state(st, target, now)
        ctx.log("main-push", f"SKIP origin/main {target[:12]} 不是本機 main {local[:12]} 的祖先（遠端領先；等規則 0 同步，不 pull／merge）")
        return []
    if now - int(s[1]) < DIVERGE:
        return []
    mins = (now - int(s[1])) // 60
    return [(f"coord-mainpush-nonff-{target[:12]}", COOLDOWN, L.COORD_PANE,
             f"【回覆 coordinator】推進器（事實核對，規則 11b）：本機 main {local[:12]} 未推，但 origin/main {target[:12]} 不是它的祖先"
             f"（GitHub 有本機沒有的 commit），已持續 {mins} 分鐘、規則 0 main_sync.py 未同步。推進器不 pull／merge／force。"
             f"請查 {ctx.coord}/patrol.log 的 [main-sync] 與 handoff/MAIN-SYNC-FAIL-coordinator.md，同步後下一輪自動推。")]


def cause_key(line):
    """失敗原因 → 不隨 commit 變動的 key：去掉 sha（7～40 位十六進位）與數字（commit 數、exit 碼）後取 sha1 前 12 碼。"""
    norm = re.sub(r"\d+", "N", re.sub(r"(?<![0-9A-Za-z])[0-9a-f]{7,40}(?![0-9A-Za-z])", "SHA", line))
    return hashlib.sha1(" ".join(norm.split()).encode("utf-8")).hexdigest()[:12]


def fail_notice(ctx, st):
    """失敗通知行（失敗當輪與 RETRY 內的 SKIP 都送同一個 key，由 pump.sh push 的冷卻去重；coordinator 忙碌時下一輪再送）。"""
    when = time.strftime("%m-%d %H:%M", time.localtime(st["t"]))
    return [(f"coord-mainpush-fail-{st['key']}", COOLDOWN, L.COORD_PANE,
             f"【回覆 coordinator】推進器（事實核對，規則 11b）：{when} 本機 main 領先 origin/main {st['n']} 個 commit（{st['local']}），"
             f"自動執行 push-remote.sh 失敗：{st['last']}。推進器不 force、不改寫歷史；失敗後 {RETRY // 60} 分鐘內不重試（期間有新 commit 也一樣），"
             f"到期後下一輪自動重試。請查 {ctx.coord}/patrol.log 的 [push]／[main-push]（gitleaks 疑似憑證、敏感路徑須走 PR、遠端拒絕等）；"
             f"處理後要立即推，手動執行 bash {ctx.root}/scripts/push-remote.sh。")]


def read_fail(fst):
    """.pump/main-push-fail（JSON：t 失敗時刻、key 原因 key、last 失敗行、n、local）→ dict；舊格式或壞檔 → None。"""
    try:
        st = json.loads(fst.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None
    ok = isinstance(st, dict) and isinstance(st.get("t"), int) and all(isinstance(st.get(k), str) for k in ("key", "last", "local"))
    return st if ok and isinstance(st.get("n"), int) else None


def push(ctx, local, n, now):
    """執行 push-remote.sh 一般模式。→ (狀態, 訊息, 通知清單)。"""
    fst = ctx.pump_dir / "main-push-fail"
    st = read_fail(fst)
    if st and now - st["t"] < RETRY:
        # 訊息不含經過秒數：note() 以整個字串比對，失敗未解除期間 patrol.log 只記一行
        when = time.strftime("%m-%d %H:%M:%S", time.localtime(st["t"]))
        return "SKIP", f"上次推送失敗（原因 {st['key']}，{when}），{RETRY} 秒內不重試（不論本機 main 是否有新 commit）", fail_notice(ctx, st)
    rc, o, e = L.run(["bash", str(ctx.root / "scripts" / "push-remote.sh")], timeout=PUSH_TIMEOUT, input="", cwd=str(ctx.root))
    last = L.last_line(o) or L.last_line(e) or f"（無輸出，exit {rc}）"
    if rc == 0 and last.startswith("PUSH OK"):
        drop(fst)
        ctx.log("main-push", f"OK 本機 main 領先 {n} 個 commit 已推：{last}")
        return "OK", last[len("PUSH OK"):].strip(), []
    if rc == 0 and last.startswith("PUSH SKIP"):
        return "SKIP", last, []
    st = {"t": now, "key": cause_key(last), "last": " ".join(last.split())[:300], "n": n, "local": local[:12]}
    try:
        fst.write_text(json.dumps(st, ensure_ascii=False) + "\n", encoding="utf-8")
    except OSError:
        pass
    msg = f"push-remote.sh exit {rc}：{st['last']}"
    ctx.log("main-push", f"FAIL {msg}（本機 main {local[:12]}，原因 {st['key']}，{RETRY} 秒內不重試）")
    return "FAIL", msg, fail_notice(ctx, st)


def check(ctx, now):
    """→ (狀態, 訊息, 通知清單)。"""
    head = git1(ctx, "symbolic-ref", "-q", "HEAD")
    if head != "refs/heads/main":
        return "SKIP", f"主 working tree 不在 main（{head or 'detached HEAD'}），不推", []
    if git1(ctx, "rev-parse", "-q", "--verify", "MERGE_HEAD"):
        return "SKIP", "主 working tree 有進行中的 merge", []
    rc, _, e = ctx.git("fetch", "-q", "origin", "main", timeout=FETCH_TIMEOUT)
    if rc:
        return "ERROR", f"git fetch origin main 失敗：{L.last_line(e)[:200]}", []
    target = git1(ctx, "rev-parse", "-q", "--verify", "refs/remotes/origin/main^{commit}")
    local = git1(ctx, "rev-parse", "-q", "--verify", "refs/heads/main^{commit}")
    if not target or not local:
        return "ERROR", "沒有 refs/remotes/origin/main 或 refs/heads/main", []
    n = int(git1(ctx, "rev-list", "--count", f"{target}..{local}") or 0)
    if n == 0:
        drop(ctx.pump_dir / "main-push-diverged")
        drop(ctx.pump_dir / "main-push-fail")   # 已同步（人工推送或 pr-land）→ 下次失敗重新計時
        return "OK", "up-to-date", []
    if ctx.git("merge-base", "--is-ancestor", target, local)[0] != 0:
        return "SKIP", f"origin/main {target[:12]} 不是本機 main 的祖先（遠端領先，不 pull／merge）", diverged(ctx, target, local, now)
    drop(ctx.pump_dir / "main-push-diverged")
    times = git1(ctx, "log", "--reverse", "--format=%ct", f"{target}..{local}").split()
    oldest = int(times[0]) if times and times[0].isdigit() else 0
    if now - oldest < GRACE:
        return "SKIP", f"grace（最舊未推 commit {now - oldest} 秒 < {GRACE} 秒）", []
    return push(ctx, local, n, now)


def main(argv):
    if len(argv) not in (2, 4) or argv[0] != "--root" or (len(argv) == 4 and (argv[2] != "--every" or not argv[3].isdigit())):
        print("MAIN-PUSH ERROR 用法：main_push.py --root <repo> [--every <秒>]", file=sys.stderr)
        return 4
    ctx = L.Ctx(argv[1])
    ctx.pump_dir.mkdir(parents=True, exist_ok=True)
    last = ctx.pump_dir / "main-push-last"
    if len(argv) == 4:
        try:
            if time.time() - last.stat().st_mtime < int(argv[3]):
                print("MAIN-PUSH SKIP throttled", file=sys.stderr)
                return 0
        except OSError:
            pass
    last.touch()
    kind, msg, out = check(ctx, int(time.time()))
    one = " ".join(msg.split())
    if kind in ("SKIP", "ERROR") and not one.startswith("grace"):
        note(ctx, kind, one)
    elif kind in ("OK", "FAIL"):
        drop(ctx.pump_dir / "main-push-note")
    for k, q, p, m in out:
        print("\t".join((k, str(q), p, " ".join(m.split()))))
    print(f"MAIN-PUSH {kind} {one}", file=sys.stderr)
    return {"OK": 0, "SKIP": 0, "FAIL": 1}.get(kind, 4)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

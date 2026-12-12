#!/usr/bin/env -S python3 -I
"""推進器規則 0：本機 main 與 origin/main 同步（只用標準庫；外部指令一律陣列、不經 shell）。

背景（2026-12-10）：使用者在 GitHub 網頁按 Merge 合入 PR 後，主 tree 的本機 main 不會更新（只有 platform 路徑的 pr-land.sh／
pr_merge.py 會同步）。推進器與 hooks 都從主 tree 執行，於是持續跑舊腳本：當天本機 main 落後 origin/main 11 個 commit，
已合入的修正（#53 #57 #58）沒有生效。本機 main 也常有 GitHub 沒有的 commit（規則 11 自動 commit 交接單、各角色 commit 交接單），
所以常態是分岔，不只是落後。

用法：main_sync.py --root <repo> [--every <秒>]
  呼叫端：pump.sh 規則 0（每輪一行呼叫，--every 預設 MAIN_SYNC_EVERY＝180）；人工可直接執行（不帶 --every 就不節流）。

流程：
  1. --every：距上次執行（.pump/main-sync-last 的 mtime）不足 → SKIP throttled（不連網）。
  2. 主 tree HEAD 須是 refs/heads/main；有進行中的 merge（MERGE_HEAD）→ FAIL，不 abort（不是本腳本開的，可能是人工解衝突到一半）。
  3. timeout 60 git fetch -q origin main（更新 refs/remotes/origin/main）；失敗 → ERROR。
  4. origin/main 是本機 main 的祖先 → OK up-to-date。
  5. 否則 pr_lib.sync_main（與 pr-land.sh sync_to、pr_merge.py 同一套；持 .pr-land.lock，最多等 MAIN_SYNC_LOCK_WAIT＝30 秒）：
     本機 main 是 origin/main 的祖先 → git merge --ff-only；分岔 → git merge-tree --write-tree 算合併結果（不碰 index 與工作樹），
     無衝突才以 commit-tree 建同步 commit（第一親代本機 main、第二親代 origin/main，訊息
     「Merge origin/main into main（本機 main 同步，main_sync.py）」），再 git merge --ff-only 該 commit。
     不用 `git merge --no-edit`：主 tree 平常就有各角色未提交的改動，真的 merge 遇衝突會在工作樹留下衝突標記、要 abort；
     merge-tree 在記憶體裡判斷衝突，衝突時工作樹與 index 完全不動。ff 只改合併涉及的檔案：未提交改動與合併無關 → 照常成功；
     重疊（would be overwritten）→ git 拒絕、工作樹不動。不 stash、不 reset、不丟棄任何改動、不推送（推 main 仍是 pr-land.sh／push-remote.sh 的事）。
  6. 持鎖：.pr-land.lock（pr-land.sh、pr_merge.py 同步本機 main 時持有；規則 11 在鎖被持有時不自動 commit）→ 不與它們、規則 11 搶 main。
     鎖被占用或 index.lock 存在 → ERROR（暫時性，下一輪重試，不寫交接單）。

失敗交接：FAIL 時寫 handoff/MAIN-SYNC-FAIL-coordinator.md（整張覆寫，前一版由規則 11 commit 進 git 歷史）；
  同一個 origin/main sha 只寫一次（狀態檔 .pump/main-sync-fail 記 sha），origin/main 前進後仍失敗才再寫。同步成功即清掉狀態檔。
  推送 coordinator 由規則 15（work_audit.py）依未結的 *-coordinator.md 處理，本腳本不呼叫 herdr。
log：patrol.log [main-sync]，只記 ff／merged、新的 FAIL、ERROR 原因改變。

最後一行（輸出契約）：
  MAIN-SYNC OK up-to-date | MAIN-SYNC OK ff <sha12> | MAIN-SYNC OK merged <sha12>（exit 0）
  MAIN-SYNC SKIP throttled（exit 0）
  MAIN-SYNC FAIL <原因>（exit 1）
  MAIN-SYNC ERROR <原因>（exit 4）
"""
import os
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402

LOCK_WAIT = int(os.environ.get("MAIN_SYNC_LOCK_WAIT", "30") or 30)   # 測試縮短
FETCH_TIMEOUT = 60
HANDOFF = "MAIN-SYNC-FAIL-coordinator.md"
TRANSIENT = ("另一個 pr-land.sh", "index.lock")


def git1(ctx, *a):
    rc, o, _ = ctx.git(*a)
    return o.strip() if rc == 0 else ""


def short_log(ctx, rng):
    return git1(ctx, "log", "--format=- %h %s", "-n", "10", rng) or "（無）"


def write_handoff(ctx, target, local, reason):
    """同一個 origin/main sha 只寫一次。→ 是否寫了新單。"""
    st = ctx.pump_dir / "main-sync-fail"
    try:
        if st.read_text(encoding="utf-8").strip() == target:
            return False
    except OSError:
        pass
    ts = time.strftime("%Y-%m-%d %H:%M:%S")
    body = f"""**Task ID:** MAIN-SYNC-FAIL
**From:** 推進器（scripts/py/main_sync.py，規則 0）
**To:** coordinator
**Assignee:** coordinator
**Background:** {ts} 本機 main 無法自動同步 origin/main（2026-12-10 起推進器規則 0 每 180 秒同步一次；本機 main 落後時推進器與 hooks 會繼續跑舊腳本）。
同一個 origin/main sha 只寫一次；前一版見 `git -C {ctx.root} log -p -- handoff/{HANDOFF}`。
**原因：** {reason}
**origin/main：** {target or '（未知）'}
**本機 main：** {local or '（未知）'}
**本機有、GitHub 沒有的 commit（前 10）：**
{short_log(ctx, f"{target}..{local}") if target and local else '（無法計算）'}
**GitHub 有、本機沒有的 commit（前 10）：**
{short_log(ctx, f"{local}..{target}") if target and local else '（無法計算）'}
**Scope:** 只處理本機 main 與 origin/main 的同步；不得 stash／reset --hard／丟棄主 tree 的未提交改動。
**Acceptance Criteria:** `python3 -I {ctx.root}/scripts/py/main_sync.py --root {ctx.root}` 最後一行為 `MAIN-SYNC OK …`。
**Steps:**
1. Bash：`git -C {ctx.root} status --short` 與上方兩段 commit 清單，判斷是衝突、未提交改動擋住（would be overwritten）、或主 tree 不在 main／merge 進行中。
2. 依原因裁決（例：未提交改動擋住 → 交 triage／lead 清理該檔；衝突 → 開 worktree 合併後走 PR，或裁決以哪邊為準）；決定與理由寫在 Reply 區。
3. 修好後推進器下一輪自動重試；或手動執行 Acceptance Criteria 的指令並貼輸出。
**Notes:** 本腳本不推送、不 abort 別人的 merge、不碰工作樹的未提交改動。

## Reply
"""
    try:
        ctx.handoff.mkdir(parents=True, exist_ok=True)
        tmp = ctx.handoff / f".{HANDOFF}.tmp"
        tmp.write_text(body, encoding="utf-8")
        os.replace(tmp, ctx.handoff / HANDOFF)
        ctx.pump_dir.mkdir(parents=True, exist_ok=True)
        st.write_text(target + "\n", encoding="utf-8")
    except OSError:
        return False
    return True


def note_error(ctx, msg):
    """ERROR：原因改變才記 log。"""
    st = ctx.pump_dir / "main-sync-err"
    try:
        if st.read_text(encoding="utf-8").strip() == msg:
            return
    except OSError:
        pass
    ctx.log("main-sync", f"ERROR {msg}")
    try:
        st.write_text(msg + "\n", encoding="utf-8")
    except OSError:
        pass


def clear_state(ctx):
    for n in ("main-sync-fail", "main-sync-err"):
        try:
            (ctx.pump_dir / n).unlink()
        except OSError:
            pass


def sync(ctx):
    """→ (最後一行, exit code)。"""
    head = git1(ctx, "symbolic-ref", "-q", "HEAD")
    local = git1(ctx, "rev-parse", "-q", "--verify", "refs/heads/main")
    if head != "refs/heads/main":
        return "FAIL", f"主 working tree 不在 main（{head or 'detached HEAD'}），無法同步本機 main", "", local
    if git1(ctx, "rev-parse", "-q", "--verify", "MERGE_HEAD"):
        return "FAIL", "主 working tree 有進行中的 merge（不是 main_sync.py 開的，不 abort）", "", local
    rc, _, e = ctx.git("fetch", "-q", "origin", "main", timeout=FETCH_TIMEOUT)
    if rc:
        return "ERROR", f"git fetch origin main 失敗：{L.last_line(e)[:200]}", "", local
    target = git1(ctx, "rev-parse", "-q", "--verify", "refs/remotes/origin/main^{commit}")
    if not target:
        return "ERROR", "fetch 後沒有 refs/remotes/origin/main", "", local
    if ctx.git("merge-base", "--is-ancestor", target, "refs/heads/main")[0] == 0:
        return "OK", "up-to-date", target, local
    err = L.sync_main(ctx, target, "origin/main", wait=LOCK_WAIT, who="main_sync.py")
    after = git1(ctx, "rev-parse", "refs/heads/main")
    if err:
        return ("ERROR" if err.startswith(TRANSIENT) else "FAIL"), err, target, after or local
    if after == local:
        return "OK", "up-to-date", target, after
    return "OK", f"{'ff' if after == target else 'merged'} {after[:12]}", target, after


def main(argv):
    if len(argv) not in (2, 4) or argv[0] != "--root" or (len(argv) == 4 and (argv[2] != "--every" or not argv[3].isdigit())):
        print("MAIN-SYNC ERROR 用法：main_sync.py --root <repo> [--every <秒>]")
        return 4
    ctx = L.Ctx(argv[1])
    ctx.pump_dir.mkdir(parents=True, exist_ok=True)
    last = ctx.pump_dir / "main-sync-last"
    if len(argv) == 4:
        try:
            if time.time() - last.stat().st_mtime < int(argv[3]):
                print("MAIN-SYNC SKIP throttled")
                return 0
        except OSError:
            pass
    last.touch()
    kind, msg, target, local = sync(ctx)
    if kind == "OK":
        clear_state(ctx)
        if msg != "up-to-date":
            ctx.log("main-sync", f"本機 main 同步 origin/main {target[:12]}：{msg}")
        print(f"MAIN-SYNC OK {msg}")
        return 0
    one = " ".join(msg.split())
    if kind == "ERROR":
        note_error(ctx, one)
        print(f"MAIN-SYNC ERROR {one}")
        return 4
    if write_handoff(ctx, target, local, one):
        ctx.log("main-sync", f"FAIL {one}（origin/main {target[:12] or '?'}；已寫 handoff/{HANDOFF}）")
    print(f"MAIN-SYNC FAIL {one}")
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

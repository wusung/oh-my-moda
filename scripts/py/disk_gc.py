"""推進器規則 16（續）：wt-cleanup.sh --apply 的定期／磁碟壓力觸發＋磁碟將滿上報 coordinator。由 pr_gc.py pump 的每小時區塊呼叫。

起因（2026-12-18）：根檔案系統 100%（0 可用），git 無法建分支、推進器與各 agent 停擺。oh-my-moda-wt/ 約 180 個任務 worktree（約 380G，
各有 oh-my-moda/target）；手動 wt-cleanup.sh --apply 釋出約 60G。原本只有規則 16 刪了遠端分支才接著跑 wt-cleanup，
STALE（未合入、閒置 > 24 小時 → 只刪 target/）永遠不會自動清。

2026-12-20（根檔案系統再度 100%）：本檔自 12-18 合入後從未執行——pr_gc.py 把整個每小時區塊放在 review_merge_denied 之後，
推進器在 coordinator-watch.sh 的 herdr pane 內執行而被拒，且不留 log。修正：每次評估都記 [gc] DISK <pct>% wt-cleanup=<觸發|none>；
磁碟清理不受 review_merge_denied 限制；推進器呼叫時清理改背景執行（`disk_gc.py --root R run --why …`，.pump/disk-gc.lock 同時最多一個），
不阻塞推進器一輪；wt-cleanup 之後接 wt_target_gc.py --apply（已合入／PR 已關閉、閒置 worktree 只刪 target/）。
2026-12-20 14:xx（磁碟又到 95%，自動清理釋出約 0）：改為先跑 wt_target_gc.py --apply（磁碟 ≥ DISK_CLEAN_PCT 時不要求合入、
閒置門檻 2 小時；釋出量遠大於 wt-cleanup）再跑 wt-cleanup.sh --apply；兩步各記釋出 GB（shutil.disk_usage 前後 free 差）。
2026-12-20 19:xx（磁碟 94%，ommd-sandbox/ 約 51G、269 個一次性沙盒從未清）：target-gc 之後、wt-cleanup 之前加跑
sandbox_gc.py --apply（閒置 ≥ SANDBOX_KEEP_H〔24；磁碟壓力下 SANDBOX_PRESSURE_KEEP_H 6〕小時、無 pane／行程 cwd、非符號連結、
非長駐清單的頂層沙盒整個刪除），記 [gc] sandbox removed=<n> freed=<X>G 一行。
2026-12-23（磁碟 ≥ 95%，約 70 個 ppid＝1 的孤兒 `ommd --interactive` 讓約 30 個 worktree 的 target/ 永遠 KEEP）：wt_target_gc.py 不再把
「exe 是該 worktree 自己的 target/*/ommd、ppid＝1、無 pane」的行程算使用中（不殺行程）；磁碟 ≥ DISK_ALERT_PCT 時閒置門檻改
TARGET_ALERT_IDLE_H（預設 0.75 小時）。門檻由 wt_target_gc.py 依當輪磁碟用量自行決定，本檔呼叫方式不變（環境變數原樣傳入）。

觸發（任一成立就依序跑 wt_target_gc.py --apply、sandbox_gc.py --apply、wt-cleanup.sh --apply；分類與刪除範圍由這三支決定，本檔不刪任何東西）：
  (a) 本輪刪了遠端分支（原觸發）；
  (b) 距上次執行 ≥ WT_CLEAN_EVERY 秒（預設 21600；戳記 docs/coordination/.pump/wt-cleanup-at）；
  (c) oh-my-moda-wt 所在檔案系統用量 ≥ DISK_CLEAN_PCT %（預設 85；shutil.disk_usage，同 df 的 used/(used+avail)）。
  每次執行記 patrol.log [gc] 一行（觸發原因、前後用量、target-gc 與 wt-cleanup 各自的最後一行與釋出 GB）。
上報：清理後（沒清理則為當下）用量 ≥ DISK_ALERT_PCT %（預設 95）→ 寫／覆寫 handoff/DISK-full-coordinator.md
  （df 數字＋前 10 大 worktree 的 target/ 大小；每 DISK_ALERT_EVERY 秒最多一次，預設 21600，戳記 .pump/disk-alert-at），
  推送由規則 15（work_audit.py 未結的 *-coordinator.md）處理，本檔不呼叫 herdr。
"""
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

WT_STAMP = "wt-cleanup-at"
ALERT_STAMP = "disk-alert-at"
HANDOFF = "DISK-full-coordinator.md"
DU_BUDGET = 120   # 量 target/ 的總秒數上限（逐一 du，超過就停）
GB = 1024 ** 3
PANE_VARS = ("HERDR_PANE_ID", "HERDR_TAB_ID", "HERDR_ENV")   # 同 pr_pump.PANE_VARS


def env_num(k, d):
    try:
        return float(os.environ.get(k) or d)
    except ValueError:
        return d


def mtime(p):
    try:
        return Path(p).stat().st_mtime
    except OSError:
        return 0.0


def touch(ctx, name, now):
    """寫戳記；磁碟滿寫不進去時不擋清理（下一輪再試）。"""
    try:
        ctx.pump_dir.mkdir(parents=True, exist_ok=True)
        (ctx.pump_dir / name).write_text(str(int(now)))
    except OSError:
        pass


def wt_dir(ctx):
    d = Path(os.environ.get("WT_CLEANUP_DIR") or f"{ctx.root}-wt")
    return d if d.is_dir() else ctx.root


def usage(path):
    """→ (pct, total, used, free)；pct 同 df（used/(used+avail)）。查不到 → None。"""
    try:
        u = shutil.disk_usage(path)
    except OSError:
        return None
    base = u.used + u.free
    return (100.0 * u.used / base if base else 0.0), u.total, u.used, u.free


def triggers(ctx, deleted, now, pct):
    why = [f"刪除 {deleted} 條遠端分支"] if deleted else []
    every = env_num("WT_CLEAN_EVERY", 21600)
    if now - mtime(ctx.pump_dir / WT_STAMP) >= every:
        why.append(f"距上次 ≥ {int(every // 3600)} 小時")
    if pct is not None and pct >= env_num("DISK_CLEAN_PCT", 85):
        why.append(f"磁碟 {pct:.0f}% ≥ {env_num('DISK_CLEAN_PCT', 85):g}%")
    return why


def run_cleanup(ctx):
    try:
        r = subprocess.run(["bash", str(ctx.root / "scripts" / "wt-cleanup.sh"), "--apply"], capture_output=True, text=True, timeout=1800)
        lines = [x for x in (r.stdout or "").splitlines() if x.strip()]
        return lines[-1] if lines else f"（無輸出，exit {r.returncode}）"
    except subprocess.TimeoutExpired:
        return "WT-CLEANUP FAIL 逾時 1800 秒"
    except OSError as e:
        return f"WT-CLEANUP FAIL {e.__class__.__name__}"


def target_sizes(wt, budget=DU_BUDGET):
    """→ ([(bytes, 路徑)] 由大到小, 未量完的數量)。只量 <wt>/<名稱>/oh-my-moda/target（非符號連結）。"""
    try:
        cands = sorted(d / "oh-my-moda" / "target" for d in wt.iterdir() if d.is_dir() and not d.is_symlink())
    except OSError:
        return [], 0
    cands = [t for t in cands if t.is_dir() and not t.is_symlink()]
    end, res, left = time.monotonic() + budget, [], 0
    for i, t in enumerate(cands):
        rest = end - time.monotonic()
        if rest <= 0:
            left = len(cands) - i
            break
        try:
            r = subprocess.run(["du", "-sx", "-B1", "--", str(t)], capture_output=True, text=True, timeout=rest)
            n = (r.stdout.split() or ["x"])[0]
            if n.isdigit():
                res.append((int(n), str(t)))
        except subprocess.TimeoutExpired:
            left = len(cands) - i
            break
        except OSError:
            continue
    return sorted(res, reverse=True), left


def write_alert(ctx, wt, before, after, why, result):
    pct, total, used, free = after
    top, left = target_sizes(wt)
    rows = "\n".join(f"{i}. {n / GB:.1f}G `{p}`" for i, (n, p) in enumerate(top[:10], 1)) or "（沒有可量的 target/）"
    if left:
        rows += f"\n（另有 {left} 個 target/ 超過 {DU_BUDGET} 秒預算未量）"
    ts = time.strftime("%Y-%m-%d %H:%M:%S")
    body = f"""**Task ID:** DISK-full
**From:** 推進器（scripts/py/disk_gc.py，規則 16）
**To:** coordinator
**Assignee:** coordinator
**Background:** {ts} `{wt}` 所在檔案系統用量 {pct:.1f}% ≥ DISK_ALERT_PCT {env_num('DISK_ALERT_PCT', 95):g}%（2026-12-18 根檔案系統滿 100%，git 無法建分支、推進器停擺）。
每 {int(env_num('DISK_ALERT_EVERY', 21600) // 3600)} 小時最多覆寫一次；前一版見 `git -C {ctx.root} log -p -- handoff/{HANDOFF}`。
**磁碟：** total {total / GB:.0f}G、used {used / GB:.0f}G、avail {free / GB:.0f}G（{pct:.1f}%）{f"；清理前 {before[0]:.1f}%" if before and before is not after else ""}
**本輪 wt-cleanup：** {f"觸發：{'、'.join(why)} → {result}" if why else "未觸發"}
**前 10 大 worktree target/：**
{rows}
**Scope:** 自動清理只做 wt_target_gc.py（閒置、無 pane／行程 cwd 的 target/）與 wt-cleanup.sh 的分類（MERGED 移除、STALE 刪 target/）；ACTIVE／KEEP 由 coordinator 判斷，不得未經審查刪原始碼、分支或未提交改動。
**Acceptance Criteria:** 用量 < {env_num('DISK_ALERT_PCT', 95):g}%（`df -h {wt}`），處置與理由寫在 Reply 區。
**Steps:**
1. Bash：`bash {ctx.root}/scripts/wt-cleanup.sh`（dry-run，唯讀）看 ACTIVE／KEEP 中佔空間的 worktree 與理由。
2. 依上表裁決：已無人做的任務交 lead 結案（之後 wt-cleanup 會判 MERGED／STALE）；仍有 pane／行程 cwd（ppid＝1、無 pane 的孤兒 ommd 不算）或閒置 < 門檻（TARGET_IDLE_H 2 小時；磁碟 ≥ DISK_ALERT_PCT 時 TARGET_ALERT_IDLE_H 0.75 小時）的大 target/ 與 lead 協調；其他大目錄（sccache、/tmp）自行判斷。
3. 處理後記錄 `df -h` 前後數字於 Reply。
**Notes:** 本單由推進器自動覆寫；推送由規則 15（work_audit.py）處理。

## Reply
"""
    try:
        ctx.handoff.mkdir(parents=True, exist_ok=True)
        tmp = ctx.handoff / f".{HANDOFF}.tmp"
        tmp.write_text(body, encoding="utf-8")
        os.replace(tmp, ctx.handoff / HANDOFF)
        return True
    except OSError:
        return False


def evaluate(ctx, deleted, now):
    """→ (wt, 用量, 觸發原因)，並記一行 [gc] DISK <pct>% wt-cleanup=<觸發|none>（每次評估都記，靜默＝沒評估；2026-12-20 起）。"""
    wt = wt_dir(ctx)
    u = usage(wt)
    why = triggers(ctx, deleted, now, u[0] if u else None)
    ctx.log("gc", fmt_line(u, why))
    return wt, u, why


def fmt_line(u, why):
    return f"DISK {u[0]:.0f}% wt-cleanup={'、'.join(why) or 'none'}" if u else f"DISK ? wt-cleanup={'、'.join(why) or 'none'}"


def run_target_gc(ctx):
    """wt-cleanup 之前：閒置、沒人在用的 worktree 只刪 target/（wt_target_gc.py；磁碟壓力下不要求合入）。→ 最後一行。"""
    try:
        r = subprocess.run([sys.executable, "-I", str(Path(__file__).resolve().parent / "wt_target_gc.py"), "--root", str(ctx.root), "--apply"],
                           capture_output=True, text=True, timeout=1800)
        lines = [x for x in (r.stdout or "").splitlines() if x.strip()]
        return lines[-1] if lines else f"（無輸出，exit {r.returncode}）"
    except subprocess.TimeoutExpired:
        return "WT-TARGET-GC FAIL 逾時 1800 秒"
    except OSError as e:
        return f"WT-TARGET-GC FAIL {e.__class__.__name__}"


def run_sandbox_gc(ctx):
    """target-gc 之後：閒置、沒人在用的 ommd-sandbox/ 頂層沙盒整個刪除（sandbox_gc.py）。→ [gc] 行內容 'sandbox removed=<n> freed=<X>G'。"""
    try:
        r = subprocess.run([sys.executable, "-I", str(Path(__file__).resolve().parent / "sandbox_gc.py"), "--root", str(ctx.root), "--apply"],
                           capture_output=True, text=True, timeout=1800)
        lines = [x for x in (r.stdout or "").splitlines() if x.strip()]
        last = lines[-1] if lines else f"（無輸出，exit {r.returncode}）"
    except subprocess.TimeoutExpired:
        last = "SANDBOX-GC FAIL 逾時 1800 秒"
    except OSError as e:
        last = f"SANDBOX-GC FAIL {e.__class__.__name__}"
    m = re.search(r"removed=(\d+) .*freed=([\d.]+G)", last)
    return f"sandbox removed={m[1]} freed={m[2]}" + ("" if last.startswith("SANDBOX-GC DONE") else f"（{last[:160]}）") if m \
        else f"sandbox removed=0 freed=0.0G（{last[:160]}）"


def freed_gb(a, b):
    """兩次 usage() 之間釋出的 GB（free 增量，不為負）；查不到 → '?'。"""
    return f"{max(0, b[3] - a[3]) / GB:.1f}GB" if a and b else "?"


def execute(ctx, wt, before, why, now):
    """依觸發先跑 wt_target_gc.py --apply、sandbox_gc.py --apply，再跑 wt-cleanup.sh --apply，清理後仍 ≥ DISK_ALERT_PCT 則上報。→ (是否執行清理, 是否寫上報單)。"""
    after, result = before, ""
    if why:
        touch(ctx, WT_STAMP, now)
        tgc = run_target_gc(ctx)
        mid = usage(wt)
        ctx.log("gc", run_sandbox_gc(ctx))   # 釋出量取自 sandbox_gc.py 自己的 freed=
        mid2 = usage(wt)
        result = run_cleanup(ctx)
        after = usage(wt)
        pa = f"{before[0]:.0f}%→{after[0]:.0f}%" if before and after else "?"
        ctx.log("gc", f"target-gc（釋出 {freed_gb(before, mid)}）：{tgc[:160]}；wt-cleanup.sh --apply（釋出 {freed_gb(mid2, after)}）：{result[:200]}"
                      f"（觸發：{'、'.join(why)}；磁碟 {pa}）")
    wrote = False
    if after and after[0] >= env_num("DISK_ALERT_PCT", 95) and now - mtime(ctx.pump_dir / ALERT_STAMP) >= env_num("DISK_ALERT_EVERY", 21600):
        touch(ctx, ALERT_STAMP, now)
        wrote = write_alert(ctx, wt, before, after, why, result)
        ctx.log("gc", f"磁碟 {after[0]:.1f}% ≥ {env_num('DISK_ALERT_PCT', 95):g}% → handoff/{HANDOFF}{'' if wrote else '（寫入失敗）'}")
    return bool(why), wrote


def spawn(ctx, why):
    """背景執行清理（wt-cleanup --apply 可達 30 分鐘，不阻塞推進器一輪）；去掉 herdr pane 變數（同 pr_pump.worker_env）。"""
    env = {k: v for k, v in os.environ.items() if k not in PANE_VARS}
    cmd = [sys.executable, "-I", str(Path(__file__).resolve()), "--root", str(ctx.root), "run"] + [x for w in why for x in ("--why", w)]
    try:
        subprocess.Popen(cmd, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                         start_new_session=True, close_fds=True, env=env)
        return True
    except OSError as e:
        ctx.log("gc", f"disk_gc 背景清理啟動失敗：{e.__class__.__name__}")
        return False


def pump(ctx, deleted, now, background=False):
    """規則 16 每小時區塊。background＝推進器呼叫：觸發時 touch 戳記後背景執行 execute，立即回傳 (True, False)。"""
    wt, before, why = evaluate(ctx, deleted, now)
    if why and background and os.environ.get("DISK_GC_SYNC") != "1":   # DISK_GC_SYNC=1：測試用，同步執行
        touch(ctx, WT_STAMP, now)
        return spawn(ctx, why), False
    return execute(ctx, wt, before, why, now)


def worker(root, why):
    """背景程序：同時最多一個（.pump/disk-gc.lock）。"""
    import fcntl
    import pr_lib as L
    ctx, now = L.Ctx(root), time.time()
    try:
        ctx.pump_dir.mkdir(parents=True, exist_ok=True)
        lk = open(ctx.pump_dir / "disk-gc.lock", "a")
        fcntl.flock(lk, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        ctx.log("gc", "上一輪磁碟清理仍在執行，略過")
        return 0
    except OSError:
        lk = None   # 磁碟滿開不了鎖檔：照跑（wt-cleanup 自帶 flock）
    wt = wt_dir(ctx)
    execute(ctx, wt, usage(wt), why, now)
    return 0


def plan_line(ctx, now):
    """乾跑：→ 'DISK <pct>% wt-cleanup=<觸發|none>'（不執行、不寫戳記、不記 log）。"""
    u = usage(wt_dir(ctx))
    return fmt_line(u, triggers(ctx, 0, now, u[0] if u else None))


if __name__ == "__main__":
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("cmd", choices=("run",))
    ap.add_argument("--why", action="append", default=[])
    a = ap.parse_args()
    sys.path.append(str(Path(__file__).resolve().parent))
    sys.exit(worker(a.root, a.why or ["手動"]))

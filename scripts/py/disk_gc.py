"""推進器規則 16（續）：wt-cleanup.sh --apply 的定期／磁碟壓力觸發＋磁碟將滿上報 coordinator。由 pr_gc.py pump 的每小時區塊呼叫。

起因（2026-12-18）：根檔案系統 100%（0 可用），git 無法建分支、推進器與各 agent 停擺。oh-my-moda-wt/ 約 180 個任務 worktree（約 380G，
各有 oh-my-moda/target）；手動 wt-cleanup.sh --apply 釋出約 60G。原本只有規則 16 刪了遠端分支才接著跑 wt-cleanup，
STALE（未合入、閒置 > 24 小時 → 只刪 target/）永遠不會自動清。

觸發（任一成立就跑 wt-cleanup.sh --apply；分類與刪除範圍完全由 wt-cleanup 決定，本檔不刪任何東西）：
  (a) 本輪刪了遠端分支（原觸發）；
  (b) 距上次執行 ≥ WT_CLEAN_EVERY 秒（預設 21600；戳記 docs/coordination/.pump/wt-cleanup-at）；
  (c) oh-my-moda-wt 所在檔案系統用量 ≥ DISK_CLEAN_PCT %（預設 85；shutil.disk_usage，同 df 的 used/(used+avail)）。
  每次執行記 patrol.log [gc] 一行（觸發原因、前後用量、wt-cleanup 最後一行）。
上報：清理後（沒清理則為當下）用量 ≥ DISK_ALERT_PCT %（預設 95）→ 寫／覆寫 handoff/DISK-full-coordinator.md
  （df 數字＋前 10 大 worktree 的 target/ 大小；每 DISK_ALERT_EVERY 秒最多一次，預設 21600，戳記 .pump/disk-alert-at），
  推送由規則 15（work_audit.py 未結的 *-coordinator.md）處理，本檔不呼叫 herdr。
"""
import os
import shutil
import subprocess
import time
from pathlib import Path

WT_STAMP = "wt-cleanup-at"
ALERT_STAMP = "disk-alert-at"
HANDOFF = "DISK-full-coordinator.md"
DU_BUDGET = 120   # 量 target/ 的總秒數上限（逐一 du，超過就停）
GB = 1024 ** 3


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
**Scope:** 自動清理只做 wt-cleanup.sh 的分類（MERGED 移除、STALE 刪 target/）；ACTIVE／KEEP 由 coordinator 判斷，不得未經審查刪原始碼、分支或未提交改動。
**Acceptance Criteria:** 用量 < {env_num('DISK_ALERT_PCT', 95):g}%（`df -h {wt}`），處置與理由寫在 Reply 區。
**Steps:**
1. Bash：`bash {ctx.root}/scripts/wt-cleanup.sh`（dry-run，唯讀）看 ACTIVE／KEEP 中佔空間的 worktree 與理由。
2. 依上表裁決：已無人做的任務交 lead 結案（之後 wt-cleanup 會判 MERGED／STALE）；閒置但 < 24 小時的大 target/ 與 lead 協調；其他大目錄（sccache、/tmp）自行判斷。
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


def pump(ctx, deleted, now):
    """規則 16 每小時區塊：依觸發執行 wt-cleanup.sh --apply，清理後仍 ≥ DISK_ALERT_PCT 則上報。→ (是否執行清理, 是否寫上報單)。"""
    wt = wt_dir(ctx)
    before = usage(wt)
    why = triggers(ctx, deleted, now, before[0] if before else None)
    after, result = before, ""
    if why:
        touch(ctx, WT_STAMP, now)
        result = run_cleanup(ctx)
        after = usage(wt)
        pa = f"{before[0]:.0f}%→{after[0]:.0f}%" if before and after else "?"
        ctx.log("gc", f"wt-cleanup.sh --apply（觸發：{'、'.join(why)}；磁碟 {pa}）：{result[:200]}")
    wrote = False
    if after and after[0] >= env_num("DISK_ALERT_PCT", 95) and now - mtime(ctx.pump_dir / ALERT_STAMP) >= env_num("DISK_ALERT_EVERY", 21600):
        touch(ctx, ALERT_STAMP, now)
        wrote = write_alert(ctx, wt, before, after, why, result)
        ctx.log("gc", f"磁碟 {after[0]:.1f}% ≥ {env_num('DISK_ALERT_PCT', 95):g}% → handoff/{HANDOFF}{'' if wrote else '（寫入失敗）'}")
    return bool(why), wrote


def plan_line(ctx, now):
    """乾跑：→ 'DISK <pct>% wt-cleanup=<觸發|none>'（不執行、不寫戳記）。"""
    u = usage(wt_dir(ctx))
    why = triggers(ctx, 0, now, u[0] if u else None)
    return f"DISK {u[0]:.0f}% wt-cleanup={'、'.join(why) or 'none'}" if u else "DISK ? wt-cleanup=?"

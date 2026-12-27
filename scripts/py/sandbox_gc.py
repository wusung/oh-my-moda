#!/usr/bin/env -S python3 -I
"""推進器規則 16 (c) 的沙盒回收：刪除 ommd-sandbox/ 下閒置、沒人在用的頂層子目錄（每輪 qa／triage／回歸的一次性沙盒）。
由 scripts/py/disk_gc.py 在 wt_target_gc.py 之後、wt-cleanup.sh 之前呼叫 --apply；coordinator 也可手動乾跑。

起因（2026-12-20 19:xx）：根檔案系統 94%，/home/ubuntu/Workspace/ommd-sandbox 約 51G、269 個子目錄（boot-sandbox.sh 的
YYYYMMDD-HHMMSS、qa／triage 自建的 triage-rg-183645、qa-v09acc…）。boot-sandbox.sh 只在被呼叫時清自己的時間戳目錄，
其他名稱的沙盒從來沒有東西刪；disk_gc 原本只處理 worktree 的 target/。

判定（只看 <BASE> 的直接子項；BASE 預設 <repo 上層>/ommd-sandbox，SANDBOX_DIR 可覆寫，以 realpath 為準）：
  不列    一般檔案（typescript、*.log、*.hash.before 等）——只處理目錄
  KEEP    符號連結（不跟隨、不刪）；realpath ≠ <BASE>/<名稱>（逃逸）；
          名稱符合長駐清單 SANDBOX_GC_KEEP_RE（預設 ^qa-brief$，理由見下）；
          herdr pane 的 cwd／foreground_cwd 或任何行程的 cwd 在其中（wt_sweommd.collect_facts，同 wt_target_gc.py）；
          閒置 < 保留時數：normal 模式 SANDBOX_KEEP_H（預設 24）小時，磁碟 ≥ DISK_CLEAN_PCT（預設 85）時 SANDBOX_PRESSURE_KEEP_H（預設 6）小時
  份數上限（independent-dev-20261227，2026-12-27：回歸沙盒每個約 18G、每 2～3 小時 1 個，累積 213G）：名稱為 YYYYMMDD-HHMMSS
          的沙盒依名稱新到舊，第 SANDBOX_KEEP_MAX（預設 3）個以後的，保留時數縮為 SANDBOX_CAP_IDLE_H（預設 2）小時，不看磁碟用量；
          使用中的保護（pane／行程 cwd、proc_guard）照舊，所以執行中的沙盒超過份數也不刪
  DEL     其餘 → --apply 以 shutil.rmtree 刪除（不跟隨符號連結）
回歸固定執行檔（regress_pin.py 的 <tmp>/regress-pin-*/ommd）：以隔離 HOME 執行、沒有登記，proc_guard 判為「位置不明、涵蓋所有路徑」；
  回歸幾乎不間斷，2026-12-26 11:06 起每輪都 removed=0。本檔忽略這種「無證據」的行程：它所在的沙盒由驅動它的 regress_home_guard.py／
  timeout／bash（cwd 可讀）與閒置門檻保護（同 proc_guard 對 target/ 開發版的處理）。有證據、已登記或其他路徑的 ommd 照舊。
「閒置」＝now − 目錄本身與其直接子項的 lstat mtime 最大值（不跟隨符號連結）。沙盒內有 git clone 時，commit 會更新 .git/ 的 mtime。
長駐目錄（2026-12-20 盤點）：
  - 腳本固定名稱的沙盒：無。boot-sandbox.sh 每次建新的 <BASE>/YYYYMMDD-HHMMSS（建立前以本檔 --stamps-only 清理；內容是 main 的
    git clone，可重建）；qa-start.sh 以 <BASE> 本身為 qa tab 的 cwd（BASE 本身永不刪，只刪子目錄）；cargo_gate.py 只擋編譯。
  - qa-brief：qa 會話給子代理的跨輪摘要（RC1-brief.md／RC2-brief.md／pending.md，數 KB），qa 的 pane cwd 在 <BASE> 而非其中，
    cwd 保護不涵蓋；qa 閒置超過保留時數後回來仍要讀 → 預設排除。
  - 其他自建名稱（qa-tools、triage-model、d067-tools…）只在單次任務的交接單／會話中引用，閒置後照常刪。
--apply：herdr 查詢失敗或行程 cwd 掃描失敗（/proc 讀不到任何其他行程）就拒絕；每個刪除前重掃行程 cwd 並重判本目錄，不再是 DEL 就 SKIP。
輸出：第一行 `MODE <pressure|normal> 磁碟 <pct>%…`；每個目錄一行 `<DEL|KEEP> <路徑> <理由>`；乾跑最後一行
  `SANDBOX-GC DRY remove=<n> keep=<n> size=<X>G mode=<m>`（size＝DEL 目錄 du 合計，超過 DU_BUDGET 秒未量者另記 unmeasured=<n>）；
  --apply 動作行 `DO rm -rf <路徑>`／`SKIP <路徑> <理由>`，最後一行 `SANDBOX-GC DONE|PARTIAL removed=<n> skipped=<n> freed=<X>G mode=<m>`
  （PARTIAL exit 1）| `SANDBOX-GC SKIP <BASE> 不存在` | `SANDBOX-GC FAIL <原因>`（exit 1）
用法：sandbox_gc.py --root <主 repo> [--base <沙盒目錄>] [--now <epoch>] [--stamps-only] [--apply]
  --stamps-only：只處理 YYYYMMDD-HHMMSS 沙盒（boot-sandbox.sh 建立前呼叫）
"""
import argparse
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import proc_guard as PG  # noqa: E402
import wt_sweommd as S  # noqa: E402

GB = 1024 ** 3
STAMP = re.compile(r"\d{8}-\d{6}")   # boot-sandbox.sh 的沙盒名稱
REGRESS_PIN = re.compile(r"/regress-pin-[^/]+/[^/]+")
DU_BUDGET = 300   # 乾跑量 DEL 目錄大小的總秒數上限


def env_num(k, d):
    try:
        return float(os.environ.get(k) or d)
    except ValueError:
        return float(d)


def keep_re():
    try:
        return re.compile(os.environ.get("SANDBOX_GC_KEEP_RE") or r"^qa-brief$")
    except re.error:
        return re.compile(r"^qa-brief$")


def base_dir(root, base=None):
    return Path(base or os.environ.get("SANDBOX_DIR") or Path(root).resolve().parent / "ommd-sandbox")


def mode_of(base):
    """→ (pressure, 保留時數, MODE 行)；磁碟用量同 df（used/(used+avail)）。"""
    try:
        u = shutil.disk_usage(base)
        pct = 100.0 * u.used / (u.used + u.free) if u.used + u.free else 0.0
    except OSError:
        pct = None
    lim = env_num("DISK_CLEAN_PCT", 85)
    pressure = pct is not None and pct >= lim
    keep_h = env_num("SANDBOX_PRESSURE_KEEP_H", 6) if pressure else env_num("SANDBOX_KEEP_H", 24)
    shown = f"{pct:.1f}%" if pct is not None else "?"
    return pressure, keep_h, f"MODE {'pressure' if pressure else 'normal'} 磁碟 {shown}（DISK_CLEAN_PCT {lim:g}%）保留 {keep_h:g} 小時"


def newest_mtime(d):
    """目錄本身與直接子項的 lstat mtime 最大值（不跟隨符號連結）。"""
    try:
        best = os.lstat(d).st_mtime
        with os.scandir(d) as it:
            for e in it:
                try:
                    best = max(best, e.stat(follow_symlinks=False).st_mtime)
                except OSError:
                    continue
    except OSError:
        return None
    return best


def relevant(unk):
    """去掉回歸固定執行檔中「無證據、只因沒有登記而涵蓋全部」的行程（理由見檔頭）。"""
    return [u for u in unk if u.evidence or u.why != "沒有登記" or not REGRESS_PIN.search(u.argv0)]


def over_cap(names):
    """→ 超過份數上限的時間戳沙盒名稱（依名稱新到舊，第 SANDBOX_KEEP_MAX 個以後）。"""
    return set(sorted((n for n in names if STAMP.fullmatch(n)), reverse=True)[max(0, int(env_num("SANDBOX_KEEP_MAX", 3))):])


def gather(root):
    """→ (cwds, 致命錯誤, 讀不到 cwd／exe 的同使用者行程 [proc_guard.Unknown])。herdr pane cwd／foreground_cwd＋行程 cwd；gh 失敗與本檔無關，忽略。"""
    facts = S.collect_facts(root)
    fatal = [x for x in facts.err.split("；") if x and not x.startswith("gh")]
    if not facts.pcwds:
        fatal.append("行程 cwd 掃描失敗（/proc 讀不到其他行程）")
    return facts.cwds | facts.pcwds, "；".join(fatal), relevant(facts.unk)


def judge(base, path, cwds, now, keep_h, unk=()):
    """→ (DEL|KEEP, 理由) 或 None（不是 BASE 的直接子目錄／一般檔案）。base 須為 realpath。"""
    if path.parent != base:
        return None
    if path.is_symlink():
        return "KEEP", "符號連結，不跟隨、不刪"
    if not path.is_dir():
        return None
    if os.path.realpath(path) != str(base / path.name):
        return "KEEP", "realpath 不在 ommd-sandbox 之下（逃逸），不刪"
    if keep_re().match(path.name):
        return "KEEP", "長駐目錄（SANDBOX_GC_KEEP_RE），不刪"
    if S.under(path, cwds):
        return "KEEP", "有 agent／行程的 cwd 在其中"
    hit = PG.covering(unk, path)
    if hit:
        return "KEEP", f"讀不到 cwd／exe 的同使用者行程 pid {','.join(str(u.pid) for u in hit)}（D-187，不確定就不刪）"
    m = newest_mtime(path)
    if m is None:
        return "KEEP", "讀不到 mtime"
    age = (now - m) / 3600
    if age < keep_h:
        return "KEEP", f"最後修改 {age:.1f} 小時前（< {keep_h:g} 小時）"
    return "DEL", f"閒置 {age:.0f} 小時、沒人在用 → 整個刪除"


def plan(base, cwds, now, keep_h, unk=(), stamps_only=False):
    """→ [(路徑, DEL|KEEP, 理由, 該目錄的保留時數)]。"""
    try:
        names = sorted(os.listdir(base))
    except OSError:
        return []
    rows, capped = [], over_cap(n for n in names if (base / n).is_dir() and not (base / n).is_symlink())
    for n in names:
        if stamps_only and not STAMP.fullmatch(n):
            continue
        h = min(keep_h, env_num("SANDBOX_CAP_IDLE_H", 2)) if n in capped else keep_h
        j = judge(base, base / n, cwds, now, h, unk)
        if j:
            rows.append((base / n, j[0], j[1] + ("（超過份數上限）" if n in capped else ""), h))
    return rows


def du_total(paths, budget=DU_BUDGET):
    """→ (bytes 合計, 未量數)。du -sx（不跨檔案系統、不跟隨符號連結）。"""
    end, total = time.monotonic() + budget, 0
    for i, p in enumerate(paths):
        rest = end - time.monotonic()
        if rest <= 0:
            return total, len(paths) - i
        try:
            r = subprocess.run(["du", "-sx", "-B1", "--", str(p)], capture_output=True, text=True, timeout=rest)
            n = (r.stdout.split() or ["x"])[0]
            total += int(n) if n.isdigit() else 0
        except subprocess.TimeoutExpired:
            return total, len(paths) - i
        except OSError:
            continue
    return total, 0


def free_bytes(p):
    try:
        return shutil.disk_usage(p).free
    except OSError:
        return 0


def apply(base, rows, cwds, fixed_now):
    """逐一刪除 DEL；每刪前重掃行程 cwd 並重判。→ (removed, skipped)。"""
    done = skipped = 0
    for p, cls, _, keep_h in rows:
        if cls != "DEL":
            continue
        now_cwds = cwds | S.proc_cwds()   # 刪除前重查（可能有人剛進去）
        pmap = S.pane_cwd_map()   # 與規劃時同樣以 herdr pane cwd 作為證據（PR-796 review）
        if pmap is None:
            skipped += 1
            print(f"SKIP {p} 執行前重查：herdr pane list 失敗，不刪（fail closed）")
            continue
        now_unk = relevant(S.unknown_procs(pane_cwds=pmap))
        j = judge(base, p, now_cwds, time.time() if fixed_now is None else fixed_now, keep_h, now_unk)
        if not j or j[0] != "DEL":
            skipped += 1
            print(f"SKIP {p} 執行前重查：{j[1] if j else '已不存在'}")
            continue
        try:
            shutil.rmtree(p)
            done += 1
            print(f"DO rm -rf {p}")
        except OSError as e:
            skipped += 1
            print(f"SKIP {p} rm 失敗：{e.__class__.__name__}")
    return done, skipped


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--base")
    ap.add_argument("--now", type=float)
    ap.add_argument("--stamps-only", action="store_true")
    ap.add_argument("--apply", action="store_true")
    a = ap.parse_args(argv)
    base = base_dir(a.root, a.base)
    if not base.is_dir() or base.is_symlink():
        print(f"SANDBOX-GC SKIP {base} 不存在")
        return 0
    base = Path(os.path.realpath(base))
    now = a.now or time.time()
    pressure, keep_h, mline = mode_of(base)
    mode = "pressure" if pressure else "normal"
    print(mline)
    cwds, fatal, unk = gather(a.root)
    for u in unk:
        print(u.line(), file=sys.stderr)
    if fatal:
        print(f"WARN {fatal}（cwd 保護無法確認）")
    rows = plan(base, cwds, now, keep_h, unk, a.stamps_only)
    for p, cls, why, _ in rows:
        print(f"{cls} {p} {why}")
    dels = [r[0] for r in rows if r[1] == "DEL"]
    if not a.apply:
        size, left = du_total(dels)
        print(f"SANDBOX-GC DRY remove={len(dels)} keep={len(rows) - len(dels)} size={size / GB:.1f}G"
              f"{f' unmeasured={left}' if left else ''} mode={mode}")
        return 0
    if fatal:
        print(f"SANDBOX-GC FAIL {fatal}，拒絕 --apply")
        return 1
    before = free_bytes(base)
    done, skipped = apply(base, rows, cwds, a.now)
    freed = max(0, free_bytes(base) - before)
    print(f"SANDBOX-GC {'PARTIAL' if skipped else 'DONE'} removed={done} skipped={skipped} freed={freed / GB:.1f}G mode={mode}")
    return 1 if skipped else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

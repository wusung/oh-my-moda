#!/usr/bin/env -S python3 -I
"""推進器規則 16 (d)：/tmp（tmpfs）測試殘留回收＋閒置大檔通知 coordinator。由 pr_gc.py pump 的每小時區塊呼叫；coordinator 也可手動乾跑。

起因（2026-12-23 TMP-tmpfs-memory）：/tmp 是 tmpfs（上限 16G，直接占記憶體），已用 11G；第一層 52,135 項，多數是 cargo test 留下的假 HOME／
會話目錄（ommd-test-home*、ommd-sa049-home*、ommd-d180*…，前綴取自 crates 測試碼 `"ommd-…"`），另有 22 個 > 30MB 的驗證用 ommd 執行檔
（每個約 260MB，pmbin-*、d164-*…）；可用記憶體降到約 3G，mem_gate 擋住所有新 swe。測試不清假 HOME 屬產品端問題（lead 另派），本檔只做防止累積。

回收（只看 <TMP> 第一層；TMP 預設 /tmp，TMP_GC_ROOT 可覆寫）——全部成立才 DEL：
  名稱以 `ommd-` 開頭，且不是產品共用根目錄：`ommd-<數字>`（scratchpad 樹 /tmp/ommd-<uid>，scratchpad.rs tree_root；
  所有 session 共用，由產品自己的保留期清理）與 `ommd-<uuid>`（ToolResults::private() 的 tool-results，session 結束才刪）
  與 `ommd-settings-override.json`（`ommd --settings '<JSON>'` 寫入、session 中途重讀，args/apply.rs）一律 KEEP、不走訪；擁有者＝目前使用者（lstat st_uid）；
  閒置 ≥ TMP_GC_AGE 秒（預設 21600）：整棵樹（遞迴、不跟隨符號連結）的 lstat mtime 最大值，走訪超過 TMP_GC_WALK 項（預設 200000）→ KEEP；
  樹內沒有 > TMP_BIG_MB 的一般檔案（含大檔的項目不刪，只走下方大檔通知，由擁有角色處理）；
  沒有任何行程以其內路徑為 cwd／exe／開啟檔案（掃 /proc/<pid>/{cwd,exe,fd/*}），且沒有 ommd 登記（scripts/py/ommd_active.py：
  登記的 pid 仍存活且 pid_start 相符，其登記的 cwd 或 exe 在其內）。D-187 後 ommd 的 /proc 連結不可讀，只靠登記才看得到它的 cwd 與 exe。
  已知限制：ommd 以開啟檔案（fd）占用、且 cwd 與 exe 都不在其內的目錄，不在保護範圍內，閒置達 TMP_GC_AGE 後可被 --apply 刪除（PM 2026-12-25 裁定）。
  登記目錄存在但讀不到或格式錯誤 → 整輪 FAIL、不刪（失敗關閉）；登記目錄不存在 → 沒有登記。
  且沒有「讀不到 cwd／exe 的同使用者行程」依 proc_guard 的證據（cmdline 路徑、ommd 登記、讀得到時的 environ）涵蓋該路徑
  （D-187：ommd 行程的 cwd／exe 對同使用者也拒讀，不確定就不刪；沒有登記的部署版 ommd 涵蓋全部）。
  符號連結：只 unlink 連結本身，不跟隨、不刪目標；目錄：shutil.rmtree（不跟隨內部符號連結）；其他：unlink。
  每輪最多 TMP_GC_MAX 項（預設 2000），每 REFRESH 項重掃 /proc 並對當前項重新判定；/proc 掃描失敗（讀不到任何其他行程，含中途重掃）→ 停止刪除、FAIL。
  讀不到 cwd／exe 的行程（proc_guard）每輪印一行 `UNKNOWN pid=… …`；pump 記入 patrol.log 的 unknown=<pid,…>。
大檔（<TMP> 之下深度 ≤ 4 的一般檔案，不跟隨符號連結，走訪 TMP_BIG_BUDGET 秒內為限，預設 20）——一律不刪（含 ommd-* 內的大檔）：
  大小 > TMP_BIG_MB（預設 100）MB、擁有者＝目前使用者、mtime 閒置 ≥ TMP_BIG_AGE 秒（預設 7200）、沒有行程使用 → 列入通知；
  pump 印 TSV「tmp-big<TAB>3600<TAB>wD:p12<TAB>訊息」給 pump.sh push（冷卻 3600 秒），請 coordinator 通知擁有角色移到
  /home/ubuntu/Workspace/ommd-sandbox/<角色>/ 或刪除。
輸出：pump → patrol.log `[gc] TMP <pct>% removed=<n> keep=<n> skipped=<n> big=<n>`＋TSV；
  乾跑／--apply → 每項 `<DEL|KEEP> <路徑> <理由>`（KEEP 只列 ommd-* 且非「名稱不符」者）、大檔 `BIG <MB>MB <路徑>`，
  最後一行 `TMP-GC DRY|DONE removed=<n> keep=<n> skipped=<n> big=<n> pct=<X>%` | `TMP-GC FAIL <原因>`（exit 1）
用法：tmp_gc.py [--tmp <dir>] [--now <epoch>] [--apply]
"""
import argparse
import os
import re
import shutil
import stat
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import ommd_active as OA  # noqa: E402
import proc_guard as PG  # noqa: E402

PREFIX = "ommd-"
COORD_PANE = "wD:p12"   # 同 pr_lib.COORD_PANE
PUSH_COOLDOWN = 3600
REFRESH = 500
MB = 1024 ** 2
# 產品共用根目錄：/tmp/ommd-<uid>（scratchpad 樹）、/tmp/ommd-<uuid>（不保存 session 的 tool-results）、
# /tmp/ommd-settings-override.json（ommd --settings '<JSON>'，session 中途重讀）
SHARED = re.compile(r"ommd-(\d+|[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|settings-override\.json)", re.I)


def env_num(k, d):
    try:
        return float(os.environ.get(k) or d)
    except ValueError:
        return float(d)


def tmp_root(arg=None):
    return Path(os.path.realpath(arg or os.environ.get("TMP_GC_ROOT") or "/tmp"))


def proc_refs(tmp, proc="/proc"):
    """→ (行程以 <tmp> 之下路徑為 cwd／exe／開啟檔案的集合, 讀不到 cwd／exe 的同使用者行程 [proc_guard.Unknown])；
    讀不到任何其他行程 → None。"""
    pre, skip, out, seen, unk = str(tmp) + "/", {str(os.getpid())}, set(), 0, []
    try:
        pids = [p for p in os.listdir(proc) if p.isdigit() and p not in skip]
    except OSError:
        return None
    for pid in pids:
        base = f"{proc}/{pid}"
        u = PG.probe(base)
        if u is not None:
            unk.append(u)
            seen += 1
        links = [f"{base}/cwd", f"{base}/exe"]
        try:
            links += [f"{base}/fd/{fd}" for fd in os.listdir(f"{base}/fd")]
        except OSError:
            pass
        for ln in links:
            try:
                t = os.readlink(ln).removesuffix(" (deleted)")
            except OSError:
                continue
            seen += 1
            if t.startswith(pre):
                out.add(t)
    return (out, unk) if seen else None


def used_tops(tmp, refs):
    """被使用路徑在 <tmp> 第一層的名稱集合。"""
    n = len(str(tmp)) + 1
    return {r[n:].split("/", 1)[0] for r in refs}


def scan(p, st, recent, big):
    """→ (最新 mtime, 含大檔, 走訪未完)。遞迴、不跟隨符號連結；遇到 mtime ≥ recent 即提早結束（反正 KEEP）。"""
    best, cap, n = st.st_mtime, int(env_num("TMP_GC_WALK", 200000)), 0
    if not stat.S_ISDIR(st.st_mode):
        return best, stat.S_ISREG(st.st_mode) and st.st_size > big, False
    stack = [p]
    while stack:
        try:
            with os.scandir(stack.pop()) as it:
                for e in it:
                    n += 1
                    if n > cap:
                        return best, False, True
                    try:
                        es = e.stat(follow_symlinks=False)
                    except OSError:
                        continue
                    best = max(best, es.st_mtime)
                    if best >= recent:
                        return best, False, False
                    if stat.S_ISREG(es.st_mode) and es.st_size > big:
                        return best, True, False
                    if stat.S_ISDIR(es.st_mode):
                        stack.append(e.path)
        except OSError:
            continue
    return best, False, False


def judge(tmp, name, tops, now, uid, unk=()):
    """→ (DEL|KEEP, 理由) 或 None（不是 ommd-* 測試產物，不列）。"""
    if not name.startswith(PREFIX):
        return None
    p = tmp / name
    try:
        st = os.lstat(p)
    except OSError:
        return None
    if st.st_uid != uid:
        return "KEEP", "擁有者不是目前使用者"
    if name in tops:
        return "KEEP", "有行程以其內路徑為 cwd／exe／開啟檔案"
    hit = PG.covering(unk, p)
    if hit:
        return "KEEP", f"行程 pid {','.join(str(u.pid) for u in hit)} 讀不到 cwd／exe（D-187），無法排除使用中"
    if SHARED.fullmatch(name):
        return "KEEP", "產品共用項目（ommd-<uid> scratchpad 樹／ommd-<uuid> tool-results／ommd-settings-override.json），不刪"
    lim, big = env_num("TMP_GC_AGE", 21600), env_num("TMP_BIG_MB", 100) * MB
    newest, has_big, partial = scan(p, st, now - lim, big)
    if partial:
        return "KEEP", f"樹太大（> {int(env_num('TMP_GC_WALK', 200000))} 項）未走訪完"
    age = now - newest
    if age < lim:
        return "KEEP", f"最後修改 {age / 3600:.1f} 小時前（< {lim / 3600:g} 小時）"
    if has_big:
        return "KEEP", f"含 > {big / MB:g}MB 大檔（只通知，不刪）"
    kind = "符號連結（只刪連結）" if stat.S_ISLNK(st.st_mode) else "目錄" if stat.S_ISDIR(st.st_mode) else "檔案"
    return "DEL", f"{kind}閒置 {age / 3600:.0f} 小時、沒人在用"


def remove(p):
    st = os.lstat(p)
    if stat.S_ISDIR(st.st_mode):
        shutil.rmtree(p)
    else:
        os.unlink(p)   # 符號連結：只刪連結本身


def big_files(tmp, refs, now, uid, budget=None):
    """→ [(bytes, 路徑)] 由大到小。深度 ≤ 4、不跟隨符號連結、時間預算內。"""
    lim, age = env_num("TMP_BIG_MB", 100) * MB, env_num("TMP_BIG_AGE", 7200)
    end = time.monotonic() + (env_num("TMP_BIG_BUDGET", 20) if budget is None else budget)
    out, stack = [], [(str(tmp), 1)]
    while stack and time.monotonic() < end:
        d, depth = stack.pop()
        try:
            with os.scandir(d) as it:
                for e in it:
                    try:
                        st = e.stat(follow_symlinks=False)
                    except OSError:
                        continue
                    if stat.S_ISDIR(st.st_mode) and depth < 4:
                        stack.append((e.path, depth + 1))
                    elif stat.S_ISREG(st.st_mode) and st.st_size > lim and st.st_uid == uid \
                            and now - st.st_mtime >= age and e.path not in refs:
                        out.append((st.st_size, e.path))
        except OSError:
            continue
    return sorted(out, reverse=True)


def pct_of(tmp):
    try:
        v = os.statvfs(tmp)
        used, avail = (v.f_blocks - v.f_bfree) * v.f_frsize, v.f_bavail * v.f_frsize
        return 100.0 * used / (used + avail) if used + avail else 0.0
    except OSError:
        return None


def in_use_refs(tmp, refs_fn, reg_fn):
    """→ (refs, unk, 原因)。/proc 掃描或 ommd 登記讀不到 → (None, None, 原因)；登記的 cwd 與 exe 併入 refs（聯集，失敗關閉）。"""
    got = refs_fn(tmp)
    if got is None:
        return None, None, "行程掃描失敗（/proc 讀不到其他行程），不刪"
    try:
        reg = reg_fn()
    except OA.RegistryError as e:
        return None, None, f"ommd 登記讀取失敗（{e}），不刪"
    refs, unk = got
    pre = str(tmp) + "/"
    refs = set(refs) | {os.fsdecode(c) for c in reg if os.fsdecode(c).startswith(pre)}
    return refs, unk, ""


def run(tmp, now, apply, refs_fn=proc_refs, uid=None, emit=print, reg_fn=OA.live_paths):
    """→ dict(removed, keep, skipped, big, pct, unknown, fail)。refs_fn(tmp) → (refs, unk) 或 None；reg_fn() → 登記路徑；皆可注入（測試）。"""
    uid = os.getuid() if uid is None else uid
    res = {"removed": 0, "keep": 0, "skipped": 0, "big": [], "pct": pct_of(tmp), "unknown": [], "fail": ""}
    refs, unk, why = in_use_refs(tmp, refs_fn, reg_fn)
    if refs is None:
        res["fail"] = why
        return res
    res["unknown"] = [u.pid for u in unk]
    for u in unk:
        emit(u.line())
    try:
        names = sorted(n for n in os.listdir(tmp) if n.startswith(PREFIX))
    except OSError as e:
        res["fail"] = f"讀不到 {tmp}：{e.__class__.__name__}"
        return res
    tops, cap, n = used_tops(tmp, refs), int(env_num("TMP_GC_MAX", 2000)), 0
    for name in names:
        j = judge(tmp, name, tops, now, uid, unk)
        if not j:
            continue
        if j[0] == "KEEP" or res["removed"] + res["skipped"] >= cap:
            res["keep"] += 1
            emit(f"KEEP {tmp / name} {j[1] if j[0] == 'KEEP' else f'本輪已達上限 {cap}'}")
            continue
        if not apply:
            res["removed"] += 1
            emit(f"DEL {tmp / name} {j[1]}")
            continue
        n += 1
        if n % REFRESH == 0:   # 長清單中途重掃（可能有人剛進去），重掃後對當前項重新判定
            refs, unk, why = in_use_refs(tmp, refs_fn, reg_fn)
            if refs is None:
                res["fail"] = f"中途重掃失敗（{why}），已刪 {res['removed']} 項後停止"
                return res
            tops = used_tops(tmp, refs)
            j = judge(tmp, name, tops, now, uid, unk)
            if not j:
                continue
            if j[0] == "KEEP":
                res["keep"] += 1
                emit(f"KEEP {tmp / name} {j[1]}")
                continue
        try:
            remove(tmp / name)
            res["removed"] += 1
            emit(f"DEL {tmp / name} {j[1]}")
        except OSError as e:
            res["skipped"] += 1
            emit(f"SKIP {tmp / name} 刪除失敗：{e.__class__.__name__}")
    res["big"] = big_files(tmp, refs, now, uid)
    for size, p in res["big"]:
        emit(f"BIG {size // MB}MB {p}")
    return res


def summary(res):
    pct = "?" if res["pct"] is None else f"{res['pct']:.0f}%"
    return f"removed={res['removed']} keep={res['keep']} skipped={res['skipped']} big={len(res['big'])} pct={pct}"


def big_message(tmp, res):
    rows = "；".join(f"{p}（{s // MB}MB）" for s, p in res["big"][:10])
    more = f"；另 {len(res['big']) - 10} 個" if len(res["big"]) > 10 else ""
    return (f"【回覆 coordinator】推進器（/tmp 大檔）：{tmp} 是 tmpfs（直接占記憶體，用量 {summary(res).split('pct=')[1]}），"
            f"下列 > {env_num('TMP_BIG_MB', 100):g}MB 的檔案閒置 ≥ {env_num('TMP_BIG_AGE', 7200) / 3600:g} 小時且沒有行程使用：{rows}{more}。"
            f"推進器不刪；請通知擁有角色刪除或移到 /home/ubuntu/Workspace/ommd-sandbox/<角色>/（驗證用執行檔放磁碟，不放 /tmp）。")


def pump(ctx, now, tmp=None, refs_fn=proc_refs, reg_fn=OA.live_paths):
    """pr_gc.py 每小時區塊呼叫（--apply）。→ [(key, 冷卻秒, pane, 訊息)] 給 pump.sh push。"""
    tmp = tmp_root(tmp)
    res = run(tmp, now, True, refs_fn, emit=lambda _m: None, reg_fn=reg_fn)
    ctx.log("gc", f"TMP {res['fail'] or summary(res)}" + (f" unknown={','.join(map(str, res['unknown']))}" if res["unknown"] else ""))
    return [("tmp-big", PUSH_COOLDOWN, COORD_PANE, big_message(tmp, res))] if res["big"] else []


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--tmp")
    ap.add_argument("--now", type=float)
    ap.add_argument("--apply", action="store_true")
    a = ap.parse_args(argv)
    tmp = tmp_root(a.tmp)
    res = run(tmp, a.now or time.time(), a.apply)
    if res["fail"]:
        print(f"TMP-GC FAIL {res['fail']}")
        return 1
    print(f"TMP-GC {'DONE' if a.apply else 'DRY'} {summary(res)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

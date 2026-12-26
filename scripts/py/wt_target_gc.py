#!/usr/bin/env -S python3 -I
"""推進器規則 16 (c) 的 target-only 回收：閒置、沒人在用的任務 worktree 只刪 `<WT>/<名稱>/oh-my-moda/target`（建置產物）。
由 scripts/py/disk_gc.py 在 wt-cleanup.sh --apply 之前呼叫（釋出量遠大於 wt-cleanup）；coordinator 也可手動乾跑。

順序（PR-796 第三輪裁決，2026-12-24）：normal 模式下 D-187 的 covers（讀不到 cwd／exe 的同使用者行程有證據落在 worktree 內，或無證據的 ommd）
先於孤兒例外，fail closed。磁碟壓力（pressure）下，孤兒 ommd（ppid=1、無 pane）不再擋 target 回收（對應 GC-backport-target 的永久擋住問題）：
刪除只移除建置產物，行程仍可由已開啟的 inode 執行；非孤兒的 ommd 照舊 fail closed。

起因（2026-12-20 ~09:10）：根檔案系統 100%，221 個 worktree 中 94 個有 target/（每個 1.6～6.4G）。wt-cleanup.sh 只對
MERGED（乾淨、能證明分支自己的 commit 已進 main → 整個 worktree 移除）與 STALE（未合入、乾淨 → 刪 target/）動手；
分支已合入／PR 已關閉但仍有未提交改動、未結交接單等被判 ACTIVE／KEEP 的 worktree，target/ 永遠留著（coordinator 手動刪 45 個、釋出 155G）。
2026-12-20 14:xx：一天約 10 輪出版＋4 個以上 swe 並行建置，每輪 target 增加約 30～40G；原規則（必須已合入／PR 已關閉＋閒置 24 小時）
自動清理釋出約 0，磁碟又到 95%；coordinator 手動刪 26 個（無 pane／行程 cwd、target mtime ≥ 2 小時）釋出 184G（95%→85%）。
target/ 是可重建的建置產物：未合入、OPEN PR 的 worktree 被刪 target 的代價只是 swe 回來時重新編譯。

兩種模式（每次執行開始時以 shutil.disk_usage(<WT>) 判定一次，整輪沿用；輸出第一行 `MODE <pressure|normal> 磁碟 <pct>%…`）：
  pressure  磁碟用量 ≥ DISK_CLEAN_PCT（預設 85，同 disk_gc.py）：不要求已合入／PR 已關閉、不看 OPEN PR，也不查 gh。
  normal    低於門檻：沿用「分支已合入 main 或 PR 已 MERGED／CLOSED、無 OPEN PR」條件。
判定（每個 worktree 一個；只列有 target/ 的）：
  不處理  不是 WT 的直接子目錄、名稱不符 ^[A-Za-z0-9._-]+$、未登記或 prunable、
          受保護（develop、release-v*／hotfix-v*、batch-*、*-backport-v*、*-swe-ommd、release/*・hotfix/* 分支）
  已出版的 backport（2026-12-23 GC-backport-target：磁碟 95%，rel-triage 手動清 4 個 backport target 釋出 97.7 GiB，其中 3 個
          屬已出版的 v0.8.0／v0.9.0）：`<名稱>-backport-vX.Y.Z` 且主 repo 有正式版 tag `vX.Y.Z`（`git show-ref --verify
          refs/tags/vX.Y.Z` exit 0）→ 不再受名稱保護，改走下列一般規則（pane／行程、閒置門檻、路徑檢查照舊；normal 模式以
          「正式版 vX.Y.Z 已出」取代合入條件，OPEN PR 仍 KEEP）。只有 rc tag、版號不是 X.Y.Z、tag 查詢失敗 → 維持保護（不列）。
  KEEP    herdr pane 的 cwd／foreground_cwd 或任何行程的 cwd 在其中（孤兒 ommd 例外，見下）；target 閒置 < 閒置門檻小時；
          target 路徑不合格（符號連結、realpath 不符）；
          normal 模式另加：分支有 OPEN PR；未完成（分支不是 main 的祖先、也沒有 MERGED／CLOSED 的 PR）
  TARGET  其餘 → --apply 刪 oh-my-moda/target
孤兒 ommd（2026-12-23，約 70 個驗收測試以 `script -qec` 起的 `ommd --interactive` 遺留數小時～數天，讓約 30 個 worktree
  的 target/ 永遠 KEEP）：行程的 exe（去掉「 (deleted)」）＝<該 worktree>/oh-my-moda/target/<一層>/ommd、ppid＝1、且沒有 herdr pane
  的 cwd 在該 worktree 內 → 不算「使用中」。只改分類、不殺行程（Linux 保留執行中執行檔的 inode）；被忽略的 pid 寫在該列理由
  （`忽略孤兒 ommd pid …`）供人工稽核。其餘行程（ppid≠1、exe 不是該 worktree 自己的 ommd）照舊算使用中。
  行程來源 /proc（測試以 WT_TARGET_GC_PROC 指向假 /proc：<pid>/cwd、<pid>/exe 符號連結＋<pid>/stat）。
閒置門檻：TARGET_IDLE_H（預設 2）小時；磁碟 ≥ DISK_ALERT_PCT（預設 95，同 disk_gc.py 上報門檻）改用 TARGET_ALERT_IDLE_H
  （預設 0.75）小時。disk_gc.py 呼叫本檔時不另傳參數，門檻由本檔依同一輪的磁碟用量決定。
「閒置」＝now − target_mtime：target/ 本身、其直接子項（debug/、release/、.rustc_info.json…）與再下一層（debug/deps、
  debug/.fingerprint、debug/incremental、debug/<執行檔>…）的 lstat mtime 取最大，不跟隨符號連結，每個 worktree 約數十次 stat。
  理由：cargo 每次編譯都會在 deps/、.fingerprint/、incremental/ 建立或 rename 檔案（更新該目錄 mtime），連結後的執行檔
  也會重新放進 debug/；只看 target/ 本身會漏（其 mtime 只在頂層增刪項目時變），整棵走訪則一個 target 數萬個檔太慢。
  不再看原始碼 mtime／HEAD commit：正在改碼的 agent 已由 pane／行程 cwd 保護，target 是否在用只看建置活動。
--apply：herdr 查詢失敗或行程 cwd 掃描失敗（/proc 讀不到任何其他行程）就拒絕；normal 模式 gh 失敗也拒絕。
  每個刪除前重新收集事實並重判本 worktree（模式沿用本輪），不再是 TARGET 就 SKIP。
輸出：`MODE …` 一行；每個 TARGET／有 target 的 KEEP 一行 `<TARGET|KEEP> <路徑> <分支> <理由>`；--apply 動作行 `DO rm -rf <target>`／
  `SKIP <路徑> <理由>`；最後一行 `WT-TARGET-GC DRY target=<n> keep=<n> mode=<m>`
  | `WT-TARGET-GC DONE|PARTIAL removed=<n> skipped=<n> freed=<GB>GB mode=<m>`（PARTIAL exit 1）| `WT-TARGET-GC FAIL <原因>`（exit 1）
用法：wt_target_gc.py --root <主 repo> [--wtd <worktree 上層目錄>] [--now <epoch>] [--apply]
"""
import argparse
import json
import os
import re
import shutil
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import proc_guard as PG  # noqa: E402
import wt_sweommd as S  # noqa: E402

PROTECT_NAME = re.compile(r"^(develop|release-v.*|hotfix-v.*|batch-.*|.*-backport-v.*|.*-swe-ommd)$")
BACKPORT_RE = re.compile(r"^.+-backport-v(\d+\.\d+\.\d+)$")
PROTECT_BRANCH = re.compile(r"^(release/.*|hotfix/.*|develop|main)$")
GB = 1024 ** 3


def env_num(k, d):
    try:
        return float(os.environ.get(k) or d)
    except ValueError:
        return float(d)


def idle_hours(pct=None):
    """閒置門檻（小時）：磁碟 ≥ DISK_ALERT_PCT → TARGET_ALERT_IDLE_H（預設 0.75），否則 TARGET_IDLE_H（預設 2）。"""
    if pct is not None and pct >= env_num("DISK_ALERT_PCT", 95):
        return env_num("TARGET_ALERT_IDLE_H", 0.75)
    return env_num("TARGET_IDLE_H", 2)


class Proc:
    def __init__(self, pid, cwd, exe, ppid):
        self.pid, self.cwd, self.exe, self.ppid = pid, cwd, exe, ppid


def procs(proc_root=None):
    """→ [Proc]（/proc 或 WT_TARGET_GC_PROC；略過自己與父行程；cwd 讀不到的略過，exe／stat 讀不到記空值）。"""
    base = Path(proc_root or os.environ.get("WT_TARGET_GC_PROC") or "/proc")
    skip, out = {str(os.getpid()), str(os.getppid())}, []
    for p in base.glob("[0-9]*"):
        if p.name in skip:
            continue
        try:
            cwd = os.readlink(p / "cwd").removesuffix(" (deleted)")
        except OSError:
            continue
        try:
            exe = os.readlink(p / "exe").removesuffix(" (deleted)")
        except OSError:
            exe = ""
        try:
            ppid = int((p / "stat").read_text().rsplit(")", 1)[1].split()[1])
        except (OSError, IndexError, ValueError):
            ppid = -1
        out.append(Proc(int(p.name), cwd, exe, ppid))
    return out


def orphan_ommd(path, pr):
    """孤兒 ommd：exe＝<path>/oh-my-moda/target/<一層>/ommd、ppid＝1（pane 條件由呼叫端先判）。"""
    e = Path(pr.exe) if pr.exe else None
    return pr.ppid == 1 and e is not None and e.name == "ommd" and e.parent.parent == path / "oh-my-moda" / "target"


def disk_pct(path):
    """→ 用量 %（同 df：used/(used+avail)）；查不到 → None。"""
    try:
        u = shutil.disk_usage(path)
    except OSError:
        return None
    base = u.used + u.free
    return 100.0 * u.used / base if base else 0.0


def mode_of(wtd):
    """→ (pressure, 閒置門檻小時, MODE 行)。"""
    pct, lim = disk_pct(wtd), env_num("DISK_CLEAN_PCT", 85)
    pressure, idle = pct is not None and pct >= lim, idle_hours(pct)
    shown = f"{pct:.1f}%" if pct is not None else "?"
    return pressure, idle, f"MODE {'pressure' if pressure else 'normal'} 磁碟 {shown}（DISK_CLEAN_PCT {lim:g}%）閒置門檻 {idle:g} 小時"


def pr_states(root):
    """→ ({分支: [state…]}, 錯誤)；gh pr list --state all。"""
    r = S.run(["gh", "pr", "list", "--state", "all", "--limit", "1000", "--json", "headRefName,state"], cwd=root)
    try:
        rows = json.loads(r.stdout) if r.returncode == 0 else None
    except ValueError:
        rows = None
    if not isinstance(rows, list):
        return {}, "gh pr list 失敗"
    out = {}
    for p in rows:
        if isinstance(p, dict):
            out.setdefault(p.get("headRefName") or "", []).append(p.get("state") or "")
    return out, ""


def gather(root, pressure):
    """→ (facts, prs, 致命錯誤, 警告)。致命＝herdr／行程掃描（兩模式都拒絕 --apply）＋normal 模式的 gh。"""
    facts = S.collect_facts(root)
    facts.procs = procs()
    facts.pcwds = {p.cwd for p in facts.procs}
    fatal = [x for x in facts.err.split("；") if x and (not pressure or not x.startswith("gh"))]
    if not facts.pcwds:
        fatal.append("行程 cwd 掃描失敗（/proc 讀不到其他行程）")
    prs, perr = ({}, "") if pressure else pr_states(root)
    if perr and perr not in fatal:
        fatal.append(perr)
    warn = [x for x in facts.err.split("；") if x and x not in fatal]
    return facts, prs, "；".join(fatal), "；".join(warn)


def safe_target(wtd, path):
    """嚴格的 <WTD>/<名稱>/oh-my-moda/target（真目錄、非符號連結、realpath 相同）→ Path；否則 None。"""
    name = path.name
    if path != wtd / name or path.is_symlink() or (path / "oh-my-moda").is_symlink():
        return None
    t = path / "oh-my-moda" / "target"
    if not t.is_dir() or t.is_symlink() or os.path.realpath(t) != str(wtd / name / "oh-my-moda" / "target"):
        return None
    return t


def target_mtime(target):
    """target/、直接子項、再下一層的 lstat mtime 最大值（不跟隨符號連結；理由見檔頭）。"""
    try:
        best = int(os.lstat(target).st_mtime)
        with os.scandir(target) as it:
            top = list(it)
    except OSError:
        return 0
    for e in top:
        try:
            best = max(best, int(e.stat(follow_symlinks=False).st_mtime))
            if not e.is_dir(follow_symlinks=False):
                continue
            with os.scandir(e.path) as it:
                for c in it:
                    best = max(best, int(c.stat(follow_symlinks=False).st_mtime))
        except OSError:
            continue
    return best


def released_backport(root, name):
    """`*-backport-vX.Y.Z` 且正式版 tag vX.Y.Z 存在 → "vX.Y.Z"；否則（含查詢失敗）→ ""，呼叫端維持保護。"""
    m = BACKPORT_RE.match(name)
    if not m:
        return ""
    tag = f"v{m.group(1)}"
    return tag if S.git(root, "show-ref", "--verify", "--quiet", f"refs/tags/{tag}").returncode == 0 else ""


def protected(root, name, branch):
    """→ (是否受保護, 已出版 backport 的 tag 或 "")。"""
    if PROTECT_BRANCH.match(branch or ""):
        return True, ""
    if not PROTECT_NAME.match(name):
        return False, ""
    tag = released_backport(root, name)
    return not tag, tag


def merged(root, path, branch):
    ref = f"refs/heads/{branch}" if branch else S.git(path, "rev-parse", "HEAD").stdout.strip()
    return bool(ref) and S.git(root, "merge-base", "--is-ancestor", ref, "main").returncode == 0


def finished(root, path, branch, facts, prs, tag=""):
    """normal 模式：→ (是否可刪, 理由)；tag＝已出版 backport 的正式版 tag（取代合入條件）。"""
    states = prs.get(branch, []) if branch else []
    if branch and (branch in facts.open_prs or "OPEN" in states):
        return False, "分支有 OPEN PR"
    if tag:
        return True, f"正式版 {tag} 已出（backport）"
    closed = sorted({s for s in states if s in ("MERGED", "CLOSED")})
    done = "已合入 main" if merged(root, path, branch) else ("PR 已 " + "／".join(closed) if closed else "")
    return (True, done) if done else (False, "未合入且沒有已關閉的 PR（工作可能未完成）")


def runs_from(target, unknown):
    """登記的執行檔為 <target>/<一層>/ommd。"""
    return any(Path(e).name == "ommd" and Path(e).parent.parent == target for e in unknown.evidence)


def busy_procs(path, facts):
    """→ (使用中的行程 cwd 數, 被忽略的孤兒 ommd pid)；pane cwd 在其中時由 judge 先 KEEP，不會走到這裡。"""
    ps = getattr(facts, "procs", None) or [Proc(0, c, "", 0) for c in facts.pcwds]   # 只有 cwd 時一律算使用中
    inside = [p for p in ps if S.under(path, {p.cwd})]
    orphans = sorted(p.pid for p in inside if orphan_ommd(path, p))
    return len(inside) - len(orphans), orphans


def judge(root, wtd, path, branch, facts, prs, now, pressure=False, idle=None):
    """→ (TARGET|KEEP, 理由, target) 或 None（不處理／沒有 target）。"""
    if not S.NAME_RE.match(path.name) or path.parent != wtd:
        return None
    if not (path / "oh-my-moda" / "target").exists() and not (path / "oh-my-moda" / "target").is_symlink():
        return None
    prot, tag = protected(root, path.name, branch)
    if prot:
        return None
    t = safe_target(wtd, path)
    if t is None:
        return "KEEP", "target 路徑不合格（符號連結或逃逸），不刪", None
    if S.under(path, facts.cwds):
        return "KEEP", "有 agent（herdr pane）的 cwd 在其中", t
    hit = PG.covering(facts.unk, path)
    # 磁碟壓力（PR-796 review／GC-backport-target）：孤兒 ommd（ppid=1、無 pane）只剩 target/ 的建置產物，不因讀不到 exe 永久擋住回收；
    # 刪除不毀原始碼，行程仍可由已開啟的 inode 執行。非孤兒或 normal 模式照舊 fail closed。
    # 有登記的孤兒，只有執行檔是這個 worktree 自己編出的才忽略；在此工作的部署版背景 ommd（`--background`）照舊 KEEP。
    if hit and pressure and all(u.ommd and u.ppid == 1 and not u.pane and (not u.registered or runs_from(t, u)) for u in hit):
        hit = []
    if hit:
        return "KEEP", f"讀不到 cwd／exe 的同使用者行程 pid {','.join(str(u.pid) for u in hit)}（D-187，不確定就不刪）", t
    busy, orphans = busy_procs(path, facts)
    note = f"（忽略孤兒 ommd pid {','.join(map(str, orphans))}）" if orphans else ""
    if busy:
        return "KEEP", f"有行程的 cwd 在其中{note}", t
    idle = idle_hours() if idle is None else idle
    age = (now - target_mtime(t)) / 3600
    if age < idle:
        return "KEEP", f"target 最後修改 {age:.1f} 小時前（< {idle:g} 小時）{note}", t
    if pressure:
        note = (f"、正式版 {tag} 已出（backport）" if tag else "") + note
        return "TARGET", f"磁碟壓力（不看合入／PR）、target 閒置 {age:.0f} 小時、沒人在用 → 只刪 oh-my-moda/target{note}", t
    ok, why = finished(root, path, branch, facts, prs, tag)
    if not ok:
        return "KEEP", why + note, t
    return "TARGET", f"{why}、target 閒置 {age:.0f} 小時、沒人在用 → 只刪 oh-my-moda/target{note}", t


def plan(root, wtd, facts, prs, now, pressure=False, idle=None):
    res = []
    for w, b, prunable in S.worktrees(root):
        p = Path(w)
        if prunable or not p.is_dir():
            continue
        j = judge(root, wtd, p, b, facts, prs, now, pressure, idle)
        if j:
            res.append((p, b) + j)
    return res


def free_bytes(p):
    try:
        return shutil.disk_usage(p).free
    except OSError:
        return 0


def apply(root, wtd, rows, pressure, fixed_now, idle=None):
    """逐一刪除 TARGET；每個刪前重查並重判。→ (removed, skipped)。"""
    done = skipped = 0
    for p, b, cls, _, _ in rows:
        if cls != "TARGET":
            continue
        facts, prs, fatal, _ = gather(root, pressure)   # 刪除前重查（可能有人剛開工、開 PR）
        j = None if fatal else judge(root, wtd, p, b, facts, prs, time.time() if fixed_now is None else fixed_now, pressure, idle)
        if not j or j[0] != "TARGET":
            skipped += 1
            print(f"SKIP {p} 執行前重查：{j[1] if j else (fatal or '已無 target')}")
            continue
        try:
            shutil.rmtree(j[2])
            done += 1
            print(f"DO rm -rf {j[2]}")
        except OSError as e:
            skipped += 1
            print(f"SKIP {p} rm 失敗：{e.__class__.__name__}")
    return done, skipped


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--wtd")
    ap.add_argument("--now", type=float)
    ap.add_argument("--apply", action="store_true")
    a = ap.parse_args(argv)
    root = Path(a.root)
    wtd = Path(a.wtd or os.environ.get("WT_CLEANUP_DIR") or f"{root}-wt")
    if not wtd.is_dir():
        print(f"WT-TARGET-GC FAIL {wtd} 不存在")
        return 1
    wtd = Path(os.path.realpath(wtd))
    now = a.now or time.time()
    pressure, idle, mline = mode_of(wtd)
    mode = "pressure" if pressure else "normal"
    print(mline)
    facts, prs, fatal, warn = gather(root, pressure)
    for u in facts.unk:
        print(u.line(), file=sys.stderr)
    if fatal or warn:
        print(f"WARN {'；'.join(x for x in (fatal, warn) if x)}（相關 KEEP 條件無法確認）")
    rows = plan(root, wtd, facts, prs, now, pressure, idle)
    for p, b, cls, why, _ in rows:
        print(f"{cls} {p} {b or '-'} {why}")
    if not a.apply:
        print(f"WT-TARGET-GC DRY target={sum(r[2] == 'TARGET' for r in rows)} keep={sum(r[2] == 'KEEP' for r in rows)} mode={mode}")
        return 0
    if fatal:
        print(f"WT-TARGET-GC FAIL {fatal}，拒絕 --apply")
        return 1
    before = free_bytes(wtd)
    done, skipped = apply(root, wtd, rows, pressure, a.now, idle)
    freed = max(0, free_bytes(wtd) - before)
    print(f"WT-TARGET-GC {'PARTIAL' if skipped else 'DONE'} removed={done} skipped={skipped} freed={freed / GB:.1f}GB mode={mode}")
    return 1 if skipped else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

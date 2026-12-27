#!/usr/bin/env -S python3 -I
"""讀不到 cwd／exe 的同使用者行程（D-187）→ 清理腳本的「不確定就不刪」判準。

起因：ommd 行程（D-187）讓同一使用者讀 /proc/<pid>/{cwd,exe,fd/*,environ} 也被拒絕；stat、status、cmdline 仍可讀。
清理腳本若把讀不到的連結當成「沒人在用」，會刪掉執行中 ommd 所在的目錄。

判準（probe）：同 uid（status 的 Uid）、stat 可讀、cmdline 非空（排除核心執行緒／殭屍），且 cwd 或 exe 任一讀不到 → Unknown。
  Unknown.evidence＝可以推出它「可能在用」的路徑（已讀到的 cwd／exe，加上以下來源）：
    · cmdline 的絕對路徑參數（含 `--opt=/path`）
    · ommd 自己的登記（ommd_active.py：啟動時的 cwd、exe 與進入過的 worktree，pid_start 須相符）
    · environ 的 PWD、OLDPWD、TMPDIR（絕對路徑值；讀得到時）
    · herdr pane_cwds（呼叫端給的 {pane_id: [cwd…]}，依 environ 的 HERDR_PANE_ID 對應；沒有就不加）
  不採用祖先行程的 cwd：父行程可能是 herdr 伺服器或已 cd 過的殼層，證據不可靠。
  ommd 沒有登記、environ 也讀不到（登記寫入失敗、另一個 HOME）→ 位置不明，丟棄其他證據、涵蓋所有路徑。
    例外：argv0 在 `target/<profile>/` 之下的開發版（cargo test 以隔離的 HOME 啟動，幾乎隨時都有）只用 argv 證據，
    否則清理永久停擺；它的 cwd 是測試自己的暫存目錄，由各腳本的閒置門檻保護。
  登記讀不到或格式錯誤 → probe 對該 ommd、unknowns 對整體都涵蓋所有路徑，並以 UNKNOWN 行印出原因。
  殘餘風險（PR-796 review 裁決，2026-12-24）：environ 與 argv 是行程啟動時的快照，行程之後 chdir 不會更新。
    若快照的 PWD 不指向它實際所在的 worktree，covers() 可能漏掉該 worktree。不改成「ommd 證據未排除即涵蓋全部」：
    swe-ommd 常駐，那會讓所有 worktree 永久 KEEP。接受此風險並由 lifecycle.md §7 記錄；swe-ommd 的 worktree 另由
    herdr pane cwd 保護（wt_sweommd 傳入）。
覆蓋（covers）：候選路徑 P 被 Unknown 涵蓋 ⇔ 有證據 e 使 e＝P 或 e 在 P 之下（與既有 in_use 規則一致；
  證據在 P 之上（例如 $HOME）不涵蓋 P，否則整個家目錄下的 worktree 會永遠被鎖）。
  沒有任何證據 → 無法定位：comm／argv0 為 ommd 者涵蓋所有路徑（不確定就不刪）；其他行程（systemd、sshd-session、
  polkit 等核心守護程序本來就是 non-dumpable，同使用者也讀不到）不涵蓋任何路徑，否則清理永久停擺（2026-12-24 實測：
  本機 8 個無證據的同使用者行程）。兩者都會以 UNKNOWN 行印出 pid，不靜默略過。

用法：proc_guard.py list [--proc DIR]    → 每個 Unknown 一行 `UNKNOWN pid=<n> comm=<c> 證據=<…>`（僅供印出稽核）
      proc_guard.py covers [--proc DIR] < 路徑清單（每行一個）→ 被涵蓋者印 `<路徑>\t<pid,…>`，exit 0；失敗 exit 2
                                          （wt-cleanup.sh 一次呼叫判定全部候選；每個候選各起一次行程太慢，實測 0.26 秒／次）
測試用假 /proc：--proc 或環境變數 PROC_GUARD_PROC。
"""
import argparse
import os
import re
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import ommd_active as OA  # noqa: E402

DEV_BUILD = re.compile(rb"/target/(?:[^/]+/){1,2}ommd\Z")   # 開發版執行檔（可含 --target 的三元組）
ENV_KEYS = ("PWD", "OLDPWD", "TMPDIR")


def _read(p):
    try:
        return Path(p).read_bytes()
    except OSError:
        return None


def _link(p):
    try:
        return os.readlink(p).removesuffix(" (deleted)")
    except OSError:
        return None


def _uid(status):
    for ln in status.decode("utf-8", "replace").splitlines():
        if ln.startswith("Uid:"):
            f = ln.split()
            return int(f[1]) if len(f) > 1 and f[1].isdigit() else None
    return None


def _norm(p):
    return os.path.realpath(str(p)).rstrip("/") or "/"


class Unknown:
    def __init__(self, pid, comm, pane, evidence, ommd=False, ppid=None, why="", registered=False, argv0=""):
        self.pid, self.comm, self.pane, self.evidence, self.ommd = pid, comm, pane, tuple(evidence), ommd
        self.registered = registered   # 證據含 ommd 自己的登記，位置確定
        self.argv0 = argv0   # cmdline 第一欄全文；呼叫端辨識回歸固定執行檔用（sandbox_gc.py）
        self.why = why     # 涵蓋全部的原因（登記讀取失敗等），印在 UNKNOWN 行
        self.ppid = ppid   # /proc/<pid>/stat 第 4 欄；孤兒判定（ppid＝1）用

    def covers(self, path):
        if not self.evidence:
            return self.ommd   # 無法定位：ommd 行程涵蓋所有路徑；其他行程不涵蓋（見檔頭）
        p = _norm(path)
        for e in self.evidence:
            e = _norm(e)
            if e == p or e.startswith(p + "/"):
                return True
        return False

    def line(self):
        ev = ";".join(self.evidence) or ("（無，無法定位；ommd 涵蓋全部）" if self.ommd else "（無，無法定位；不涵蓋）")
        return f"UNKNOWN pid={self.pid} comm={self.comm} 證據={ev}" + (f" 原因={self.why}" if self.why else "")


def probe(d, uid=None, pane_cwds=None):
    """d＝<proc>/<pid>（str 或 Path）→ Unknown；不是同使用者的未知行程／已結束／讀不到 status → None。"""
    d = str(d)
    uid = os.getuid() if uid is None else uid
    status = _read(f"{d}/status")
    if status is None or _read(f"{d}/stat") is None or _uid(status) != uid:
        return None
    cwd, exe = _link(f"{d}/cwd"), _link(f"{d}/exe")
    if cwd is not None and exe is not None:
        return None
    cmd = _read(f"{d}/cmdline")
    if not cmd:
        return None   # 核心執行緒或殭屍
    try:
        pid = int(os.path.basename(d))
    except ValueError:
        return None
    comm = (_read(f"{d}/comm") or b"?").decode("utf-8", "replace").strip() or "?"
    ev = [cwd, exe]
    for a in cmd.decode("utf-8", "replace").split("\0"):
        ev += [a, a.split("=", 1)[-1]]
    environ, env = _read(f"{d}/environ"), {}
    for kv in (environ or b"").decode("utf-8", "replace").split("\0"):
        k, sep, v = kv.partition("=")
        if sep:
            env[k] = v
    ev += [env[k] for k in ENV_KEYS if env.get(k)]
    pane = env.get("HERDR_PANE_ID", "")
    if pane and pane_cwds:
        ev += list(pane_cwds.get(pane, ()))
    ev = sorted({x for x in ev if x and x.startswith("/")})
    argv0 = os.path.basename(cmd.split(b"\0", 1)[0].decode("utf-8", "replace"))
    st = (_read(f"{d}/stat") or b"").decode("utf-8", "replace")
    tail = st.rsplit(")", 1)[-1].split()
    ppid = int(tail[1]) if len(tail) > 1 and tail[1].isdigit() else None
    ommd, why, reg = comm == "ommd" or argv0 == "ommd", "", None
    if ommd:
        try:
            reg = OA.paths_of(pid, os.path.dirname(d))
        except OA.RegistryError as e:
            ev, why = [], str(e)
        else:
            if reg is not None:
                ev = sorted({*ev, *reg})
            elif environ is None and not DEV_BUILD.search(cmd.split(b"\0", 1)[0]):
                ev, why = [], "沒有登記"
    return Unknown(pid, comm, pane, ev, ommd=ommd, ppid=ppid, why=why, registered=reg is not None,
                   argv0=cmd.split(b"\0", 1)[0].decode("utf-8", "replace"))


def unknowns(proc="/proc", uid=None, skip=(), pane_cwds=None):
    """→ [Unknown]（依 pid 排序）。proc 不可列舉 → 一筆「涵蓋全部」的哨兵（fail closed：不能確定就不刪；PR-796 review）。"""
    try:
        names = sorted((n for n in os.listdir(proc) if n.isdigit() and n not in skip), key=int)
    except OSError:
        return [Unknown(0, "/proc 列舉失敗", "", [], ommd=True)]   # 無證據＋ommd → covers() 對所有路徑為真
    out = []
    try:
        OA.entries(proc=proc)
    except OA.RegistryError as e:
        out.append(Unknown(0, "ommd 登記", "", [], ommd=True, why=str(e)))
    for n in names:
        u = probe(Path(proc) / n, uid, pane_cwds)
        if u is not None:
            out.append(u)
    return out


def covering(unks, path):
    return [u for u in unks if u.covers(path)]


def _proc(arg):
    return arg or os.environ.get("PROC_GUARD_PROC") or "/proc"


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd", choices=("list", "covers"))
    ap.add_argument("--proc")
    a = ap.parse_args(argv)
    try:
        unk = unknowns(_proc(a.proc))
        if a.cmd == "list":
            for u in unk:
                print(u.line())
            return 0
        for path in (x.strip() for x in sys.stdin if x.strip()):
            hit = covering(unk, path)
            if hit:
                print(f"{path}\t{','.join(str(u.pid) for u in hit)}")
        return 0
    except Exception as e:   # 呼叫端視非零為「全部涵蓋」（不確定就不刪）
        print(f"ERR {e.__class__.__name__}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

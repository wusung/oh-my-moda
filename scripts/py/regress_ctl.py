#!/usr/bin/env -S python3 -I
"""驗收回歸的排序、停止與暫緩（REGRESS-verdict-gate 第 4 點，2026-12-23）。

起因：推進器規則 6b 一律先回歸主執行檔，再跑較舊的線；但正式版要從最舊的線依序發。02:14 自動啟動的 v0.10.0-rc.2 回歸
在 02:26 rc.3 部署後已沒有用途，仍占住共用鎖（.regress.lock）；rel-triage 只能手動 SIGTERM，並 touch `.regress-try-<hash>`
借用「失敗後 1 小時不重試」的冷卻來暫緩。本工具取代這些手動操作。

狀態檔（docs/coordination/，.gitignore 已排除 `.*`）：
  .regress-running.json   regress-acceptance.sh 開始時以 `started` 寫入 {pid, hash, semver, stamp, time}
  .regress-hold-<X.Y.Z>   暫緩該線（內容：時間與理由）；`resume` 刪除

用法（R 預設為本檔所在 repo）：
  regress_ctl.py [--root R] order <deployed.json>…
    pump.sh 規則 6b 一行呼叫：印出要檢查的部署紀錄（一行一個），依 semver 由舊到新（最舊的待正式線優先）；
    讀不到 semver 的（主執行檔手動部署）排最後；暫緩中的線不印；不存在的檔略過。
  regress_ctl.py [--root R] started <pid> <hash> <deployed.json>
    regress-acceptance.sh 一行呼叫（取得鎖、固定執行檔之後），記錄本輪；無輸出。
  regress_ctl.py [--root R] supersede <deployed.json>…
    pump.sh 規則 6b 每輪一行呼叫：正在跑的回歸（.regress-running.json 的 pid 仍是 regress-acceptance.sh）若同線已有
    更新的 rc 部署在任一部署紀錄 → 對其行程群組送 SIGTERM（不刪鎖檔；收尾見下方「停止的過程」），
    patrol.log 記 `[regress] 停止 <semver>（<hash>）：已被 <新 semver> 取代`，印 `REGRESS-CTL STOP …`；否則無輸出。
  regress_ctl.py [--root R] stop <線> [--hold [理由]]
    停止該線正在跑的回歸（同上送 SIGTERM）；--hold 同時暫緩該線（否則推進器會在冷卻後重跑同一個 hash）。
  regress_ctl.py [--root R] hold <線> [理由]   ／   resume <線>
    暫緩／恢復該線的自動回歸（order 不印該線）。<線>：`0.10.0`、`v0.10.0` 或 `v0.10.0-rc.3`（取 X.Y.Z）。
  regress_ctl.py [--root R] status
    印 `RUNNING <semver> <hash> pid=<pid> since=<時間>`（或 `RUNNING -`）與每個 `HOLD <線> <內容>`。
停止的過程（PR-670 review）：SIGTERM 只送到 regress-acceptance.sh 的行程群組（主腳本與 regress_home_guard.py）；驗收腳本在
  `timeout` 自成的行程群組裡，群組訊號送不到。由 guard 攔 SIGTERM 轉送給 timeout 群組、等它結束（逾時 SIGKILL），照常比對／還原
  HOME 設定並清掉暫存目錄；主腳本攔 SIGTERM，等 guard 回來後不做失敗歸因（不以基準執行檔重跑）、不開下一支、不寫報告（HOME-GUARD 命中照常寫），印 `REGRESS SKIP <hash> 已停止（SIGTERM）`，
  經 EXIT 清理（固定執行檔副本）結束，鎖隨行程釋放。本工具送完訊號即返回，不等待。
輸出（stop／hold／resume）：`REGRESS-CTL OK <動作> <線> …`（exit 0）｜`REGRESS-CTL NONE <線> 沒有正在跑的回歸`（exit 0）｜
  `REGRESS-CTL FAIL <原因>`（exit 1）。
"""
import argparse
import json
import os
import re
import signal
import sys
import time
from pathlib import Path

RE_SEMVER = re.compile(r"v?(\d+)\.(\d+)\.(\d+)(?:-rc\.(\d+))?")
RUNNING = ".regress-running.json"
HOLD = ".regress-hold-"


def coord(root):
    return Path(root) / "docs" / "coordination"


def parse_semver(s):
    m = RE_SEMVER.fullmatch((s or "").strip())
    if not m:
        return None
    return tuple(int(x) for x in m.group(1, 2, 3)), (int(m.group(4)) if m.group(4) is not None else None)


def line_of(s):
    p = parse_semver(s)
    return ".".join(map(str, p[0])) if p else None


def stamp_semver(path):
    try:
        return str(json.loads(Path(path).read_text(encoding="utf-8")).get("semver") or "")
    except (OSError, ValueError, AttributeError):
        return ""


def held(root, line):
    return (coord(root) / f"{HOLD}{line}").is_file()


def log(root, msg):
    try:
        with open(coord(root) / "patrol.log", "a", encoding="utf-8") as f:
            f.write(f"{time.strftime('%F %T')} [regress] {msg}\n")
    except OSError:
        pass


def order(root, stamps):
    rows = []
    for i, st in enumerate(stamps):
        if not Path(st).is_file():
            continue
        sv = stamp_semver(st)
        p = parse_semver(sv)
        if p and held(root, line_of(sv)):
            continue
        key = (0, p[0], p[1] if p[1] is not None else 1 << 30) if p else (1, (0, 0, 0), 0)
        rows.append((key, i, st))
    return [st for _, _, st in sorted(rows)]


def proc_ok(pid):
    """pid 仍是 regress-acceptance.sh 的頂層行程（行程群組 leader 或 cmdline 相符）→ True。"""
    try:
        cmd = Path(f"/proc/{pid}/cmdline").read_bytes().split(b"\0")
    except OSError:
        return False
    return any(c.endswith(b"regress-acceptance.sh") for c in cmd)


def running(root):
    try:
        st = json.loads((coord(root) / RUNNING).read_text(encoding="utf-8"))
        pid = int(st["pid"])
    except (OSError, ValueError, KeyError, TypeError):
        return None
    return st if pid > 1 and proc_ok(pid) else None


def terminate(pid):
    """SIGTERM：pid 是行程群組 leader（pump 以 setsid 啟動）→ 送整個群組，否則只送 pid。群組＝主腳本＋regress_home_guard.py；
    正在跑的驗收腳本（timeout 自成群組）由 guard 轉送、等結束並完成比對／還原後，主腳本才結束（見檔頭「停止的過程」）。"""
    try:
        if os.getpgid(pid) == pid:
            os.killpg(pid, signal.SIGTERM)
        else:
            os.kill(pid, signal.SIGTERM)
        return True
    except OSError:
        return False


def newer_deployed(sv, stamps):
    """同線、rc 號更大的已部署 semver；沒有回 None。"""
    p = parse_semver(sv)
    if not p or p[1] is None:
        return None
    best = None
    for st in stamps:
        q = parse_semver(stamp_semver(st))
        if q and q[0] == p[0] and q[1] is not None and q[1] > p[1] and (best is None or q[1] > best[1]):
            best = q
    return f"{'.'.join(map(str, best[0]))}-rc.{best[1]}" if best else None


def supersede(root, stamps):
    st = running(root)
    if not st:
        return 0
    nv = newer_deployed(st.get("semver", ""), [s for s in stamps if Path(s).is_file()])
    if nv and terminate(int(st["pid"])):
        msg = f"停止 {st.get('semver')}（{st.get('hash')}）：已被 {nv} 取代"
        log(root, msg)
        print(f"REGRESS-CTL STOP {st.get('semver')} {st.get('hash')} 已被 {nv} 取代")
    return 0


def norm_line(s):
    ln = line_of(s)
    if not ln:
        print(f"REGRESS-CTL FAIL 線格式不符：{s}（例 0.10.0）")
    return ln


def do_hold(root, ln, reason):
    coord(root).mkdir(parents=True, exist_ok=True)
    (coord(root) / f"{HOLD}{ln}").write_text(f"{time.strftime('%F %T')} {reason or '-'}\n", encoding="utf-8")
    log(root, f"暫緩 v{ln} 的自動回歸（{reason or '-'}）")


def main(argv=None):
    ap = argparse.ArgumentParser(prog="regress_ctl.py")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parents[2]))
    sub = ap.add_subparsers(dest="cmd", required=True)
    for name in ("order", "supersede"):
        sub.add_parser(name).add_argument("stamps", nargs="*")
    s = sub.add_parser("started")
    s.add_argument("pid", type=int)
    s.add_argument("hash")
    s.add_argument("stamp")
    p = sub.add_parser("stop")
    p.add_argument("line")
    p.add_argument("--hold", nargs="?", const="-", default=None)
    h = sub.add_parser("hold")
    h.add_argument("line")
    h.add_argument("reason", nargs="*")
    sub.add_parser("resume").add_argument("line")
    sub.add_parser("status")
    a = ap.parse_args(argv)
    root = a.root
    if a.cmd == "order":
        for st in order(root, a.stamps):
            print(st)
        return 0
    if a.cmd == "supersede":
        return supersede(root, a.stamps)
    if a.cmd == "started":
        rec = {"pid": a.pid, "hash": a.hash, "semver": stamp_semver(a.stamp), "stamp": a.stamp, "time": time.strftime("%F %T")}
        try:
            coord(root).mkdir(parents=True, exist_ok=True)
            (coord(root) / RUNNING).write_text(json.dumps(rec, ensure_ascii=False), encoding="utf-8")
        except OSError:
            pass
        return 0
    if a.cmd == "status":
        st = running(root)
        print(f"RUNNING {st.get('semver') or '-'} {st.get('hash')} pid={st.get('pid')} since={st.get('time')}" if st else "RUNNING -")
        for f in sorted(coord(root).glob(f"{HOLD}*")):
            print(f"HOLD {f.name[len(HOLD):]} {f.read_text(encoding='utf-8', errors='replace').strip()}")
        return 0
    ln = norm_line(a.line)
    if not ln:
        return 1
    if a.cmd == "hold":
        do_hold(root, ln, " ".join(a.reason))
        print(f"REGRESS-CTL OK hold {ln}")
        return 0
    if a.cmd == "resume":
        f = coord(root) / f"{HOLD}{ln}"
        if f.is_file():
            f.unlink()
            log(root, f"恢復 v{ln} 的自動回歸")
        print(f"REGRESS-CTL OK resume {ln}")
        return 0
    # stop
    if a.hold is not None:
        do_hold(root, ln, a.hold)
    st = running(root)
    if not st or line_of(st.get("semver", "")) != ln:
        print(f"REGRESS-CTL NONE {ln} 沒有正在跑的回歸{'（已暫緩）' if a.hold is not None else ''}")
        return 0
    if not terminate(int(st["pid"])):
        print(f"REGRESS-CTL FAIL 送 SIGTERM 給 {st['pid']} 失敗")
        return 1
    log(root, f"停止 {st.get('semver')}（{st.get('hash')}）：手動 stop{'＋暫緩' if a.hold is not None else ''}")
    print(f"REGRESS-CTL OK stop {ln} {st.get('semver')} {st.get('hash')} pid={st['pid']}{' hold' if a.hold is not None else ''}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

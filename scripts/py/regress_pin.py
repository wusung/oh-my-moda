#!/usr/bin/env -S python3 -I
"""驗收回歸：開始時固定受測執行檔（REGRESS-ecabb7cb9，2026-12-20）。

起因：regress-acceptance.sh 以名稱／部署路徑呼叫 ommd。ecabb7cb9（v0.8.0-rc.13）的回歸 17:35 起跑約 1 小時，18:23 部署把
`~/.cargo/bin/ommd` 換成 v0.9.0-rc.1（rc.13 移到並行槽），後半段腳本測到別版，報告無效。

用法：
  regress_pin.py pin [--stamp <deployed.json>] [--expect <semver>] [--into <目錄>] [--name <名稱>] <執行檔>
    <執行檔>：絕對路徑照用；相對名稱 → ~/.cargo/bin/<名稱>（存在且可執行）否則 PATH 查找。
    複製到私有暫存目錄（/var/tmp 下 mkdtemp `regress-pin-*`，0700；--into 時建在該目錄底下），副本名＝--name（預設來源檔名），0700。
    同目錄放 shim `<名稱>-moda`（exec 副本；moda 端點環境由 moda_env.py 設好），呼叫端把此目錄放 PATH 最前面，
      驗收腳本以名稱呼叫 `ommd`／`ommd-moda` 也拿到副本。
    驗證副本：`--version`（env -i PATH=/usr/bin:/bin HOME，逾時 10 秒）第 1 行以 ommd_version.py 解析出的版號＝預期版號
      （「oh-my-moda-cli <版號>」或「<版號> (oh my jet)」，完全相等；REBRAND-version-check 2026-12-22）
      （--expect；未給時取 --stamp 的 semver；兩者皆無 → 不比版號，但須有輸出）；--stamp 有 64 位 sha256 時副本 sha256 須相同。
    同目錄寫 `.pin.json`（來源、名稱、sha256、版本行）。順手清掉 2 天前、本使用者、含 .pin.json 的舊 regress-pin-* 目錄。
    成功：stdout 一行 `<目錄> <副本路徑> <版本行>`，exit 0；失敗：stdout `REGRESS-PIN FAIL <原因>`，exit 1（不留目錄）。
  regress_pin.py finish <目錄> <報告> [--log <patrol.log>]
    改寫報告首行 `# 驗收回歸 <hash>（<…>；…` 括號內第一段為 `<來源> <固定時版本行>（固定副本 sha256 <前 12 碼>）`。
    結束時再驗來源：sha256 或版本行與固定時不同（或來源不見）→ 首行後插入一行
      `**執行檔中途更換：** …；本輪全程使用開始時固定的副本。`，並在 --log 加 `<時間> [regress] 執行檔中途更換 …`。
    報告讀寫一律 errors="surrogateescape"：失敗明細含無效 UTF-8 位元組（被切斷的中文字元）時原樣保留（2026-12-23 rc.18 報告曾因此 FAIL）。
    無輸出，exit 0；目錄或報告讀不到 → stderr `REGRESS-PIN FAIL <原因>`，exit 1。
  regress_pin.py clean <目錄> [--sandbox <本輪沙盒>]
    先結束本輪殘留的行程：argv[0] 在 <目錄> 內者、`-S` 路徑在 <本輪沙盒> 內的 tmux 伺服器，與兩者的子孫行程
      （先 SIGTERM，2 秒後仍在者 SIGKILL）。驗收腳本常不關 tmux，每輪留下 9 個 ommd；它們的 /proc 讀不到 cwd，
      清理工具因此把全部 worktree 當成使用中、釋出 0（2026-12-27 磁碟 98%）。只看 cmdline，不需讀 cwd／exe。
    再刪目錄：只刪名稱為 regress-pin-* 且含 .pin.json 的目錄（regress-acceptance.sh 以 trap EXIT 呼叫）；其餘不動。exit 0。
"""
import argparse
import hashlib
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import ommd_version  # noqa: E402

PREFIX = "regress-pin-"
# 預設放磁碟：驗收腳本以 `bwrap --tmpfs /tmp` 重跑自身時，/tmp 底下的固定副本會消失（D-249、D-250，2026-12-31）
PARENT = Path("/var/tmp")
STATE = ".pin.json"
STALE_SEC = 2 * 86400
RE_NAME = re.compile(r"^[A-Za-z0-9._-]+$")
RE_HEAD = re.compile(r"^(# 驗收回歸 \S+（)[^；\n]*(；)")


def sha256(p):
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def version_line(exe):
    try:
        p = subprocess.run([str(exe), "--version"], capture_output=True, text=True, errors="replace", timeout=10,
                           env={"PATH": "/usr/bin:/bin", "HOME": os.environ.get("HOME", "/")}, check=False,
                           stdin=subprocess.DEVNULL)
    except (OSError, subprocess.TimeoutExpired):
        return ""
    return (p.stdout.strip().splitlines() or [""])[0].strip()


def resolve(src):
    if os.path.isabs(src):
        return Path(src)
    cand = Path.home() / ".cargo" / "bin" / src
    if cand.is_file() and os.access(cand, os.X_OK):
        return cand
    w = shutil.which(src)
    return Path(w) if w else cand


def read_stamp(path):
    if not path:
        return {}
    try:
        d = json.loads(Path(path).read_text())
    except (OSError, ValueError):
        return {}
    return d if isinstance(d, dict) else {}


def gc_stale(base):
    now = time.time()
    try:
        entries = list(Path(base).iterdir())
    except OSError:
        return
    for d in entries:
        try:
            st = d.lstat()
            if (d.name.startswith(PREFIX) and d.is_dir() and not d.is_symlink() and st.st_uid == os.getuid()
                    and (d / STATE).is_file() and now - st.st_mtime > STALE_SEC):
                shutil.rmtree(d, ignore_errors=True)
        except OSError:
            continue


def pin(a):
    src = resolve(a.exe)
    name = a.name or src.name
    if not RE_NAME.match(name):
        return f"副本名稱不合法：{name}"
    if not (src.is_file() and os.access(src, os.X_OK)):
        return f"找不到可執行的 {src}"
    stamp = read_stamp(a.stamp)
    expect = a.expect or str(stamp.get("semver") or "")
    want_sha = str(stamp.get("sha256") or "")
    if a.into:
        parent = Path(a.into)
    else:
        parent = PARENT
        gc_stale(parent)
    d = Path(tempfile.mkdtemp(prefix=PREFIX, dir=parent))
    try:
        os.chmod(d, 0o700)
        exe = d / name
        shutil.copyfile(src, exe)
        os.chmod(exe, 0o700)
        got = sha256(exe)
        if re.fullmatch(r"[0-9a-f]{64}", want_sha) and got != want_sha:
            raise ValueError(f"{src} sha256 {got[:12]} 與部署紀錄 {want_sha[:12]} 不符（已被換掉）")
        ver = version_line(exe)
        if not ver:
            raise ValueError(f"{src} --version 沒有輸出")
        if expect and not ommd_version.matches(ver, expect):
            raise ValueError(f"{src} 版本 {ver} 與預期 {expect} 不符")
        if not name.endswith("-moda"):
            shim = d / f"{name}-moda"
            shim.write_text(f'#!/bin/sh\nexec "{exe}" "$@"\n')
            os.chmod(shim, 0o700)
        (d / STATE).write_text(json.dumps({"src": str(src), "name": name, "sha256": got, "version": ver},
                                          ensure_ascii=False))
    except (OSError, ValueError) as e:
        shutil.rmtree(d, ignore_errors=True)
        return str(e)
    print(f"{d} {exe} {ver}")
    return None


def finish(a):
    try:
        st = json.loads((Path(a.dir) / STATE).read_text())
        rep = Path(a.report)
        lines = rep.read_text(encoding="utf-8", errors="surrogateescape").split("\n")   # 失敗明細可能含被切斷的多位元組字元（REGRESS-verdict-gate 第 3 點）
    except (OSError, ValueError) as e:
        print(f"REGRESS-PIN FAIL {e}", file=sys.stderr)
        return 1
    src = Path(st["src"])
    pinned = f"{src} {st['version']}（固定副本 sha256 {st['sha256'][:12]}）"
    if lines and RE_HEAD.match(lines[0]):
        lines[0] = RE_HEAD.sub(lambda m: m.group(1) + pinned + m.group(2), lines[0], count=1)
    else:
        lines.insert(0, f"執行檔：{pinned}")
    if src.is_file():
        now_sha, now_ver = sha256(src), version_line(src) or "?"
    else:
        now_sha, now_ver = "", "（不存在）"
    if now_sha != st["sha256"] or now_ver != st["version"]:
        note = (f"開始時 {src} 為 {st['version']}（sha256 {st['sha256'][:12]}），結束時為 {now_ver}"
                f"{f'（sha256 {now_sha[:12]}）' if now_sha else ''}")
        lines.insert(1, f"**執行檔中途更換：** {note}；本輪全程使用開始時固定的副本。")
        if a.log:
            try:
                with open(a.log, "a") as f:
                    f.write(f"{time.strftime('%F %T')} [regress] 執行檔中途更換：{note}（報告 {rep.name}）\n")
            except OSError:
                pass
    rep.write_text("\n".join(lines), encoding="utf-8", errors="surrogateescape")   # 原始位元組照寫回
    return 0


def processes():
    """本使用者的行程：{pid: (ppid, argv)}；殭屍與核心執行緒的 argv 為空，不列。"""
    out = {}
    for p in Path("/proc").iterdir():
        try:
            if not p.name.isdigit() or p.stat().st_uid not in (os.getuid(), 0):   # 不可傾印的 ommd 其 /proc/<pid> 屬 root
                continue
            argv = [x.decode(errors="surrogateescape") for x in (p / "cmdline").read_bytes().split(b"\0")[:-1]]
            ppid = int((p / "stat").read_text(errors="replace").rsplit(")", 1)[1].split()[1])
        except (OSError, ValueError, IndexError):
            continue
        if argv:
            out[int(p.name)] = (ppid, argv)
    return out


def leftovers(procs, pin, sandbox):
    """本輪留下的行程：固定副本、沙盒內的 tmux 伺服器，與它們的子孫；不含自己與自己的上層行程。"""
    def mine(argv):
        if argv[0].startswith(f"{pin}/"):
            return True
        sock = argv[argv.index("-S") + 1] if "-S" in argv[:-1] else ""
        return bool(sandbox) and os.path.basename(argv[0]).startswith("tmux") and sock.startswith(f"{sandbox}/")

    hit = {p for p, (_, argv) in procs.items() if mine(argv)}
    while True:
        more = {p for p, (pp, _) in procs.items() if pp in hit and p not in hit}
        if not more:
            break
        hit |= more
    me = os.getpid()
    while me in procs:
        hit.discard(me)
        me = procs[me][0]
    return hit


def reap(pin, sandbox):
    first = leftovers(processes(), pin, sandbox)
    for sig in (signal.SIGTERM, signal.SIGKILL):
        for pid in first:
            try:
                os.kill(pid, sig)
            except OSError:
                pass
        end = time.time() + 2
        while first and time.time() < end:
            alive = processes()
            first = {p for p in first if p in alive} | leftovers(alive, pin, sandbox)
            time.sleep(0.1)
        if not first:
            return


def clean(a):
    d = Path(a.dir)
    if d.name.startswith(PREFIX) and d.is_dir() and not d.is_symlink() and (d / STATE).is_file():
        sb = os.path.abspath(a.sandbox) if a.sandbox else ""
        reap(os.path.abspath(d), sb if sb.count("/") >= 3 else "")
        shutil.rmtree(d, ignore_errors=True)
    return 0


def main(argv=None):
    ap = argparse.ArgumentParser(prog="regress_pin.py")
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("pin")
    p.add_argument("--stamp", default="")
    p.add_argument("--expect", default="")
    p.add_argument("--into", default="")
    p.add_argument("--name", default="")
    p.add_argument("exe")
    f = sub.add_parser("finish")
    f.add_argument("dir")
    f.add_argument("report")
    f.add_argument("--log", default="")
    c = sub.add_parser("clean")
    c.add_argument("dir")
    c.add_argument("--sandbox", default="")
    a = ap.parse_args(argv)
    if a.cmd == "pin":
        err = pin(a)
        if err:
            print(f"REGRESS-PIN FAIL {err}")
            return 1
        return 0
    return finish(a) if a.cmd == "finish" else clean(a)


if __name__ == "__main__":
    sys.exit(main())

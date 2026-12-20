#!/usr/bin/env -S python3 -I
"""swe／rel-swe 編號的原子取號（lib-roles.sh next_n swe 的正本；2026-12-21 起）。

起因（2026-12-21 patrol.log 04:49）：rel-triage 取號 20262095、因 REL_CAP 已滿 2/2 先寫派工單
handoff/SA-210-backport-v0.8.0-rel-swe-20262095.md 排隊（04:49:18）；lead 在這之前已取號 20262095，
04:49:38 開 D-079-swe-20262095 分支、04:49:57 開 tab swe-20262095。舊 next_n 只「掃」tab／分支／commit／handoff／docs
取最大值＋1，不保留號碼：從取號到號碼出現在 tab／分支／交接單之間（agent 常隔數分鐘）別人拿到同一號；
lead_msg 還把 $(next_n swe) 預先算進巡檢訊息。結果 rel-swe-20262095 開不出來（swe_tab_label.py 擋同號），
v0.8.0 出版阻斷 backport 沒人做（work_audit ORPHAN）。

做法：計數檔 <root>/docs/coordination/.pump/swe-seq（gitignore；內容＝最後發出的號碼），以 fcntl.flock 鎖
<root>/docs/coordination/.pump/swe-seq.lock 取號：n＝max(計數檔, 掃描最大值)＋1，寫回計數檔（暫存檔＋rename）後才放鎖。
號碼一發出就保留，不論之後是否開成 tab；swe 與 rel-swe 共用同一序列，號碼只增不減、不重用。
每次發號在 <root>/docs/coordination/.pump/swe-seq.log 追加一行「時間 label note」供稽核。

用法：python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_seq.py [--root <repo>] alloc [--floor <n>] [--note <文字>]
        取一個新號，stdout 只印一行 `swe-<n>`（rel-swe 自己加前綴 `rel-`）。--floor：呼叫端已掃到的最大號
        （lib-roles.sh next_n 傳入，省掉重複掃描）；不給 → 本腳本自行掃 tab（herdr）、分支、commit 標題、
        handoff／docs 內文（有 rg 才掃）與 handoff 檔名的 `swe-<n>` 字樣。
      python3 -I …/swe_seq.py [--root <repo>] show    → `SWE-SEQ <最後發出的號碼，無則 0>`
取號失敗（鎖等候逾時、計數檔寫不進）→ stdout 不印任何東西、stderr `SWE-SEQ FAIL <原因>`、exit 1
（next_n 退回舊掃描結果）。參數錯誤 exit 2。
根目錄：--root，其次環境 OMMD_TEST_ROOT，其次本檔所在 repo。herdr 指令可用環境 SWE_SEQ_HERDR 覆寫（測試用）。
"""
import argparse
import fcntl
import json
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

LOCK_WAIT = 30.0
NUM_RE = re.compile(r"\bswe-([0-9]+)\b")


def default_root():
    return Path(os.environ.get("OMMD_TEST_ROOT") or Path(__file__).resolve().parents[2])


def pump_dir(root):
    return Path(root) / "docs" / "coordination" / ".pump"


def read_seq(root):
    try:
        s = (pump_dir(root) / "swe-seq").read_text(encoding="utf-8").strip()
    except OSError:
        return 0
    return int(s) if s.isdigit() else 0


def _run(cmd, timeout=60):
    try:
        p = subprocess.run(cmd, capture_output=True, text=True, errors="replace", timeout=timeout, check=False)
    except (OSError, subprocess.TimeoutExpired):
        return ""
    return p.stdout if p.returncode == 0 else ""


def _max_in(text):
    return max((int(m) for m in NUM_RE.findall(text)), default=0)


def scan_max(root):
    """與 lib-roles.sh next_n 相同來源的最大號（任一來源失敗就略過）。"""
    root = Path(root)
    best = 0
    out = _run([os.environ.get("SWE_SEQ_HERDR", "herdr"), "tab", "list", "--workspace", "wD"])
    try:
        best = max(best, _max_in(" ".join(t.get("label", "") for t in json.loads(out)["result"]["tabs"])))
    except (ValueError, KeyError, TypeError):
        pass
    best = max(best, _max_in(_run(["git", "-C", str(root), "branch", "-a", "--format=%(refname:short)"])))
    best = max(best, _max_in(_run(["git", "-C", str(root), "log", "--all", "--format=%s"], timeout=120)))
    dirs = [str(d) for d in (root / "handoff", root / "docs", root / "oh-my-moda" / "docs") if d.is_dir()]
    if dirs and shutil.which("rg"):
        best = max(best, _max_in(_run(["rg", "-oN", "--no-filename", r"\bswe-[0-9]+\b", *dirs], timeout=300)))
    if (root / "handoff").is_dir():   # 交接單檔名（<ID>-(rel-)swe-<n>.md）
        best = max(best, _max_in(" ".join(p.name for p in (root / "handoff").iterdir())))
    return best


def alloc(root, floor=None, note=""):
    d = pump_dir(root)
    d.mkdir(parents=True, exist_ok=True)
    with open(d / "swe-seq.lock", "a+", encoding="utf-8") as lk:
        end = time.monotonic() + LOCK_WAIT
        while True:
            try:
                fcntl.flock(lk, fcntl.LOCK_EX | fcntl.LOCK_NB)
                break
            except OSError:
                if time.monotonic() > end:
                    raise TimeoutError("等候 swe-seq.lock 逾時")
                time.sleep(0.05)
        base = scan_max(root) if floor is None else floor
        n = max(read_seq(root), base) + 1
        tmp = d / f".swe-seq.{os.getpid()}.tmp"
        tmp.write_text(f"{n}\n", encoding="utf-8")
        os.replace(tmp, d / "swe-seq")
        try:
            with open(d / "swe-seq.log", "a", encoding="utf-8") as fh:
                fh.write(f"{time.strftime('%F %T')} swe-{n} {note or '-'}\n")
        except OSError:
            pass
    return n


def main(argv):
    ap = argparse.ArgumentParser(prog="swe_seq.py")
    ap.add_argument("--root")
    sub = ap.add_subparsers(dest="cmd", required=True)
    a1 = sub.add_parser("alloc")
    a1.add_argument("--floor", type=int)
    a1.add_argument("--note", default="")
    sub.add_parser("show")
    a = ap.parse_args(argv)
    root = Path(a.root) if a.root else default_root()
    if a.cmd == "show":
        print(f"SWE-SEQ {read_seq(root)}")
        return 0
    try:
        n = alloc(root, a.floor, " ".join(a.note.split())[:120])
    except (OSError, TimeoutError) as e:
        print(f"SWE-SEQ FAIL {e}", file=sys.stderr)
        return 1
    print(f"swe-{n}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

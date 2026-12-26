#!/usr/bin/env -S python3 -I
"""出版前置查詢的批次版（lib-release.sh cut_check／release_cut／main_merge 的 Python 版；PUMP-perf 第二階段 2026-12-24）。

起因：推進器每輪跑 release.sh --dry-check、--promote（規則 1）與 --lines（規則 1e），每次 release.sh 開頭（load_lines）
  對約 9 個切點紀錄各做兩次 bash cut_check（每次 4 個 awk、2 個 date、merge-base、grep），對計畫 **納入：**／**略過：** 的約 32 個 sha
  各跑一次 main_merge（rev-parse、rev-list、wc、merge-base）；推進器規則 1 另呼叫 release_cut（20 個 tag 的 merge-base、9 個 cut_check、
  29 次 rev-list --count）。負載 40 以上時每次 release.sh 光這兩段就 8 秒、release_cut 5 秒。本檔在一個程序內算完，結果與 bash 版相同：

  cuts <切點紀錄檔…>（呼叫端以 "$CUTD"/v*.txt 展開傳入，順序即 glob 順序）
      檔名 v<X.Y.0>.txt、bash cut_check 判定有效的紀錄 → 依序輸出「<X.Y.0>\\0<全文>\\0」（全文＝$(cat 檔) 的值：去掉結尾換行）。
      release.sh load_lines 以此預先填入 _CUTC（cut_record 的程序內快取，值與 cut_record 自己讀檔判定後存的相同）；
      沒輸出的版號（無效、檔案含 NUL 或非 ASCII 可列印字元等本檔不判定的情形）照舊由 bash cut_record 判定。
  cut <切點紀錄檔…>
      ＝lib-release.sh release_cut：最近 20 個 v* tag（-creatordate）與 main 的 merge-base、有效切點紀錄的 # main，
      依序取 rev-list --count 嚴格最大者（同數取先出現者），印一行（沒有則空行）。切點紀錄的有效判定只認本檔能確定的，
      不能確定的（同上）改以 bash 跑同一式子。
  merges <sha[@版號]…>
      每個不重複的 sha（去掉 @ 之後）一行「<sha>\\t<完整 hash 或空>」＝main_merge：rev-parse -q --verify <sha>^{commit} 成功、
      是 merge（rev-list --parents 第一行 ≥ 3 個字）、且是 main 的祖先（merge-base --is-ancestor）。

cut_check 的條件（與 lib-release.sh 同序同義）：全文非空；版號 X.Y.0；# cut 欄＝v<版號>；# main 欄 40 位小寫 hex 且是 main 的祖先；
  有以「# tasks」開頭的行；# time 欄非空、`date -d` 可解析（嚴格 ISO 8601 含時區者以 datetime 解析，結果同 GNU date）且不晚於現在＋60 秒；
  有一行恰為「# source release.sh」或「# source migrate」。欄位＝第一個前兩欄為「#」「<鍵>」的行，其餘欄以單一空白連接（同 mawk cut_field）。
祖先判定一次以 `git rev-list <各 commit> --not main` 做（輸出含該 commit ⇔ 不是 main 的祖先）；失敗時逐一 merge-base --is-ancestor。
"""
import datetime
import os
import re
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
SAFE = re.compile(rb"^[\t\n\x20-\x7e]*$")   # 本檔只判定 ASCII 可列印＋tab／換行的紀錄（欄位切分與 mawk 預設 FS 一致）
NAME_RE = re.compile(r"^v([0-9]+\.[0-9]+\.0)\.txt$")
VER_RE = re.compile(rb"^[0-9]+\.[0-9]+\.0$")
HEX40 = re.compile(rb"^[0-9a-f]{40}$")
ISO_RE = re.compile(r"^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d[+-]\d\d:\d\d$")
SOURCES = (b"# source release.sh", b"# source migrate")


def git(root, *args, timeout=120):
    try:
        p = subprocess.run(["git", "-C", root, *args], stdin=subprocess.DEVNULL, capture_output=True, timeout=timeout)
    except (OSError, subprocess.SubprocessError):
        return 1, b""
    return p.returncode, p.stdout


def cat_value(path):
    """→ $(cat 檔) 的值（bytes，去掉結尾換行）｜None（讀不到）。含 NUL 時 bash 會丟掉 NUL，本檔不判定 → None。"""
    try:
        with open(path, "rb") as f:
            b = f.read()
    except OSError:
        return None
    if b"\0" in b:
        return None
    return b.rstrip(b"\n")


def field(text, key):
    """＝cut_field：第一個 $1=="#" 且 $2==key 的行，$3 之後以單一空白連接（text 已確認只含 ASCII 可列印、tab、換行）。"""
    for ln in (text + b"\n").split(b"\n"):
        f = ln.replace(b"\t", b" ").split(b" ")
        f = [x for x in f if x]
        if len(f) >= 2 and f[0] == b"#" and f[1] == key:
            return b" ".join(f[2:])
    return b""


def epoch_of(s):
    """# time 欄 → epoch｜None（＝date -d "$s" +%s 失敗）。"""
    if ISO_RE.match(s):
        try:
            return int(datetime.datetime.fromisoformat(s).timestamp())
        except ValueError:
            pass
    try:
        p = subprocess.run(["date", "-d", s, "+%s"], stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=30)
    except (OSError, subprocess.SubprocessError):
        return None
    o = p.stdout.strip()
    return int(o) if p.returncode == 0 and re.fullmatch(r"-?\d+", o) else None


def precheck(ver, text):
    """cut_check 中 main 祖先判定以外的條件 → (通過?, # main 值)。text＝None（本檔不判定）→ (None, None)。"""
    if text is None or not SAFE.match(text):
        return None, None
    if not text or not VER_RE.match(ver):
        return False, None
    if field(text, b"cut") != b"v" + ver:
        return False, None
    m = field(text, b"main")
    if not HEX40.match(m):
        return False, None
    lines = (text + b"\n").split(b"\n")
    if not any(ln.startswith(b"# tasks") for ln in lines):
        return False, None
    t = field(text, b"time")
    if not t:
        return False, None
    ts = epoch_of(t.decode("ascii"))
    if ts is None or ts > int(time.time()) + 60:
        return False, None
    if not any(ln in SOURCES for ln in lines):
        return False, None
    return True, m.decode("ascii")


def not_ancestors(root, commits):
    """→ 不是 main 祖先的 commit 集合。"""
    cs = sorted(set(commits))
    if not cs:
        return set()
    rc, out = git(root, "rev-list", *cs, "--not", "main", timeout=300)
    if rc == 0:
        got = set(out.decode("ascii", "replace").split())
        return {c for c in cs if c in got}
    return {c for c in cs if git(root, "merge-base", "--is-ancestor", c, "main")[0] != 0}


def bash_cut_main(ver, path):
    """本檔不判定的紀錄：以 bash 跑 release_cut 同一式子（cut_check … && cut_field "$(cat 檔)" main）→ 其輸出的字。"""
    lib = os.path.join(os.path.dirname(HERE), "lib-release.sh")
    roles = os.path.join(os.path.dirname(HERE), "lib-roles.sh")
    sh = '. "$1"; . "$2"; cut_check "$3" "$(cat "$4")" >/dev/null && cut_field "$(cat "$4")" main'
    try:
        p = subprocess.run(["bash", "-c", sh, "_", roles, lib, ver, path], stdin=subprocess.DEVNULL,
                           capture_output=True, timeout=120)
    except (OSError, subprocess.SubprocessError):
        return []
    return p.stdout.decode("utf-8", "replace").split()


def valid_records(root, paths):
    """→ [(版號 str, 全文 bytes｜None, 有效 True/False/None)]，依 paths 順序；None＝本檔不判定。"""
    rows = []
    for p in paths:
        if not os.path.isfile(p):
            continue
        b = os.path.basename(p)
        ver = b[:-4] if b.endswith(".txt") and b != ".txt" else b   # basename "$f" .txt
        ver = ver[1:] if ver.startswith("v") else ver
        text = cat_value(p)
        try:
            vb = ver.encode("ascii")
        except UnicodeEncodeError:
            rows.append((ver, p, text, None, None))
            continue
        ok, m = precheck(vb, text)
        rows.append((ver, p, text, ok, m))
    bad = not_ancestors(root, [m for _v, _p, _t, ok, m in rows if ok])
    out = []
    for ver, p, text, ok, m in rows:
        if ok and m in bad:
            ok = False
        out.append((ver, p, text, ok, m))
    return out


def cmd_cuts(root, paths):
    w = sys.stdout.buffer
    for ver, p, text, ok, _m in valid_records(root, paths):
        if ok and NAME_RE.match(os.path.basename(p)):
            w.write(ver.encode("ascii") + b"\0" + text + b"\0")
    w.flush()
    return 0


def cmd_cut(root, paths):
    rc, out = git(root, "for-each-ref", "--sort=-creatordate", "--count=20", "--format=%(refname:short)", "refs/tags/v*")
    tags = out.decode("utf-8", "replace").split() if rc == 0 else []
    with ThreadPoolExecutor(max_workers=8) as ex:
        bases = list(ex.map(lambda t: git(root, "merge-base", f"{t}^{{commit}}", "main")[1].decode("utf-8", "replace").split(), tags))
    cands = [b for bs in bases for b in bs]
    for ver, p, text, ok, m in valid_records(root, paths):
        if ok is None:
            cands += bash_cut_main(ver, p)
        elif ok:
            cands.append(m)
    uniq = list(dict.fromkeys(cands))
    with ThreadPoolExecutor(max_workers=8) as ex:
        counts = dict(zip(uniq, ex.map(lambda b: git(root, "rev-list", "--count", b)[1].decode().strip(), uniq)))
    best, bn = "", -1
    for b in cands:
        n = counts.get(b, "")
        if re.fullmatch(r"\d+", n) and int(n) > bn:
            best, bn = b, int(n)
    print(best)
    return 0


def cmd_merges(root, toks):
    keys = list(dict.fromkeys(t.rpartition("@")[0] if "@" in t else t for t in toks))
    with ThreadPoolExecutor(max_workers=8) as ex:
        res = list(ex.map(lambda k: git(root, "rev-parse", "-q", "--verify", f"{k}^{{commit}}"), keys))
    full = {k: o.decode("utf-8", "replace").strip() for k, (rc, o) in zip(keys, res) if rc == 0 and o.strip()}
    shas = sorted(set(full.values()))
    merge = set()
    if shas:
        rc, out = git(root, "rev-list", "--no-walk=unsorted", "--parents", *shas)
        if rc == 0:
            merge = {ln.split()[0] for ln in out.decode("ascii", "replace").splitlines() if len(ln.split()) >= 3}
        else:   # 逐一（同 is_merge）
            merge = {c for c in shas if len(git(root, "rev-list", "--parents", "-n1", c)[1].split()) >= 3}
    bad = not_ancestors(root, [c for c in shas if c in merge])
    for k in keys:
        c = full.get(k, "")
        print(f"{k}\t{c if c and c in merge and c not in bad else ''}")
    return 0


def main(argv):
    if len(argv) < 3 or argv[0] != "--root" or argv[2] not in ("cuts", "cut", "merges"):
        print("用法：release_facts.py --root <repo> cuts|cut <切點紀錄檔…> | merges <sha[@版號]…>", file=sys.stderr)
        return 2
    root, cmd, rest = argv[1], argv[2], argv[3:]
    return {"cuts": cmd_cuts, "cut": cmd_cut, "merges": cmd_merges}[cmd](root, rest)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

#!/usr/bin/env -S python3 -I
"""推進器規則 3e 的批次查詢（lib-roles.sh blocker_fix_tickets／blocker_idle_scan／blk_closed 逐張呼叫的 git 與 Python 檢查，一個程序算完；
PUMP-perf 第二階段 2026-12-24）。

起因：規則 3e 對約 26 張出版阻斷修正單逐張跑 blk_created 的 `git log main --since=7d --diff-filter=A -- handoff/<檔>`，
  再逐張跑 blocker_worked.py worked（每次重取約 270 個 worktree 的清單）、blk_closed 的
  `git log main -1 -E --since=… --grep <ID> -- oh-my-moda/crates`（每張各走一次 7 天歷史）、blocker_backport.py done、blocker_taskpr.py done。
  負載 40 時一輪 23～107 秒。本檔的結果與逐張呼叫相同，lib-roles.sh 以陣列查表，陣列沒有的照舊逐張呼叫。

用法：
  blocker_facts.py --root R created <視窗起點 epoch> <交接單…>
      每張一行「<交接單>\\t<epoch>」＝lib-roles.sh blk_created：stat %Y（不跟隨 symlink）與
      `git log main --since=@<起點> --diff-filter=A --format=%ct -- handoff/<檔名>` 最後一行取較早者；
      git 沒有輸出時 `git cat-file -e main:handoff/<檔名>` 成功 → 0。git 指令與逐張相同，只是並行執行。
  blocker_facts.py --root R --rs <Rust 目錄> scan <blocker_fix_tickets 輸出>   （stdin：swe_slots 輸出；環境變數同逐張呼叫：
      BLK_TABS_JSON／BLK_PANES_JSON、BPREG）
      每張（ID 非空）一行「<ID>\\t<交接單>\\t<建立 epoch>\\t<W>\\t<G>\\t<B>\\t<T>\\t<M>」，各欄 1／0：
        W＝blocker_worked.py worked 成立（worker()；worktree 清單與 herdr JSON 本程序只取一次）；
        G＝blk_closed 的 main 程式碼 commit 檢查成立（ID 不合 ^[A-Za-z0-9._-]{1,64}$ 時填 0，blk_closed 本來就不查）；
        B＝blocker_backport.py done 成立；T＝blocker_taskpr.py done 成立（同一程序內相同 git 查詢只跑一次）；
        M＝`reply_section <單> | close_marker.py base` 成立（Reply 區結案標記）。
      G 的批次：一次 `git log main --since=@<各張 c−3600 的最小值> --format=… -- <Rust 目錄>/crates` 取 commit 時間與訊息。
        較晚的 --since 走到的 commit 一定在較早的那次之中且時間 ≥ 該張的起點；以 Python regex（比 git -E --grep 寬：
        跨行、非 ASCII 都算邊界）篩出候選。沒有候選 → 逐張的 git log 也不會有結果（0）；有候選 → 跑一次逐張的同一條 git log 確認。
        批次 git log 失敗 → 全部逐張跑。檢查拋例外 → 0（同逐張呼叫時 Python 失敗、bash 視為不成立）。
"""
import os
import re
import subprocess
import sys
import threading
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import blocker_backport as BB  # noqa: E402
import blocker_taskpr as BT  # noqa: E402
import blocker_worked as BW  # noqa: E402
import close_marker as CM  # noqa: E402

ID_OK = re.compile(r"^[A-Za-z0-9._-]{1,64}$")
WORKERS = 8


def git(root, *args, timeout=300):
    """→ (rc, stdout bytes)。"""
    try:
        p = subprocess.run(["git", "-C", root, *args], stdin=subprocess.DEVNULL, capture_output=True, timeout=timeout)
    except (OSError, subprocess.SubprocessError):
        return 1, b""
    return p.returncode, p.stdout


def created(root, lim, path):
    n = "handoff/" + os.path.basename(path)
    try:
        m = os.lstat(path).st_mtime_ns // 1_000_000_000
    except OSError:
        m = 0
    _rc, out = git(root, "log", "main", f"--since=@{lim}", "--diff-filter=A", "--format=%ct", "--", n)
    lines = out.decode("utf-8", "replace").splitlines()
    g = lines[-1] if lines else ""
    if not g:
        return 0 if git(root, "cat-file", "-e", f"main:{n}")[0] == 0 else m
    return int(g) if re.fullmatch(r"-?\d+", g) and int(g) < m else m


def cmd_created(root, lim, paths):
    with ThreadPoolExecutor(max_workers=WORKERS) as ex:
        res = list(ex.map(lambda p: created(root, lim, p), paths))
    for p, c in zip(paths, res):
        print(f"{p}\t{c}")
    return 0


def memo(fn):
    """同一程序內相同參數的查詢只跑一次（執行緒間共用；同時第一次查詢可能各跑一次，結果相同）。"""
    cache, lock = {}, threading.Lock()

    def wrap(*args, **kw):
        k = (args, tuple(sorted(kw.items())))
        with lock:
            if k in cache:
                return cache[k]
        v = fn(*args, **kw)
        with lock:
            cache[k] = v
        return v
    return wrap


def tk_rows(tk):
    """blocker_fix_tickets 輸出 → [(id, tid, f, c, tri)]（同 bash `IFS=$'\\t' read -r id tid f c tri`：tab 連續視為一個、首尾 tab 去掉）。"""
    rows = []
    for ln in tk.split("\n"):
        f = re.split(r"\t+", ln.strip("\t"), maxsplit=4) if ln.strip("\t") else []
        f += [""] * (5 - len(f))
        if f[0]:
            rows.append(tuple(f))
    return rows


def grep_pat(id_):
    return "(^|[^A-Za-z0-9_-])" + id_.replace(".", "\\.") + "([^A-Za-z0-9_-]|$)"


def exact_code_commit(root, rs, id_, c):
    """＝blk_closed：git log main -1 -E --since=@(c−3600) --grep <整詞 ID> --format=%h -- <rs>/crates | grep -q ."""
    _rc, out = git(root, "log", "main", "-1", "-E", f"--since=@{c - 3600}", "--grep", grep_pat(id_), "--format=%h", "--", f"{rs}/crates")
    return any(ln for ln in out.split(b"\n"))


def code_commits(root, rs, rows):
    """→ {(id, c): 0|1}（ID 合格者）。"""
    todo = [(r[0], int(r[3])) for r in rows if ID_OK.match(r[0]) and re.fullmatch(r"-?\d+", r[3])]
    if not todo:
        return {}
    since = min(c for _i, c in todo) - 3600
    rc, out = git(root, "log", "main", f"--since=@{since}", "--format=%x00%ct %B", "--", f"{rs}/crates")
    recs = None
    if rc == 0:
        recs = []
        for rec in out.split(b"\x00")[1:]:
            ct, _, body = rec.partition(b" ")
            if not ct.isdigit():
                recs = None
                break
            recs.append((int(ct), body))
    res = {}

    def one(item):
        id_, c = item
        if recs is not None:
            rx = re.compile(rb"(?m)(?:^|[^A-Za-z0-9_-])" + re.escape(id_.encode()) + rb"(?:[^A-Za-z0-9_-]|$)")
            if not any(ct >= c - 3600 and rx.search(b) for ct, b in recs):
                return 0
        return 1 if exact_code_commit(root, rs, id_, c) else 0

    with ThreadPoolExecutor(max_workers=WORKERS) as ex:
        for item, v in zip(todo, ex.map(one, todo)):
            res[item] = v
    return res


def reply_text(path):
    """＝lib-roles.sh reply_section（mawk：最後一個以「## Reply」開頭的行之後的各行，每行補 \n；沒有該行＝全文）。讀不到 → b""。"""
    try:
        with open(path, "rb") as f:
            data = f.read()
    except OSError:
        return b""
    recs = data.split(b"\n")
    if recs and recs[-1] == b"":
        recs.pop()
    buf = []
    for r in recs:
        if r.startswith(b"## Reply"):
            buf = []
        else:
            buf.append(r + b"\n")
    return b"".join(buf)


def closed_marker(path):
    """＝`reply_section 檔 | close_marker.py base`：stdin 以本程序 stdin 的編碼／錯誤處理解碼（同一環境下與子程序相同），解不開 → 不成立。"""
    try:
        with open(path, "rb") as f:
            nul = b"\0" in f.read()
    except OSError:
        nul = False
    if nul:   # 含 NUL：awk 的處理不在本檔模擬範圍，照原樣跑一次管線
        sh = 'awk \'/^## Reply/{buf=""; next} {buf=buf $0 "\\n"} END{printf "%s", buf}\' "$1" 2>/dev/null | python3 -I "$2" base'
        p = subprocess.run(["bash", "-c", sh, "_", path, os.path.join(os.path.dirname(os.path.abspath(__file__)), "close_marker.py")],
                           stdin=subprocess.DEVNULL, capture_output=True, timeout=60)
        return p.returncode == 0
    enc, err = (sys.stdin.encoding or "utf-8"), (sys.stdin.errors or "strict")
    return bool(CM.BASE_RE.search(reply_text(path).decode(enc, err)))


def safe(fn, *args):
    try:
        return 1 if fn(*args) else 0
    except Exception:   # 逐張呼叫時 Python 拋例外 → exit≠0 → bash 視為不成立
        return 0


def cmd_scan(root, rs, tk, slots):
    rows = tk_rows(tk)
    BW.L.worktree_list = lambda ctx: [list(x) for x in _wl(str(ctx.root))]   # blocker_refs 每張都重取 → 本程序取一次
    BB.git = memo(BB.git)
    BT.git = memo(BT.git)
    herdr = (BW.herdr_json("BLK_TABS_JSON", "tab", "list"), BW.herdr_json("BLK_PANES_JSON", "pane", "list"))
    reg = BB.default_reg()
    codes = code_commits(root, rs, rows)

    def one(r):
        id_, _tid, f, c, _tri = r
        w = safe(lambda: BW.worker(root, f, slots, herdr))
        ci = int(c) if re.fullmatch(r"-?\d+", c) else None
        b = safe(lambda: BB.done(root, reg, f, ci)) if ci is not None else 0
        t = safe(lambda: BT.done(root, f, ci)) if ci is not None else 0
        g = codes.get((id_, ci), 0) if ci is not None else 0
        return w, g, b, t, safe(lambda: closed_marker(f))

    with ThreadPoolExecutor(max_workers=WORKERS) as ex:
        res = list(ex.map(one, rows))
    for r, (w, g, b, t, m) in zip(rows, res):
        print(f"{r[0]}\t{r[2]}\t{r[3]}\t{w}\t{g}\t{b}\t{t}\t{m}")
    return 0


_WL = {}
_WL_LOCK = threading.Lock()
_ORIG_WL = BW.L.worktree_list


def _wl(root):
    with _WL_LOCK:
        if root not in _WL:
            _WL[root] = [tuple(x) for x in _ORIG_WL(BW.L.Ctx(root))]
        return _WL[root]


def main(argv):
    root, rs = None, "oh-my-moda"
    while argv and argv[0] in ("--root", "--rs"):
        if len(argv) < 2:
            break
        if argv[0] == "--root":
            root = argv[1]
        else:
            rs = argv[1]
        argv = argv[2:]
    if root and argv[:1] == ["created"] and len(argv) >= 2:
        return cmd_created(root, argv[1], argv[2:])
    if root and argv[:1] == ["scan"] and len(argv) == 2:
        return cmd_scan(root, rs, argv[1], sys.stdin.read())
    print("用法：blocker_facts.py --root R created <起點 epoch> <交接單…> | --root R --rs <Rust 目錄> scan <blocker_fix_tickets 輸出>",
          file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

#!/usr/bin/env bash
# 驗收腳本 SA-089（REQ：docs/requirements/sa/REQ-069-purge-command.md，AC-069-01～05）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 5 秒。
# 2026-12-23 改寫：
#   1. 防呆改為對照 getent passwd 的家目錄：本檔開頭檢查一次，之後每次執行 ommd 前（guard）再檢查一次，不符就 exit 2。
#      INCIDENT-claude-json-purge（2026-12-20）：當時未隔離 HOME，purge --all -y 清掉使用者真實的 ~/.claude.json。
#   2. 每個情境用自己的假 HOME；加整個 HOME 的檔案快照、其他專案與其他設定鍵是否保留，以及 ommd 自己產生的會話檔。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
REAL=$(getent passwd "$(id -u)" | cut -d: -f6); REAL=$(cd "${REAL:-/nonexistent}" 2>/dev/null && pwd -P) || { echo "ABORT 查不到真實家目錄"; exit 2; }
T=${SB%/}; case "$REAL/" in "$T"/*) echo "ABORT 沙盒 $SB 等於或包含真實家目錄 $REAL"; exit 2;; esac
export HOME="$SB/acc-purge-home"; mkdir -p "$HOME" || exit 2; unset CLAUDE_CONFIG_DIR
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-089 <<'PY'
import hashlib, json, pwd, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
def safe(home):
    """HOME 必須真的在沙盒之下，且不是目前使用者的家目錄。"""
    h, s = os.path.realpath(home or "/"), os.path.realpath(SB)
    return h.startswith(s + "/") and h != os.path.realpath(pwd.getpwuid(os.getuid()).pw_dir)
def ommd(c, *a):
    if not safe(c.env.get("HOME")) or "CLAUDE_CONFIG_DIR" in c.env:
        print("ABORT HOME 未隔離：%s" % c.env.get("HOME"), flush=True); os._exit(2)
    return c.run(*a)
key = lambda p: re.sub(r"[^A-Za-z0-9]", "-", os.path.realpath(p))
KINDS = ("transcripts", "tasks", "file-history")
class P(Case):
    """假 HOME 內有兩個專案（本專案 proj、另一個 other）的假資料與 ~/.claude.json。"""
    def __init__(s, tag, seed=True, **k):
        super().__init__(tag, **k); s.other = s.d + "/other"; os.makedirs(s.other); s.cj = s.home + "/.claude.json"
        s.data = {p: s.home + "/.claude/projects/" + key(p) for p in (s.proj, s.other)}
        if seed:
            for p, d in s.data.items():
                for x in KINDS: put("%s/%s/f1" % (d, x), x + " of " + p)
            put(s.cj, {"numStartups": 7, "mcpServers": {"keep": {"command": "true"}}, "projects": {s.proj: {"allowedTools": ["a"]}, s.other: {"allowedTools": ["b"], "n": 1}}})
    def snap(s):
        return {os.path.join(r, f): hashlib.sha256(open(os.path.join(r, f), "rb").read()).hexdigest() for t in (s.home, s.proj, s.other) for r, _, fs in os.walk(t) for f in fs}
    left = lambda s, p: [x for x in KINDS if os.path.exists("%s/%s" % (s.data[p], x))]
    cfg = lambda s: json.load(open(s.cj))
    msg = lambda s, n=300: one((s.out + " " + s.err).replace(s.d, "…"), n)

def ac1():
    c = P("a1"); b = c.snap(); h = hashlib.sha256(open(c.cj, "rb").read()).hexdigest(); ommd(c, "purge", c.proj, "--dry-run"); o = c.out
    miss = [x for x in KINDS if "%s/%s" % (c.data[c.proj], x) not in o] + ([] if ".claude.json" in o else [".claude.json"]); h2 = hashlib.sha256(open(c.cj, "rb").read()).hexdigest()
    check("1", c.rc == 0 and not miss and h == h2 and c.snap() == b and c.data[c.other] not in o, "rc=%s；缺列=%s；~/.claude.json sha256 %s→%s；其他檔案未變=%s；輸出「%s」" % (c.rc, miss or "無", h[:12], h2[:12], c.snap() == b, c.msg(420)))

def ac2():
    c = P("a2"); o0 = {k: v for k, v in c.snap().items() if k.startswith(c.data[c.other])}; before = c.cfg(); ommd(c, "purge", c.proj, "-y"); g = c.cfg()
    o1 = {k: v for k, v in c.snap().items() if k.startswith(c.data[c.other])}
    check("2a", c.rc == 0 and not c.left(c.proj) and c.proj not in g["projects"] and g["projects"].get(c.other) == before["projects"][c.other] and o0 == o1 and len(o1) == 3,
          "rc=%s；本專案殘留=%s、條目存在=%s；另一專案條目=%s、檔案未變=%s；「%s」" % (c.rc, c.left(c.proj) or "無", c.proj in g["projects"], g["projects"].get(c.other), o0 == o1, c.msg(260)))
    lost = [k for k in before if k != "projects" and g.get(k) != before[k]]
    check("2b", not lost, "~/.claude.json 其他頂層鍵：執行前 %s，執行後 %s；遺失=%s（FR-069-01 只刪該專案條目）" % (sorted(before), sorted(g), lost or "無"))

def ac2c():
    # 真正的 ommd 會話：-p 執行一次，再 purge 同一個專案
    c = P("a2c", seed=False); mark = "QA-REAL-" + os.urandom(4).hex(); ommd(c, "-p", mark + " hello")
    find = lambda: sorted(x.replace(c.home, "~") for x in subprocess.run(["grep", "-rl", mark, c.home], stdout=subprocess.PIPE).stdout.decode().split())
    b = find(); ommd(c, "purge", c.proj, "-y"); a = find()
    check("2c", b and c.reqs and c.rc == 0 and not a, "ommd -p 產生的逐字稿=%s；purge -y rc=%s「%s」；之後仍含提示內容的檔案=%s" % (b, c.rc, c.msg(200), a or "無"))

def ac2d():
    # 專案自己的 tasks/、transcripts/ 目錄（使用者的原始碼）；REQ 的刪除對象是 ommd 的紀錄。只列 INFO，AC 沒有明寫
    c = P("a2d", seed=False); put(c.proj + "/tasks/main.yml", "user source"); put(c.proj + "/src/a", "x"); ommd(c, "purge", c.proj, "-y")
    info("2d", "專案根目錄有使用者自己的 tasks/main.yml：purge -y rc=%s「%s」；檔案還在=%s" % (c.rc, c.msg(200), os.path.exists(c.proj + "/tasks/main.yml")))

def ac3():
    c = P("a3"); b = c.snap(); ommd(c, "purge", "--all", "--dry-run"); o = c.out; r = c.rc; m = c.msg(200); same = c.snap() == b
    miss = [p for p in (c.proj, c.other) if p not in o] + [d + "/" + x for d in c.data.values() for x in KINDS if d + "/" + x not in o]
    ommd(c, "purge", "--all", "-y"); g = c.cfg().get("projects")
    check("3", r == 0 and not miss and same and c.rc == 0 and g == {} and not c.left(c.proj) and not c.left(c.other), "dry-run rc=%s 缺列=%s 檔案未變=%s「%s」；--all -y rc=%s「%s」projects=%s 殘留=%s" % (r, miss or "無", same, m, c.rc, c.msg(120), g, c.left(c.proj) + c.left(c.other) or "無"))

def ac4():
    c = P("a4"); b = c.snap(); ommd(c, "purge", c.proj)
    check("4", c.rc != 0 and re.search("non-interactive|非互動|--yes|-y", c.out + c.err) and c.snap() == b, "rc=%s；檔案未變=%s；「%s」" % (c.rc, c.snap() == b, c.msg()))

def ac5():
    c = P("a5"); b = c.snap(); ommd(c, "purge", "/nonexistent", "-y"); s = c.snap() == b
    check("5a", c.rc != 0 and "/nonexistent" in c.err + c.out and re.search("not exist|不存在", c.err + c.out) and s, "rc=%s；檔案未變=%s；「%s」" % (c.rc, s, c.msg()))
    ommd(c, "purge", "--all", c.proj, "-y"); s = c.snap() == b
    check("5b", c.rc != 0 and "--all" in c.err + c.out and re.search("mutually exclusive|互斥|cannot be used with", c.err + c.out) and s, "rc=%s；檔案未變=%s；「%s」" % (c.rc, s, c.msg()))
    n = len(c.reqs); info("NFR-01", "purge 期間 stub 收到 %d 個請求" % n)

rh = pwd.getpwuid(os.getuid()).pw_dir
check("0", not safe(rh) and not safe(rh + "/") and not safe("/") and not safe(None) and safe(SB + "/x"), "防呆自我測試：真實家目錄、/、未設定都判為不安全；沙盒內判為安全（沒有執行 purge）")
par([ac1, ac2, ac2c, ac2d, ac3, ac4, ac5], 4)
finish()
PY

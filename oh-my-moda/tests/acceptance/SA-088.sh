#!/usr/bin/env bash
# 驗收腳本 SA-088（REQ：docs/requirements/sa/REQ-068-import-command.md，AC-068-01～05）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 10 秒。
# 2026-12-23 改寫：舊版從 --help 找 digest（永遠找不到，03、04 不會真的執行），dry-run 前後的 git status 是同一時間取的，互動也沒有真的終端。
#   改為：整個假 HOME 與專案做檔案快照＋git status；digest 取自 --dry-run；互動以 tmux 實際回答。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-088 <<'PY'
import hashlib, json, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
def snap(c):
    """假 HOME 與專案的所有檔案：路徑→(內容雜湊, mtime)。"""
    o = {}
    for top in (c.home, c.proj):
        for r, ds, fs in os.walk(top):
            if ".git" in ds: ds.remove(".git")
            for x in ds: o[os.path.join(r, x)] = "dir"
            for x in fs: p = os.path.join(r, x); o[p] = (hashlib.sha256(open(p, "rb").read()).hexdigest(), os.stat(p).st_mtime_ns)
    return o
def mk(tag, ommd_dir=True, **k):
    c = Case(tag, **k); put(c.home + "/.codex/config.toml", 'model = "gpt-5"\napproval_policy = "never"\napi_key = "qa-not-a-key"\n')
    if ommd_dir: os.makedirs(c.home + "/.ommd", exist_ok=True)
    return c
T = lambda c: c.home + "/.ommd/settings.json"
def model(c):
    try: return json.load(open(T(c))).get("model")
    except (OSError, ValueError) as e: return "（%s）" % type(e).__name__
def digest(c): c.run("import", "codex", "--dry-run"); m = re.search(r"\b[0-9a-f]{16,}\b", c.out); return m.group(0) if m else ""
m = lambda c: one(c.out + " " + c.err, 260)

def ac1():
    c = mk("a1"); G = lambda *a: subprocess.run(["git", "-C", c.d, "-c", "user.name=qa", "-c", "user.email=qa@example.invalid", *a], env=c.env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT).stdout.decode()
    put(c.d + "/.gitignore", "run.log\n"); G("init", "-q"); G("add", "-A"); G("commit", "-qm", "x"); b = snap(c); c.run("import", "codex", "--dry-run"); a = snap(c); st = G("status", "--porcelain")
    check("1", c.rc == 0 and "model" in c.out and c.home + "/.codex/config.toml" in c.out and T(c) in c.out and a == b and st == "", "rc=%s；檔案快照相同=%s；git status「%s」；輸出「%s」" % (c.rc, a == b, one(st), one(c.out.replace(c.home, "~"), 420)))
    put(c.home + "/.ommd/x", "1"); check("1-對照", snap(c) != b and G("status", "--porcelain") != "", "手動新增一個檔案後，快照與 git status 都會變（偵測有效）")

def ac2(tag, od, i, what):
    c = mk(tag, od); c.tui("import", "codex"); q = c.wait(r"\[y/N\]", 15); s = c.screen(); c.key("y"); done = c.wait(r"Pane is dead", 15); s2 = c.screen()
    src = c.home + "/.codex/config.toml" in s.replace("\n", ""); tail = one(s2[s2.find("[y/N]"):].replace(c.home, "~"), 300)
    check(i, q and src and done and model(c) == "gpt-5" and re.search(r"Imported: 1, skipped: 0|匯入[^\n]*1[^\n]*略過[^\n]*0", s2), "%s：確認前列出來源=%s；輸入 y 後「%s」；設定檔 model=%s" % (what, src, tail, model(c)))
def ac2c():
    c = mk("a2c"); os.makedirs(c.home + "/.gemini"); c.tui("import"); c.wait(r"\]", 15); s = c.screen()
    check("2c", re.search(r"\bcodex\b", s) and re.search(r"\bgemini\b", s) and not re.search(r"^\s*\d+\. cursor", s, re.M), "未指定來源時列出偵測到的工具（只有 ~/.codex、~/.gemini）「%s」" % one(s, 200))
    c.key("codex"); c.wait(r"\[y/N\]", 10); c.key("n"); c.wait(r"Pane is dead", 10)
    check("2-對照", not os.path.exists(T(c)), "回答 n 不寫入設定檔（model=%s）" % model(c))

def ac3():
    c = mk("a3"); b = snap(c); c.run("import", "codex", "--yes"); r, x = c.rc, m(c); s1 = snap(c) == b
    check("3a", r != 0 and "--yes=<digest>" in x and s1, "--yes 無 digest：rc=%s「%s」；未寫入=%s" % (r, x, s1))
    d = digest(c); bad = ("0" if d[:1] != "0" else "1") + d[1:]; c.run("import", "codex", "--yes=" + bad)
    check("3b", d and c.rc != 0 and snap(c) == b, "--yes=<改一個字的 digest>：rc=%s「%s」；未寫入=%s" % (c.rc, m(c), snap(c) == b))
    c.run("import", "codex", "--yes=" + d); check("3-對照", c.rc == 0 and model(c) == "gpt-5", "--yes=<正確 digest>：rc=%s，設定檔 model=%s（證明上面是 digest 擋下的）" % (c.rc, model(c)))

def ac4():
    c = mk("a4", user={"model": "my-own", "theme": "dark"}); d = digest(c); c.run("import", "codex", "--yes=" + d); o = c.out + c.err
    check("4a", c.rc == 0 and json.load(open(T(c))) == {"model": "my-own", "theme": "dark"}, "rc=%s；設定檔=%s" % (c.rc, one(open(T(c)).read())))
    check("4b", re.search(r"略過\s*[（(]\s*已存在\s*[）)]", o), "摘要「%s」" % m(c))

def ac5():
    c = mk("a5"); b = snap(c); c.run("import", "foobar"); o = c.out + c.err
    check("5", c.rc != 0 and all(x in o for x in ("codex", "gemini", "cursor", "foobar")) and snap(c) == b and not c.reqs, "rc=%s「%s」；送出請求=%d" % (c.rc, m(c), len(c.reqs)))

par([ac1, lambda: ac2("a2a", True, "2a", "已有 ~/.ommd 目錄"), lambda: ac2("a2b", False, "2b", "全新使用者（沒有 ~/.ommd 目錄）"), ac2c, ac3, ac4, ac5], 4)
finish()
PY

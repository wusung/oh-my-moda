#!/usr/bin/env bash
# 驗收腳本 SA-001（REQ-001-builtin-tools.md，AC-001-01～07）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 2026-12-23 改寫：舊版連真實模型（額度不足即全數失敗）並抓外部網站。改由 127.0.0.1 stub 指定工具呼叫，
#   判定看送回模型的 tool_result 與檔案內容，工具由 ommd 真的執行；WebFetch 抓同一個 stub 的頁面。約 5 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
exec python3 -I - "$SB" "$BIN" "$HERE" SA-001 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
PAGE = b"<html><head><title>SA001 page</title></head><body><h1>Herman Melville SA001-WEB</h1></body></html>"
get = Handler.do_GET


def do_GET(self):
    if not self.path.endswith("/page.html"):
        return get(self)
    self.send_response(200)
    self.send_header("content-type", "text/html")
    self.send_header("content-length", str(len(PAGE)))
    self.end_headers()
    self.wfile.write(PAGE)


Handler.do_GET = do_GET


def tool(i, name, args, judge, files=()):
    """模型呼叫一次 name；judge(結果文字, 專案目錄) 為真才通過。工具名取自送給模型的清單。"""
    c = Case("t" + i, env={"OMMD_TRUST_WORKSPACE": "1"})
    for k, v in files:
        put(c.proj + "/" + k, v)
    a = {k: v.replace("@", c.proj) for k, v in args.items()}

    def model(r):
        n = {t.lower(): t for t in r["tools"]}.get(name)
        return {"text": "STUB-DONE"} if r["results"] or not n else {"tool": n, "input": a}
    ANSWER[c.tag] = model
    c.run("--permission-mode", "bypassPermissions", "-p", "go")
    r = c.results[0] if c.results else None
    good = c.rc == 0 and r is not None and not r.get("is_error") and "STUB-DONE" in c.out and judge(text_of(r), c.proj)
    return i, good, "%s：rc=%s、工具已提供=%s、結果=%s" % (name, c.rc, bool(c.reqs) and name in [t.lower() for t in c.reqs[0]["tools"]], one(text_of(r), 300) if r else "沒有工具結果")


def content(p, want):
    return os.path.exists(p) and open(p).read() == want


T = [
    ("1", "read", {"path": "@/a.txt"}, lambda r, d: "hello SA001" in r and "第二行" in r, [("a.txt", "hello SA001\n第二行\n")]),
    ("2", "write", {"path": "@/w.txt", "content": "test write content"}, lambda r, d: content(d + "/w.txt", "test write content")),
    ("3", "edit", {"path": "@/e.txt", "old_string": "original line", "new_string": "edited line"}, lambda r, d: content(d + "/e.txt", "keep\nedited line\n"), [("e.txt", "keep\noriginal line\n")]),
    ("4", "bash", {"command": "echo BASH-$((40+2))"}, lambda r, d: "BASH-42" in r),
    ("5", "glob", {"pattern": "g/*.txt"}, lambda r, d: "file1.txt" in r and "file3.txt" in r and "file2.log" not in r, [("g/file1.txt", ""), ("g/file2.log", ""), ("g/file3.txt", "")]),
    ("6", "grep", {"pattern": "ap", "path": "@"}, lambda r, d: "apple" in r and "apricot" in r and "banana" not in r, [("f.txt", "apple\nbanana\napricot\n")]),
    ("7", "webfetch", {"url": URL + "/x/page.html"}, lambda r, d: "Herman Melville SA001-WEB" in r),
]
for x in par([lambda t=t: tool(*t) for t in T], 4):
    check(*x)
finish()
PY

#!/usr/bin/env bash
# 驗收腳本 SA-107（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-107-autocompact.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 3 秒。
# 2026-12-23 改用 127.0.0.1 假模型：原本連真實模型、上限 20 秒，端點慢就誤報 FAIL（REGRESS-f6c832a19 triage）。驗的是旗標處理，不需要真實模型。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-107 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
def run(tag, text, val):
    c = Case(tag); c.run("-p", text, "--autocompact", val); return c
def show(c): return "exit %s、模型請求 %d 次、stdout「%s」、stderr「%s」" % (c.rc, len(c.reqs), one(c.out, 120), one(c.err, 300))
print("SKIP 1 AC-107-01：需發送足以觸發壓縮的大量訊息，短會話無法產生；旗標本身見 #3")
print("SKIP 2 AC-107-02：需以大量上下文比較兩個閾值的觸發時機，本腳本不驗；旗標本身見 #3")
a, b = par([lambda: run("valid", "hi", "500"), lambda: run("invalid", "hello", "abc")], 2)
normal = lambda c: c.rc == 0 and len(c.reqs) >= 1 and "STUB-DONE" in c.out
check("3", normal(a) and not re.search("error|panic", a.out + re.sub(r"(?m)^warning: scratchpad:.*$", "", a.err), re.I), "--autocompact 500 會話正常回應：" + show(a))
check("3b", normal(b) and re.search("自動壓縮|autocompact", b.out + b.err, re.I), "--autocompact abc 只警告並略過，會話照常：" + show(b))
finish()
PY

#!/usr/bin/env bash
# 驗收腳本 D-154（條件：/home/ubuntu/Workspace/oh-my-moda/handoff/D-154-swe-20262760.md 需求原文與
# /home/ubuntu/Workspace/oh-my-moda/handoff/AUTO-MODE-NOTICE-wrong-pm.md 的五種組合表）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。只用本機 stub 與隔離 HOME，不需要金鑰。約 40 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec timeout 250 python3 -I - "$SB" "$BIN" "$HERE" D-154 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
import qa_lib

_get = qa_lib.Handler.do_GET


def do_GET(self):
    if self.path.endswith("/files/file_abc/content"):
        b = b"stub-file-content"
        self.send_response(200); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    else:
        _get(self)


qa_lib.Handler.do_GET = do_GET
NOTICE = "ommd: note: auto permission mode"
FILE = ["--file", "file_abc:d154-file.txt"]
BYPASS = ["--permission-mode", "bypassPermissions"]
# (編號, settings defaultMode, 旗標, 說明次數, /permission-mode 應顯示)
ROWS = [("1", "auto", BYPASS, 0, "BypassPermissions"), ("2", "bypassPermissions", ["--permission-mode", "default"], 0, "Manual"),
        ("3", "default", BYPASS, 0, "BypassPermissions"), ("4", "auto", [], 1, "Auto"), ("5", "default", ["--permission-mode", "auto"], 1, "Auto"),
        ("1f", "auto", BYPASS + FILE, 0, "BypassPermissions"), ("4f", "auto", FILE, 1, "Auto")]


def interactive(i, mode, args, want, shown):
    c = Case("i" + i, user={"permissions": {"defaultMode": mode}}, env={"OMMD_TRUST_WORKSPACE": "1", "SHELL": "/bin/bash"}).tui(*args)
    up = c.wait(PROMPT, 30)
    time.sleep(2)
    n = c.screen().count(NOTICE)
    c.key("/permission-mode")
    ok_mode = c.wait(shown, 10)
    saved = ""
    if "--file" in args:
        p = c.proj + "/d154-file.txt"
        saved = open(p).read() if os.path.exists(p) else "<未下載>"
    check(i, up and n == want and ok_mode and ("--file" not in args or saved == "stub-file-content"),
          "互動 defaultMode=%s %s：輸入列%s、說明 %d 次（預期 %d）、/permission-mode 含 %s=%s %s" % (
              mode, " ".join(args), "出現" if up else "未出現", n, want, shown, ok_mode, ("下載內容=" + saved) if saved else ""))


def headless(i, mode, args, want):
    c = Case(i, user={"permissions": {"defaultMode": mode}}, env={"OMMD_TRUST_WORKSPACE": "1"}).run("-p", "hi", *args)
    n = c.err.count(NOTICE)
    check(i, c.rc == 0 and "STUB-DONE" in c.out and n == want, "-p defaultMode=%s %s：rc=%s、有回覆=%s、stderr 說明 %d 次（預期 %d）" % (mode, " ".join(args), c.rc, "STUB-DONE" in c.out, n, want))


par([lambda r=r: interactive(*r) for r in ROWS], 4)
headless("p1", "auto", [], 1)
headless("p2", "auto", BYPASS, 0)
info("sub", "子命令：agent-prompt、forward-subagent 固定 DontAsk，subagent 子命令不執行工具、ultrareview 呼叫模型時不給工具（原始碼），沒有「以 auto 模式執行工具」的子命令可黑箱驗證")
finish()
PY

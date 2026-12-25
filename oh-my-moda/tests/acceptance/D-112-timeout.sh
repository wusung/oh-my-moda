#!/usr/bin/env bash
# 補測 D-112（hook 逾時訊息；僅補測、不判定）。依 handoff/V0110RC3-D112-accept-qa.md：
#   (a) 非阻擋 PreToolUse timeout:1＋sleep 5：-p 與互動 TUI 各一次，記錄 stdout／stderr／tool_result／整屏，grep 秒數字樣
#   (b) Stop timeout:1＋sleep 5：-p 與互動 TUI 各一次，記錄 stderr／整屏，grep
#   (c) Interrupt timeout:1：互動 TUI 送 Escape，記錄整屏，grep
#   (d) 對照 hook/failure.rs 的 "hook timed out after 1s"：(i) 非阻擋 PreToolUse、(ii) onFailure:"block" PreToolUse、(iii) Stop、(iv) Interrupt，各路徑記錄是否出現與位置
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。HOME 為沙盒假 HOME；模型＝127.0.0.1 stub；金鑰為假值。
# 本腳本只記錄與 grep，不做 ✅／❌ 判定；無訊息時明確輸出「零命中」。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-112-timeout-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" D-112-timeout <<'PY'
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框

PATS = [r"timed out", r"\b1s\b", r"1 秒", r"秒", r"hook timed out after 1s"]
print("INFO sha256=" + subprocess.run("sha256sum $(readlink -f $(command -v %s)) | cut -c1-64" % shlex.quote(BIN), shell=True, stdout=subprocess.PIPE).stdout.decode().strip(), flush=True)

def bash_stub(cmd):
    def f(r):
        if r["results"]:
            return {"text": "STUB-DONE"}
        return {"tool": [t for t in r["tools"] if t.lower() == "bash"][0], "input": {"command": cmd, "description": "qa"}}
    return f

def text_stub(r):
    return {"text": "STUB-DONE"}

def tool_results(c):
    return "\n".join(text_of(b.get("content")) for r in c.reqs for b in r["results"])

def grep(name, src, t):
    print("---- GREP %s / %s（零命中以 0 表示）" % (name, src), flush=True)
    for pat in PATS:
        ls = [l for l in t.splitlines() if re.search(pat, l)]
        print("  /%s/ 命中=%d%s" % (pat, len(ls), (" | " + " || ".join(one(l, 200) for l in ls[:5])) if ls else ""), flush=True)

def show(title, t):
    print("==== %s ====" % title, flush=True)
    for l in t.splitlines(): print("| " + l, flush=True)
    print("==== /%s ====" % title, flush=True)

def hook(mark, sleep_s=5):
    return "touch %s/start; sleep %s; touch %s/done" % (mark, sleep_s, mark)

def hooks(event, cmd, extra=None):
    h = {"type": "command", "command": cmd, "timeout": 1}
    if extra: h.update(extra)
    return {"hooks": {event: [{"matcher": "*", "hooks": [h]}]}}

def mk(tag):
    d = "%s/%s-mark" % (ROOT, tag); os.makedirs(d); return d

def marks(md):
    return {"start": os.path.exists(md + "/start"), "done": os.path.exists(md + "/done")}

def tui_wait_reqs(c, pred, t=30):
    end = time.time() + t
    while time.time() < end:
        if any(pred(r) for r in c.reqs): return True
        time.sleep(0.2)
    return False

# ===== (a)(i)-p：非阻擋 PreToolUse，-p =====
M = mk("ap")
c = Case("ap", bash_stub("echo ran > ran.txt"), user=hooks("PreToolUse", hook(M)))
c.run("--permission-mode", "bypassPermissions", "-p", "hi")
tr = tool_results(c)
print("RUN a-p rc=%s 工具執行=%s marks=%s" % (c.rc, os.path.exists(c.proj + "/ran.txt"), marks(M)), flush=True)
show("(a) -p stdout", c.out); show("(a) -p stderr", c.err); show("(a) -p tool_result", tr)
grep("(a)-p", "stdout", c.out); grep("(a)-p", "stderr", c.err); grep("(a)-p", "tool_result", tr)

# ===== (d)(ii)：onFailure:"block" PreToolUse，-p =====
M = mk("ob")
c = Case("ob", bash_stub("echo ran > ran.txt"), user=hooks("PreToolUse", hook(M), {"onFailure": "block"}))
c.run("--permission-mode", "bypassPermissions", "-p", "hi")
tr = tool_results(c)
print("RUN d-ii rc=%s 工具執行=%s marks=%s" % (c.rc, os.path.exists(c.proj + "/ran.txt"), marks(M)), flush=True)
show("(d-ii) -p stdout", c.out); show("(d-ii) -p stderr", c.err); show("(d-ii) -p tool_result", tr)
grep("(d-ii)", "stdout", c.out); grep("(d-ii)", "stderr", c.err); grep("(d-ii)", "tool_result", tr)

# ===== (b)(iii)：Stop，-p =====
M = mk("sp")
c = Case("sp", text_stub, user=hooks("Stop", hook(M)))
c.run("--permission-mode", "bypassPermissions", "-p", "hi")
print("RUN b-p/d-iii rc=%s marks=%s" % (c.rc, marks(M)), flush=True)
show("(b) -p stdout", c.out); show("(b) -p stderr", c.err)
grep("(b)-p", "stdout", c.out); grep("(b)-p", "stderr", c.err)

# ===== (a)(i)-TUI：非阻擋 PreToolUse，互動 =====
M = mk("at")
c = Case("at", bash_stub("echo ran > ran.txt"), user=dict(hooks("PreToolUse", hook(M)), permissions={"allow": ["Bash", "bash"]}))
c.tui()
ready = c.wait(PROMPT, 30); time.sleep(1); c.key("QA-PRE")
done_tool = tui_wait_reqs(c, lambda r: bool(r["results"]), 30)
time.sleep(4)
scr = c.screen()
tr = tool_results(c)
print("RUN a-TUI ready=%s tool_result_seen=%s 工具執行=%s marks=%s" % (ready, done_tool, os.path.exists(c.proj + "/ran.txt"), marks(M)), flush=True)
show("(a) TUI 整屏", scr); show("(a) TUI tool_result", tr)
grep("(a)-TUI", "screen", scr); grep("(a)-TUI", "tool_result", tr)
c.tm("kill-server")

# ===== (b)TUI：Stop，互動 =====
M = mk("st")
c = Case("st", text_stub, user=hooks("Stop", hook(M)))
c.tui()
ready = c.wait(PROMPT, 30); time.sleep(1); c.key("QA-STOP")
seen = c.wait("STUB-DONE", 30)
time.sleep(6)
scr = c.screen()
print("RUN b-TUI ready=%s STUB-DONE_seen=%s marks=%s" % (ready, seen, marks(M)), flush=True)
show("(b) TUI 整屏（回合結束後 6 秒）", scr)
grep("(b)-TUI", "screen", scr)
c.tm("kill-server")

# ===== (c)(iv)：Interrupt，互動，送 Escape =====
M = mk("it")
c = Case("it", bash_stub("sleep 30"), user=dict(hooks("Interrupt", hook(M, 5)), permissions={"allow": ["Bash", "bash"]}))
c.tui()
ready = c.wait(PROMPT, 30); time.sleep(1); c.key("QA-INT")
until_run = tui_wait_reqs(c, lambda r: bool(r["results"]) is False and r["last"] and "QA-INT" in r["last"], 20)
time.sleep(2)
c.tm("send-keys", "-t", c.tag, "Escape")
seen = c.wait("Interrupted", 10)
time.sleep(8)
scr = c.screen()
print("RUN c ready=%s turn=%s Interrupted_seen=%s marks=%s" % (ready, until_run, seen, marks(M)), flush=True)
show("(c) TUI 整屏（Escape 後 8 秒）", scr)
grep("(c)", "screen", scr)
c.tm("kill-server")

print("NOTE (a) 逾時預設值與 (d) 以外 hook 類型未在本腳本範圍；原始碼證據見既有 D-112.sh 的 SKIP。", flush=True)
PY
rc=$?
exit $rc

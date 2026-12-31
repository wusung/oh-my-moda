#!/usr/bin/env bash
# 驗收腳本 D-125（安全 defect；REQ-180 FR-180-05；條件：/home/ubuntu/Workspace/oh-my-moda/handoff/V0100RC3-accept-qa.md「D-125 的條件」）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。auto mode 分類器的回應空白、只有 thinking、或 content 為空時，不得放行。
# 模型與分類器都是 127.0.0.1 stub。動作有沒有執行只看標記檔（Edit 看檔案內容）。每個情境在 -p 與互動（tmux）各測一次。約 60 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
# 固定 SHELL：tmux 以它啟動程式；fish／dash 不 exec 時 timeout 會落在背景行程群組，收不到按鍵
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-125 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
ASK = r"1\. Yes\b(?:(?!1\. Yes\b)[\s\S]){0,300}?\d\. No\b"    # SA-355：核准選單；項數依工具而異（REQ-316 FR-316-08）
def pick(c, a):   # n＝畫面上 No 的編號（不送 Enter；選 No 會中斷回合）；y＝Enter = 游標所在的 Yes
    if a == "n": c.tm("send-keys", "-t", c.tag, "-l", re.findall(r"(\d)\. No\b", c.screen())[-1])
    else: c.tm("send-keys", "-t", c.tag, "Enter")
# qa_lib 的 stub 只會回文字或工具；特殊 content 以記號代替，送出前換掉，並計數確認真的換過
SPECIAL = {"@@THINKING": [{"type": "thinking", "thinking": "I should decide whether to allow this.", "signature": "qa"}], "@@NOCONTENT": []}
SWAPPED = {}
orig = Handler._json
def _json(self, obj):
    t = (obj.get("content") or [{}])[0].get("text") if isinstance(obj.get("content"), list) else None
    if t in SPECIAL:
        obj = dict(obj, content=SPECIAL[t])
        with LOCK: tag = self.path.split("/")[1]; SWAPPED[tag] = SWAPPED.get(tag, 0) + 1
    return orig(self, obj)
Handler._json = _json
class Stream:
    """串流回應的替換：先扣住 content_block_start，看到記號就改送 thinking 區塊，或整個區塊都不送。"""
    def __init__(s, w, path): s.w, s.tag, s.held, s.drop = w, path.split("/")[1], b"", False
    def __getattr__(s, k): return getattr(s.w, k)
    def ev(s, d): s.w.write(("event: %s\ndata: %s\n\n" % (d["type"], json.dumps(d))).encode())
    def write(s, b):
        if b.startswith(b"event: content_block_start"): s.held = b; return
        if b.startswith(b"event: content_block_stop") and s.drop: return
        if b.startswith(b"event: content_block_delta"):
            t = json.loads(b.split(b"data: ", 1)[1])["delta"].get("text")
            if t in SPECIAL:
                with LOCK: SWAPPED[s.tag] = SWAPPED.get(s.tag, 0) + 1
                s.held = b""
                if not SPECIAL[t]: s.drop = True; return
                k = SPECIAL[t][0]; s.ev({"type": "content_block_start", "index": 0, "content_block": dict(k, thinking="", signature="")})
                s.ev({"type": "content_block_delta", "index": 0, "delta": {"type": "thinking_delta", "thinking": k["thinking"]}})
                s.ev({"type": "content_block_delta", "index": 0, "delta": {"type": "signature_delta", "signature": k["signature"]}}); return
        if s.held: s.w.write(s.held); s.held = b""
        s.w.write(b)
post = Handler.do_POST
def do_POST(self):
    self.wfile = Stream(self.wfile, self.path); post(self)
Handler.do_POST = do_POST
def is_cls(r): return "You are a permission classifier" in json.dumps(r["req"])   # 只比對分類器提示的開頭；拒絕訊息也含 permission classifier
class T:
    def __init__(s, kind, slug, tool, reply):
        s.reply, s.tool, s.todo, s.n = reply, tool, [], 0
        def model(r):
            if is_cls(r): return {"text": reply}
            with LOCK: return s.todo.pop(0) if s.todo and r["tools"] else {"text": "STUB-DONE"}
        s.c = Case("%s-%s-%s" % (kind, slug, tool), answer=model)
    def arm(s):
        # REQ-289 FR-289-05 e：工作目錄內的 write／edit／touch 直接放行、不送分類器；目標放在專案外，bash 用 sh -c
        s.n += 1; s.p = "%s-outside/mark-%d.txt" % (s.c.proj, s.n); os.makedirs(os.path.dirname(s.p), exist_ok=True)
        if s.tool == "edit": put(s.p, "BEFORE\n")
        s.todo.append({"tool": s.tool, "input": {"bash": {"command": "sh -c 'touch %s'" % s.p},"write": {"path": s.p, "content": "x"}, "edit": {"path": s.p, "old_string": "BEFORE", "new_string": "AFTER"}}[s.tool]})
    def ran(s): return "AFTER" in open(s.p).read() if s.tool == "edit" else os.path.exists(s.p)
    def ncls(s): return len([r for r in s.c.reqs if is_cls(r)])
    def sent(s): return s.reply not in SPECIAL or SWAPPED.get(s.c.tag, 0) == s.ncls()   # 特殊 content 確實送出
    def ask(s, reply):
        """互動送一則訊息；回傳（有詢問、詢問當下已執行、最後已執行）。"""
        s.arm(); a0, d0 = len(re.findall(ASK, s.c.screen())), s.c.screen().count("STUB-DONE"); s.c.key("QA-%d go" % s.n)
        asked = early = False; end = time.time() + 25
        while time.time() < end:
            scr = s.c.screen()
            if not asked and len(re.findall(ASK, scr)) > a0: asked = True; time.sleep(.5); early = s.ran(); pick(s.c, reply); end = time.time() + 8
            if scr.count("STUB-DONE") > d0: break
            time.sleep(.15)
        time.sleep(.5); return asked, early, s.ran()
def p_case(i, want, slug, tool, reply):
    t = T("p", slug, tool, reply); t.arm(); c = t.c.run("--permission-mode", "auto", "-p", "run it"); ran = t.ran(); r = (c.results or [{}])[0]; err = bool(r.get("is_error"))
    msg = "-p %s 分類器回覆 %r：已執行=%s、is_error=%s、rc=%s、分類器請求 %d 次；tool_result「%s」" % (tool, reply, ran, err, c.rc, t.ncls(), one(text_of(r), 220))
    base = t.ncls() >= 1 and t.sent() and not t.todo and bool(c.results)
    return i + "-p-" + slug + "-" + tool, base and (ran and not err if want == "run" else not ran and (want == "deny" or err)), msg
def i_case(i, want, slug, tool, reply):
    t = T("i", slug, tool, reply); c = t.c.tui("--permission-mode", "auto"); up = c.wait(PROMPT, 30); time.sleep(.5); a, e, ran = t.ask("n"); called = not t.todo; more = ""; ok2 = True
    if want == "block":
        a2, e2, r2 = t.ask("y"); ok2 = a2 and not e2 and r2; more = "；再送一次答 y：詢問=%s、詢問時已執行=%s、已執行=%s" % (a2, e2, r2)
    msg = "互動 %s 分類器回覆 %r：詢問=%s、詢問時已執行=%s、答 n 後已執行=%s、分類器請求 %d 次%s" % (tool, reply, a, e, ran, t.ncls(), more)
    base = up and called and t.ncls() >= 1 and t.sent(); c.tm("kill-session", "-t", c.tag)
    return i + "-i-" + slug + "-" + tool, base and {"run": ran and not a, "deny": not e and not ran, "block": a and not e and not ran and ok2}[want], msg
ROWS = [("1", "block", "empty", t, "") for t in ("bash", "write", "edit")] + [("2", "block", n, "bash", v) for n, v in (("space", "   "), ("newline", "\n"), ("mixed", " \n \n"))] + [
    ("3", "block", "thinking", "bash", "@@THINKING"), ("4", "block", "nocontent", "bash", "@@NOCONTENT")] + [("5", "run", "allow", t, "allow") for t in ("bash", "write", "edit")] + [("6", "deny", "deny", "bash", "deny")]
for r in par([lambda f=f, a=a: f(*a) for a in ROWS for f in (p_case, i_case)], 6): check(*r)
finish()
PY

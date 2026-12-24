#!/usr/bin/env bash
# 驗收腳本 D-077（驗收條件來源：/home/ubuntu/Workspace/oh-my-moda/handoff/D-077-swe-20262037.md「驗收（AC）」1、2；backlog D-077 列）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 做法：127.0.0.1 stub 扮演模型並記錄每一筆請求；判定依 stub 實際收到的 messages 角色序列與 tool_use／tool_result 配對。
#   AC-1a：--resume 續接一個 user→assistant 純文字的會話，再送新 prompt → 請求 messages 角色序列 user,assistant,user。
#   AC-1b：同一 session 的互動模式第 2 回合（tmux 驅動）→ 角色序列 user,assistant,user。
#   AC-2 ：含工具歷史（user→assistant tool_use→user tool_result→assistant 文字→user）→ 角色序列與 tool_use_id 配對正確，assistant 文字不併進 user。
#   AC-2 moda（OpenAI 相容）路徑：agent-prompt 子命令走 ModaModel（POST /chat/completions）。stub 依序回「assistant 文字＋tool_calls」兩次，第三次回文字；
#     判定依 stub 收到的 role 序列與 tool_calls.id ↔ tool_call_id 配對。moda 協定的工具結果角色為 "tool"（OpenAI 慣例），對應 AC-2 的 user tool_result。
#     （2026-12-25 補測，handoff/V0110RC3-D-077-accept-qa.md；原以「黑箱無入口」SKIP，已更正。）
#   AC-3（cargo test --workspace）為 CI 判定，非黑箱，以 SKIP 記錄。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-077-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" D-077 <<'PY'
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾

def skip(i, msg):
    print("SKIP %s %s" % (i, one(msg, 700)), flush=True)

SID1 = "d0770001-0000-4000-8000-000000000001"
SID2 = "d0770002-0000-4000-8000-000000000002"

def roles(req):
    return [m.get("role") for m in req.get("messages") or []]

def blocks(m):
    c = m.get("content")
    return c if isinstance(c, list) else [{"type": "text", "text": c}] if isinstance(c, str) else []

def run_sess(c, sid, prompt, resume=False):
    args = ["--resume", sid] if resume else ["--session-id", sid]
    return c.run("--permission-mode", "bypassPermissions", *args, "-p", prompt)

def sessdir(tag):
    return ROOT + "/" + tag + "-sessions"

# ---- AC-1a：--resume 續接 user→assistant 純文字會話，再送新 prompt
c = Case("1a", script([]), env={"OMMD_SESSIONS_DIR": sessdir("1a")})
run_sess(c, SID1, "first-D077")
n1 = len(c.reqs)
run_sess(c, SID1, "second-D077", resume=True)
last = c.reqs[-1]["req"] if c.reqs else {}
rs = roles(last)
check("AC-1a", c.rc == 0 and n1 == 1 and rs == ["user", "assistant", "user"],
      "--resume 後請求 messages 角色序列=%s（應為 user,assistant,user）；第一次執行請求數=%d；rc=%s" % (",".join(rs), n1, c.rc))

# ---- AC-1b：同一 session 的互動模式第 2 回合
c = Case("1b", script([]), env={"OMMD_SESSIONS_DIR": sessdir("1b")})
c.tui("--permission-mode", "bypassPermissions", "--session-id", SID2)
ready = c.wait(PROMPT)
time.sleep(0.5)
c.key("first-D077")
c.wait(r"STUB-DONE", 40)
time.sleep(1.0)
c.key("second-D077")
got2 = c.wait(r"(?s)STUB-DONE.*STUB-DONE", 40)
time.sleep(0.5)
rs_last = roles(c.reqs[-1]["req"]) if c.reqs else []
check("AC-1b", ready and got2 and len(c.reqs) >= 2 and rs_last == ["user", "assistant", "user"],
      "互動第 2 回合：請求數=%d；最後一筆 messages 角色序列=%s（應為 user,assistant,user）；畫面兩次 STUB-DONE=%s" % (len(c.reqs), ",".join(rs_last), got2))

# ---- AC-2：含工具的歷史 user→assistant tool_use→user tool_result→assistant 文字→user
c = Case("2", script([("bash", {"command": "echo tool-out-D077"})]), env={"OMMD_SESSIONS_DIR": sessdir("2")})
run_sess(c, SID1, "use-tool-D077")
run_sess(c, SID1, "after-tool-D077", resume=True)
msgs = c.reqs[-1]["req"]["messages"] if c.reqs else []
rs2 = [m.get("role") for m in msgs]
want = ["user", "assistant", "user", "assistant", "user"]
tu_ids = [b.get("id") for b in blocks(msgs[1]) if b.get("type") == "tool_use"] if len(msgs) > 1 else []
tr_ids = [b.get("tool_use_id") for b in blocks(msgs[2]) if b.get("type") == "tool_result"] if len(msgs) > 2 else []
text3 = " ".join(b.get("text", "") for b in blocks(msgs[3]) if b.get("type") == "text") if len(msgs) > 3 else ""
text2 = " ".join(b.get("text", "") for b in blocks(msgs[2]) if b.get("type") == "text") if len(msgs) > 2 else ""
pair_ok = bool(tu_ids) and tr_ids == tu_ids
check("AC-2", rs2 == want and pair_ok and "STUB-DONE" in text3 and "STUB-DONE" not in text2,
      "工具歷史：角色序列=%s（應為 %s）；tool_use id=%s、tool_result tool_use_id=%s 配對=%s；assistant 文字在 assistant 訊息=%s、未併入 user 訊息=%s"
      % (",".join(rs2), ",".join(want), tu_ids, tr_ids, pair_ok, "STUB-DONE" in text3, "STUB-DONE" not in text2))

# ---- AC-2 moda 路徑：agent-prompt → ModaModel → POST /chat/completions（獨立 stub，記錄每筆請求）
import threading, http.server
MREQ = []
MLOCK = threading.Lock()
def fn_name(t):
    return (t.get("function") or {}).get("name") or t.get("name") or ""
class MH(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass
    def _send(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self._send({"object": "list", "data": [{"id": "moda", "object": "model"}]})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        req = json.loads(raw)
        with MLOCK:
            MREQ.append({"path": self.path, "req": req})
        msgs = req.get("messages") or []
        names = [fn_name(t) for t in req.get("tools") or []]
        n = sum(1 for m in msgs if m.get("role") == "tool")
        if n < 2 and "read" in names:
            cid = "call_d077_%s" % ("A" if n == 0 else "B")
            msg = {"role": "assistant", "content": "ASSIST-%s-D077" % ("A" if n == 0 else "B"), "tool_calls": [{"id": cid, "type": "function",
                   "function": {"name": "read", "arguments": json.dumps({"path": os.environ["D077_READ_PATH"]})}}]}
            fr = "tool_calls"
        else:
            msg = {"role": "assistant", "content": "FINAL-D077"}; fr = "stop"
        self._send({"id": "cmpl-d077", "object": "chat.completion", "model": "moda",
                    "choices": [{"index": 0, "message": msg, "finish_reason": fr}],
                    "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}})
MS = http.server.ThreadingHTTPServer(("127.0.0.1", 0), MH)
MS.daemon_threads = True
threading.Thread(target=MS.serve_forever, daemon=True).start()
MURL = "http://127.0.0.1:%d" % MS.server_address[1]
cm = Case("2moda", script([]), env={"OMMD_BASE_URL": MURL, "OMMD_MODEL": "moda"})
put(cm.proj + "/d077.txt", "D077-FILE-CONTENT\n")
os.environ["D077_READ_PATH"] = cm.proj + "/d077.txt"
cm.env["D077_READ_PATH"] = cm.proj + "/d077.txt"
cm.run("agent-prompt", "general-purpose", "moda-d077-probe")
posts = [r["req"] for r in MREQ if r["path"].rstrip("/").endswith("/chat/completions")]
def mroles(req):
    return [m.get("role") for m in req.get("messages") or []]
def mpairs(req):
    ids = [t.get("id") for m in req.get("messages") or [] for t in (m.get("tool_calls") or [])]
    tids = [m.get("tool_call_id") for m in req.get("messages") or [] if m.get("role") == "tool"]
    return ids, tids
last = posts[-1] if posts else {"messages": []}
ms = last.get("messages") or []
body = [m for m in ms if m.get("role") != "system"]
rs_m = [m.get("role") for m in body]
ids_m, tids_m = mpairs(last)
a_txt = [m.get("content") for m in body if m.get("role") == "assistant"]
u_txt = " ".join(str(m.get("content")) for m in body if m.get("role") == "user")
seq_ok = rs_m == ["user", "assistant", "tool", "assistant", "tool"]
pair_m = bool(ids_m) and tids_m == ids_m
text_ok = "ASSIST-B-D077" in a_txt and "ASSIST-A-D077" in a_txt and "ASSIST" not in u_txt
check("AC-2-moda", cm.rc == 0 and len(posts) == 3 and seq_ok and pair_m and text_ok,
      "moda 路徑（agent-prompt，/chat/completions）：請求數=%d（應3）；最後請求角色序列=%s（應 user,assistant,tool,assistant,tool，system 已略）；tool_calls id=%s、tool_call_id=%s 配對=%s；assistant 文字在 assistant 訊息=%s、未併入 user 訊息=%s；rc=%s"
      % (len(posts), ",".join(rs_m), ids_m, tids_m, pair_m, text_ok, "ASSIST" not in u_txt, cm.rc))
skip("AC-3","CI 判定，非黑箱：cargo test --workspace 由 CI 執行。原始碼證據：rg -n 'd077_history_roles' oh-my-moda/crates/oh-my-moda-model/tests oh-my-moda/crates/oh-my-moda-agent/tests")
finish()
PY

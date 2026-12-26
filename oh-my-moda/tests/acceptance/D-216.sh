#!/usr/bin/env bash
# 驗收腳本 D-216（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-315-interactive-style.md；AC-315-14、15，FR-315-10、11）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 60 秒（情境平行執行）。
# 假端點在本檔內實作（SSE、工具呼叫、子代理延遲、HTTP 錯誤回應）；畫面以 tmux capture-pane 還原。
# 判讀腳本 ommd_screen.py 的新舊格式：新格式用本輪實測畫面；舊格式用 scripts/tests/fixtures/ommd-screen/rc3-*.txt（repo 內既有的舊版真實擷取）。
# 「2 agents」：本版 Agent 工具呼叫依序執行、巢狀 Agent 不計入模式列，無法在黑箱中讓兩個 agent 同時存在；本腳本不判定，記為 SKIP（驗收檔說明）。
set -u; SB=$(realpath "${1:?沙盒}") || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
export HOME="$SB/D-216-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
JUDGE=/home/ubuntu/Workspace/oh-my-moda/scripts/py/ommd_screen.py
FIX=/home/ubuntu/Workspace/oh-my-moda/scripts/tests/fixtures/ommd-screen
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-216 "$JUDGE" "$FIX" <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *                 # Case、check、info、finish、par、PROMPT、ROOT、re、time、json、threading、http、subprocess
JUDGE, FIX = sys.argv[5], sys.argv[6]

# ---- 假端點 ----
ANS = {}                             # tag → 函式(請求) → 動作：("text", s)｜("tool", [(工具, 參數)…])｜("sub", 秒)｜("err", 狀態碼, 位元組, 內容型別)

class H(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.0"
    def log_message(self, *a):
        pass
    def do_GET(self):
        b = json.dumps({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False}).encode()
        self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers()
        self.wfile.write(b)
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0) or 0) or b"{}")
        tag = self.path.split("/")[1]
        act = ANS[tag](req)
        if act[0] == "sub":                                   # 子代理的請求：延遲，讓 agent 在畫面上保持執行中
            time.sleep(act[1]); act = ("text", "SUB-DONE")
        if act[0] == "err":
            self.send_response(act[1]); self.send_header("content-type", act[3]); self.send_header("content-length", str(len(act[2]))); self.end_headers()
            self.wfile.write(act[2]); return
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        def w(e, d):
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode()); self.wfile.flush()
        base = {"id": "msg_1", "type": "message", "role": "assistant", "model": "moda", "stop_sequence": None, "content": [], "stop_reason": None, "usage": {"input_tokens": 1, "output_tokens": 0}}
        try:
            w("message_start", {"message": base})
            if act[0] == "tool":
                for ix, (nm, inp) in enumerate(act[1]):
                    w("content_block_start", {"index": ix, "content_block": {"type": "tool_use", "id": "toolu_%d_%d" % (time.time_ns(), ix), "name": nm, "input": {}}})
                    w("content_block_delta", {"index": ix, "delta": {"type": "input_json_delta", "partial_json": json.dumps(inp)}})
                    w("content_block_stop", {"index": ix})
                stop = "tool_use"
            else:
                w("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}})
                w("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": act[1]}})
                w("content_block_stop", {"index": 0}); stop = "end_turn"
            w("message_delta", {"delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}})
            w("message_stop", {})
        except (BrokenPipeError, ConnectionResetError):
            pass

SRV = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
SRV.daemon_threads = True
threading.Thread(target=SRV.serve_forever, daemon=True).start()
MU = "http://127.0.0.1:%d" % SRV.server_address[1]

def nres(req):
    return sum(1 for m in req["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result")

def last_text(req):
    m = req["messages"][-1]
    c = m.get("content")
    if isinstance(c, str):
        return c
    return " ".join(b.get("text", "") for b in c or [] if isinstance(b, dict) and b.get("type") == "text")

def steps(items, sub=None):
    def f(req):
        t = last_text(req)
        if sub and "QA-SUB" in t:
            return ("sub", sub)
        n = nres(req)
        return items[n] if n < len(items) else ("text", "STUB-DONE")
    return f

AG = lambda p: ("Agent", {"description": "qa sub", "prompt": p, "subagent_type": "general-purpose"})
ANS["idle"] = steps([])
ANS["work"] = steps([("tool", [("bash", {"command": "sleep 6; echo QA-WORK", "description": "qa"})])])
ANS["ag1"] = steps([("tool", [AG("QA-SUB-A")])], sub=25)
ANS["appr"] = steps([("tool", [("write", {"path": "qa216-appr.txt", "content": "QA-APPR\n"})])])
J400 = json.dumps({"type": "error", "error": {"type": "invalid_request_error", "message": "QA-MSG-400 bad input"}}).encode()
ANS["e400"] = lambda req: ("err", 400, J400, "application/json")
RAW = ("QA-RAW-" + "r" * 250).encode()
ANS["eraw"] = lambda req: ("err", 400, RAW, "text/plain")   # 400 不重試；502 會依序重試 10 次，不用於本條
ANS["p400"] = lambda req: ("err", 400, J400, "application/json")

def mk(tag, *flags, go=True):
    c = Case(tag, endpoint=False, env={"OMMD_BASE_URL": MU + "/" + tag, "OMMD_API_KEY": "qa-fake", "OMMD_TRUST_WORKSPACE": "1"})
    c.tui(*flags)
    c.ready = c.wait(r"Type /help for available commands\.", 40) and c.wait(PROMPT, 20)
    time.sleep(0.5)
    if c.ready and go:
        c.key("go")
    return c

def mode_row(c):
    rows = [x.rstrip() for x in c.screen().splitlines() if re.search(r"shift\+tab to cycle", x)]
    return rows[-1] if rows else ""

def judge(text):
    p = subprocess.run(["python3", "-I", JUDGE, "status"], input=text.encode(), stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=30)
    return p.stdout.decode().strip()

RES = {}
def job(name, fn):
    try:
        RES[name] = fn()
    except Exception as e:
        RES[name] = {"exc": repr(e)}

def j_idle():
    c = mk("idle", go=False)
    start = mode_row(c); start_screen = c.screen()
    c.key("go"); c.wait("STUB-DONE", 30); time.sleep(1.5)
    return {"c": c, "start": start, "start_status": judge(start_screen), "after": mode_row(c), "after_status": judge(c.screen())}

def j_work():
    c = mk("work"); c.wait(r"QA-WORK|esc to interrupt", 15); time.sleep(0.5)
    w = mode_row(c); ws = judge(c.screen())
    c.wait("STUB-DONE", 30); time.sleep(1)
    return {"c": c, "work": w, "work_status": ws}

def j_ag1():
    c = mk("ag1"); c.wait(r"1 agent", 20); time.sleep(0.5)
    a = mode_row(c)
    c.wait("STUB-DONE", 60); time.sleep(1)
    return {"c": c, "ag": a, "ag_end": mode_row(c)}

def j_appr():
    c = mk("appr", "--permission-mode", "default")
    got = c.wait(r"Allow this action\?", 25); time.sleep(0.5)
    scr = c.screen()
    st = judge(scr)
    c.key("n")
    c.wait("STUB-DONE", 30); time.sleep(1)
    return {"c": c, "appr": got, "appr_status": st}

def j_e400():
    c = mk("e400")
    c.wait(r"API Error", 30); time.sleep(1)
    return {"c": c}

def j_eraw():
    c = mk("eraw")
    c.wait(r"API Error", 30); time.sleep(1)
    return {"c": c}

def j_p400():
    c = Case("p400", endpoint=False, env={"OMMD_BASE_URL": MU + "/p400", "OMMD_API_KEY": "qa-fake"})
    c.run("-p", "go")
    return {"c": c}

par([lambda k=k, f=f: job(k, f) for k, f in [("idle", j_idle), ("work", j_work), ("ag1", j_ag1), ("appr", j_appr), ("e400", j_e400), ("eraw", j_eraw), ("p400", j_p400)]], 7)

# ---- AC-315-14：模式列 ----
I = RES["idle"]; W = RES["work"]; A = RES["ag1"]; P = RES["appr"]
def bad(name):
    return "exc" in RES[name]

ok_idle = not bad("idle") and "esc to interrupt" not in I["start"] and "agent" not in I["start"] and "esc to interrupt" not in I["after"] and "agent" not in I["after"] and I["start"] != ""
check("14-1", ok_idle, "閒置（啟動後）模式列 %r；送出 go 並回合結束後 %r（應沒有 esc to interrupt 與 agent）" % (I.get("start", I.get("exc")), I.get("after")))

ok_work = not bad("work") and "esc to interrupt" in W["work"] and " agent" not in W["work"]
check("14-2", ok_work, "工作中模式列 %r（應有 esc to interrupt）" % W.get("work", W.get("exc")))

ok_one = not bad("ag1") and re.search(r"· 1 agent(?!s)", A["ag"]) is not None
check("14-3", ok_one, "1 個背景 agent 執行中的模式列 %r（應為 1 agent，無複數）" % A.get("ag", A.get("exc")))
info("14-4", "2 agents 未判定：本版 Agent 工具呼叫依序執行，巢狀 Agent 不計入模式列；黑箱無法同時產生兩個 agent")
print("SKIP 14-4 無法在黑箱中產生兩個同時執行的 agent；格式以原始碼判定（render.rs fixed_bottom_status）", flush=True)

# ommd_screen.py status：新格式（本輪實測）與舊格式（repo 內既有真實擷取）
st_new = {"idle": I["start_status"], "idle_after": I["after_status"], "working": W["work_status"], "blocked": P.get("appr_status")}
old = {k: judge(open(os.path.join(FIX, f), encoding="utf-8").read()) for k, f in [("idle", "rc3-idle.txt"), ("working", "rc3-working.txt"), ("blocked", "rc3-blocked.txt")]}
ok_judge_new = st_new["idle"] == "idle" and st_new["idle_after"] == "idle" and st_new["working"] == "working" and st_new["blocked"] == "blocked"
ok_judge_old = old == {"idle": "idle", "working": "working", "blocked": "blocked"}
check("14-5", (not bad("appr")) and ok_judge_new, "ommd_screen.py status（新格式）：閒置=%s、閒置（回合後）=%s、工作中=%s、等待核准=%s（應 idle／idle／working／blocked；核准詢問出現=%s）" % (st_new["idle"], st_new["idle_after"], st_new["working"], st_new["blocked"], P.get("appr")))
check("14-6", ok_judge_old, "ommd_screen.py status（舊格式，repo 既有擷取 rc3-*）：%s（應 idle／working／blocked）" % old)

# ---- AC-315-15：API 錯誤 ----
e = RES["e400"]
if "exc" in e:
    check("15-1", False, "驅動例外：%s" % e["exc"])
else:
    scr = e["c"].screen()
    lines = [x.strip() for x in scr.splitlines()]
    line = [x for x in lines if "API Error" in x]
    check("15-1", bool(line) and any(re.search(r"API Error: 400 QA-MSG-400 bad input", x) for x in lines) and '"type"' not in scr and '{"type"' not in scr,
          "HTTP 400 與 error.message：顯示 %s；畫面含 JSON=%s" % (line[:2], '"type"' in scr or "{" in "".join(line)))

r = RES["eraw"]
if "exc" in r:
    check("15-2", False, "驅動例外：%s" % r["exc"])
else:
    scr = r["c"].screen()
    norm = re.sub(r"\s", "", scr)
    want200 = "QA-RAW-" + "r" * 193                          # 回應前 200 字元
    ok = ("APIError:400" + want200) in norm and ("APIError:400" + "QA-RAW-" + "r" * 194) not in norm
    check("15-2", ok, "非 JSON 回應（HTTP 400，純文字 258 字元）：畫面含 'API Error: 400' 加前 200 字元=%s；多於 200 字元=%s；相關列 %s" % (ok, ("APIError:400" + "QA-RAW-" + "r" * 194) in norm, [x.rstrip()[:130] for x in scr.splitlines() if "API" in x or "QA-RAW" in x or "400" in x][:6]))

p = RES["p400"]
if "exc" in p:
    check("15-3", False, "驅動例外：%s" % p["exc"])
else:
    c = p["c"]
    sys_out = c.out + "\n" + c.err
    # -p 的輸出與改動前相同：無改動前的基準執行檔，本腳本只記錄觀察值
    info("15-3", "-p 觀察值（rc=%s）stdout=%r stderr=%r" % (c.rc, c.out[:300], c.err[:300]))
    print("SKIP 15-3 原始碼證據，未黑箱：無改動前的基準執行檔；觀察值見上一行", flush=True)
finish()
PY

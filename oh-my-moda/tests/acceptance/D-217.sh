#!/usr/bin/env bash
# 驗收腳本 D-217（依據 backlog D-217 Notes 與 handoff/D-217-swe-20262335.md「驗收」L1～L6；無 REQ 編號）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 2 分鐘（50 次競爭情境平行執行）。
# 假端點在本檔內實作（SSE、工具呼叫、串流延遲、連線中斷）；畫面以 tmux capture-pane 還原；判定以 stub 收到的「下一個請求內容」為準。
# 不在本腳本判定：L5（既有 cargo 測試，CI build-test 驗）、L3（AC-316 PTY 單元測試，CI 驗）、真實端點是否拒絕缺少 tool_result 的請求（本機無真實金鑰）、非串流與 OpenAI 相容路徑（僅經 agent-prompt 子命令）。
set -u; SB=$(realpath "${1:?沙盒}") || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
export HOME="$SB/D-217-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-217 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *                 # Case、check、info、finish、par、PROMPT、ROOT、re、time、json、threading、http
import glob, hashlib

NOTE_TOOL = "[Request interrupted by user for tool use]"
NOTE_PLAIN = "[Request interrupted by user]"
LF = ["[%02d]abcdefg\n" % k for k in range(40)]     # 每段 12 字，每 0.5 秒一段

# ---- 假端點 ----
ROUTE = {}      # tag → 函式(請求) → ("tool", [(工具, 參數)…])｜("text", 文字)｜("stream", 段落, 斷線秒數或 None, 開始時間)
REQS = {}       # tag → [請求…]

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
        with LOCK:
            REQS.setdefault(tag, []).append(req)
        act = ROUTE[tag](req)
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
            elif act[0] == "stream":
                w("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}})
                for ch in act[1]:
                    if act[2] is not None and time.time() - act[3] >= act[2]:
                        return                                   # 不送 message_stop，直接斷線
                    w("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": ch}}); time.sleep(0.5)
                w("content_block_stop", {"index": 0}); stop = "end_turn"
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

def typed(req):
    """最後一則使用者訊息中，使用者實際輸入的最後一段文字（略過中斷說明）。"""
    c = req["messages"][-1].get("content")
    if isinstance(c, str):
        return c
    ts = [b.get("text", "") for b in c or [] if isinstance(b, dict) and b.get("type") == "text" and not b.get("text", "").startswith("[Request interrupted")]
    return ts[-1] if ts else ""

def go_or(tool_list):
    def f(req):
        t = typed(req)
        if t.startswith("go"):
            return ("tool", tool_list)
        return ("text", "NEXT-OK")
    return f

def stream_route(cut):
    def f(req):
        t = typed(req)
        if t.startswith("go"):
            return ("stream", LF, cut, time.time())         # cut＝第幾秒斷線；None＝不斷線
        return ("text", "NEXT-OK")
    return f

BASHX = lambda cmd: ("bash", {"command": cmd, "description": "qa"})
ROUTE["esc"] = go_or([BASHX("sleep 8; echo QA-SLEEP")])
ROUTE["ask"] = go_or([("write", {"path": "qa217-ask.txt", "content": "QA-ASK\n"})])
ROUTE["stream"] = stream_route(None)
ROUTE["cut"] = stream_route(5)
ROUTE["three1"] = go_or([BASHX("sleep 8; echo QA-A1"), BASHX("echo QA-B1"), BASHX("echo QA-C1")])
ROUTE["three2"] = go_or([BASHX("echo QA-A2"), BASHX("sleep 8; echo QA-B2"), BASHX("echo QA-C2")])
ROUTE["queue"] = go_or([BASHX("sleep 8; echo QA-Q")])
ROUTE["ten"] = go_or([BASHX("sleep 8; echo QA-TEN")])
ROUTE["resume"] = go_or([BASHX("sleep 8; echo QA-SLEEP")])
ROUTE["legacy"] = go_or([])
ROUTE["race"] = go_or([("write", {"path": "qa217-race-%s.txt" % k, "content": "QA\n"}) for k in ("a", "b", "c")])
for i in range(50):
    ROUTE["race%02d" % i] = ROUTE["race"]

ASK = r"Do you want to [^\n]*\?[\s\S]*?\d\. No\b"   # 核准選單（REQ-316 FR-316-08）
ASKQ = r"Do you want to [^\n]*\?"

def mk(tag, *flags, extra=None):
    c = Case(tag, endpoint=False, env=dict({"OMMD_BASE_URL": MU + "/" + tag, "OMMD_API_KEY": "qa-fake", "OMMD_TRUST_WORKSPACE": "1"}, **(extra or {})))
    c.tui(*flags)
    c.ready = c.wait(r"Type /help for available commands\.", 40) and c.wait(PROMPT, 20)
    time.sleep(0.5)
    return c

def msgs(tag, i=-1):
    return REQS[tag][i]["messages"] if REQS.get(tag) and len(REQS[tag]) >= abs(i) else []

def texts_of(m):
    c = m.get("content")
    if isinstance(c, str):
        return [c]
    return [b.get("text", "") for b in c or [] if isinstance(b, dict) and b.get("type") == "text"]

def results_of(m):
    c = m.get("content")
    return [b for b in c or [] if isinstance(b, dict) and b.get("type") == "tool_result"] if isinstance(c, list) else []

def uses_of(m):
    c = m.get("content")
    return [b for b in c or [] if isinstance(b, dict) and b.get("type") == "tool_use"] if isinstance(c, list) else []

def count_text(ms, s):
    return sum(1 for m in ms for t in texts_of(m) if t == s)

def all_text(ms):
    return "\n".join(t for m in ms for t in texts_of(m)) + "\n" + "\n".join(json.dumps(b, ensure_ascii=False) for m in ms for b in (m.get("content") if isinstance(m.get("content"), list) else []))

def paired(ms):
    """每個 assistant 的 tool_use 都在下一則 user 訊息中有同 id 的 tool_result；回傳 (是否成立, 說明)。"""
    bad = []
    for k, m in enumerate(ms):
        us = uses_of(m)
        if not us:
            continue
        nxt = ms[k + 1] if k + 1 < len(ms) else {}
        got = {b.get("tool_use_id") for b in results_of(nxt)}
        for u in us:
            if u["id"] not in got:
                bad.append(u["id"])
    return (not bad), bad

def result_text(ms, tid):
    for m in ms:
        for b in results_of(m):
            if b.get("tool_use_id") == tid:
                return b.get("content"), b.get("is_error")
    return None, None

def run_turn(c, tag, interrupt, at=3.0, key="next", wait_key="NEXT-OK"):
    c.key("go")
    time.sleep(at)
    if interrupt == "esc":
        c.tm("send-keys", "-t", c.tag, "Escape")
    elif interrupt == "ctrlc":
        c.tm("send-keys", "-t", c.tag, "C-c")
    c.wait(r"Interrupted|interrupted|Error", 25)
    time.sleep(1)
    c.key(key)
    c.wait(wait_key, 40)
    time.sleep(1)

R = {}
def job(name, fn):
    try:
        R[name] = fn()
    except Exception as e:
        R[name] = {"exc": repr(e)}

def j_esc():
    c = mk("esc"); run_turn(c, "esc", "esc"); return {"c": c}

def j_ask():
    c = mk("ask", "--permission-mode", "default")
    c.key("go"); c.wait(ASK, 25); time.sleep(0.5)
    c.tm("send-keys", "-t", c.tag, "C-c")
    c.wait(r"Interrupted|interrupted", 25); time.sleep(1)
    c.key("next"); c.wait("NEXT-OK", 40); time.sleep(1)
    return {"c": c}

def j_stream():
    c = mk("stream"); run_turn(c, "stream", "esc", at=3.0); return {"c": c}

def j_three1():
    c = mk("three1"); run_turn(c, "three1", "esc", at=3.0); return {"c": c}

def j_three2():
    c = mk("three2"); run_turn(c, "three2", "esc", at=5.5); return {"c": c}

def j_cut():
    # 每次請求都斷線；斷線會自動重試（D-106、D-109；REQ-168），設重試 1 次，等原請求與重試都斷線後再送 next
    c = mk("cut", extra={"CLAUDE_CODE_MAX_RETRIES": "1"}); c.key("go")
    end = time.time() + 30
    while time.time() < end and len(REQS.get("cut", [])) < 2: time.sleep(0.2)
    time.sleep(8)          # 重試的串流在第 5 秒斷線
    c.key("next"); c.wait("NEXT-OK", 40); time.sleep(1)
    return {"c": c}

def j_queue():
    c = mk("queue"); c.key("go"); time.sleep(3)
    c.key("QUEUED-1")                       # 工具執行中送出，進入排隊
    time.sleep(1.5)
    c.tm("send-keys", "-t", c.tag, "Escape")
    c.wait("QUEUED-1", 40); time.sleep(1.5)
    return {"c": c}

def j_ten():
    c = mk("ten")
    for k in range(10):
        c.key("go"); time.sleep(2.5)
        c.tm("send-keys", "-t", c.tag, "Escape")
        end = time.time() + 25
        while time.time() < end and len(re.findall(r"Interrupted", c.screen())) < k + 1:
            time.sleep(0.2)
        time.sleep(1)
    c.key("next"); c.wait("NEXT-OK", 40); time.sleep(1)
    return {"c": c}

def j_resume():
    c = mk("resume"); run_turn(c, "resume", "esc", at=3.0)
    sess = glob.glob(os.path.join(c.home, ".moda", "sessions", "*.messages.jsonl"))
    sid = os.path.basename(sess[0])[:-len(".messages.jsonl")] if sess else None
    before = len(REQS.get("resume", []))
    rc = c.run("-p", "again", "--resume", sid) if sid else None
    return {"c": c, "sid": sid, "rc": rc.rc if rc else None, "out": rc.out if rc else "", "err": rc.err if rc else "", "before": before}

def j_legacy():
    c = Case("legacy", endpoint=False, env={"OMMD_BASE_URL": MU + "/legacy", "OMMD_API_KEY": "qa-fake", "OMMD_TRUST_WORKSPACE": "1"})
    sdir = os.path.join(c.home, ".moda", "sessions"); os.makedirs(sdir, exist_ok=True)
    sid = "00000000-0000-4000-8000-0000000d217a"
    lines = [{"type": "user", "text": "go"},
             {"stop_reason": "tool_use", "text": "", "tool_calls": [{"arguments": {"command": "sleep 8; echo QA-OLD", "description": "qa"}, "id": "toolu_legacy_1", "name": "bash"}], "type": "assistant", "usage": {"cache_creation_input_tokens": 0, "cache_read_input_tokens": 0, "input_tokens": 1, "output_tokens": 1}},
             {"type": "user", "text": "next"}]
    with open(os.path.join(sdir, sid + ".messages.jsonl"), "w", encoding="utf-8") as f:
        f.write("".join(json.dumps(x, ensure_ascii=False) + "\n" for x in lines))
    meta = os.path.join(sdir, sid + ".json")
    with open(meta, "w", encoding="utf-8") as f:
        json.dump({"id": sid, "created_unix": 1798221602, "last_used_unix": 1798221602, "runs": 1, "pr": None, "name": None, "cwd": c.proj, "task": None}, f)
    fp = os.path.join(sdir, sid + ".messages.jsonl")
    orig = open(fp, "rb").read()
    rc = c.run("-p", "again", "--resume", sid)
    info("L2-b", "resume 輸出 rc=%s stdout=%r stderr=%r" % (rc.rc, rc.out[:200], rc.err[:300]))
    after = open(fp, "rb").read()
    return {"c": c, "rc": rc.rc, "out": rc.out, "err": rc.err, "prefix_kept": after.startswith(orig), "sid": sid}

def j_race(tag):
    def f():
        c = mk(tag, "--permission-mode", "default")
        c.key("go")
        ok = c.wait(ASK, 25)
        time.sleep(0.3)
        before = len(re.findall(ASKQ, c.screen()))
        c.tm("send-keys", "-t", c.tag, "Escape")
        time.sleep(3)
        s = c.screen()
        # 回答後選單從畫面移除（REQ-316 FR-316-08）：按 Esc 前恰 1 個詢問，之後 0 個（不得出現下一個詢問）
        return {"c": c, "ask": ok, "asks": before, "left": len(re.findall(ASKQ, s)), "req": len(REQS.get(tag, [])), "files": [x for x in os.listdir(c.proj) if x.startswith("qa217-race")]}
    return f

par([lambda k=k, f=f: job(k, f) for k, f in [("esc", j_esc), ("ask", j_ask), ("stream", j_stream), ("three1", j_three1), ("three2", j_three2), ("cut", j_cut), ("queue", j_queue), ("ten", j_ten), ("resume", j_resume), ("legacy", j_legacy)]], 5)

# ---- L1：中斷後的歷史（下一個請求內容）----
def last_req(tag):
    return REQS.get(tag, [])[-1]["messages"] if REQS.get(tag) else []

# L1a 執行中按 Esc
ms = last_req("esc")
okp, badp = paired(ms)
tid = next((u["id"] for m in ms for u in uses_of(m)), "")
res, err = result_text(ms, tid)
n_tool = count_text(ms, NOTE_TOOL); n_plain = count_text(ms, NOTE_PLAIN)
order_ok = any(texts_of(m) and texts_of(m)[-1] == "next" for m in ms[-1:]) and n_tool == 1
check("L1-a", "exc" not in R["esc"] and okp and bool(res) and bool(err) and "Interrupted" in str(res) and n_tool == 1 and n_plain == 0 and order_ok,
      "執行中按 Esc：下一個請求每個 tool_use 都有同 id tool_result=%s（缺 %s）；結果 is_error=%s、內容 %s；中斷說明（工具）出現 %d 次、（一般）%d 次；「next」接在說明之後=%s" % (okp, badp, err, str(res)[:110], n_tool, n_plain, order_ok))

# L1b 核准詢問時按 Ctrl+C
ms = last_req("ask")
okp, badp = paired(ms)
us = [u for m in ms for u in uses_of(m)]
rid = us[0]["id"] if us else ""
res, err = result_text(ms, rid)
fexists = os.path.exists(os.path.join(R["ask"]["c"].proj, "qa217-ask.txt")) if "c" in R["ask"] else None
check("L1-b", okp and bool(res) and count_text(ms, NOTE_TOOL) == 1 and fexists is False,
      "核准詢問時按 Ctrl+C：tool_use 有同 id 結果=%s；結果 is_error=%s、內容 %s；檔案未建立=%s；中斷說明（工具）出現 %d 次" % (okp, err, str(res)[:160], fexists is False, count_text(ms, NOTE_TOOL)))

# L1c 串流中按 Esc（串流：文字保留、不重複、一般中斷說明）
ms = last_req("stream")
partial = [t for m in ms if m.get("role") == "assistant" for t in texts_of(m)]
n00 = sum(t.count("[00]") for m in ms for t in texts_of(m))
kept = any("[00]" in t for t in partial)
for k_, m_ in enumerate(ms):
    info("L1-c", "訊息 %d role=%s 含[00]次數=%d 片段=%s" % (k_, m_.get("role"), json.dumps(m_, ensure_ascii=False).count("[00]"), json.dumps(m_, ensure_ascii=False)[:160]))
check("L1-c", kept and n00 == 1 and count_text(ms, NOTE_PLAIN) == 1 and count_text(ms, NOTE_TOOL) == 0,
      "串流中按 Esc：已收到的文字保留=%s；[00] 出現次數=%d（應為 1）；已收到的文字 %s…；一般中斷說明 %d 次、工具中斷說明 %d 次（應為 1、0）" % (kept, n00, [t for t in partial if t][:1][0][:60] if [t for t in partial if t] else None, count_text(ms, NOTE_PLAIN), count_text(ms, NOTE_TOOL)))

# L1d 一次三個呼叫，第一個中斷
ms = last_req("three1")
okp, badp = paired(ms)
us = [u["id"] for m in ms for u in uses_of(m)]
rs = [result_text(ms, i) for i in us]
first_int = rs and "Interrupted" in str(rs[0][0])
others_nx = len(rs) >= 3 and all("Interrupted" not in str(x[0]) for x in rs[1:3])
check("L1-d", okp and len(us) == 3 and first_int and others_nx and count_text(ms, NOTE_TOOL) == 1,
      "三個呼叫在第一個中斷：每個 tool_use 有同 id 結果=%s（缺 %s）；第 1 個結果含 Interrupted=%s；第 2、3 個結果 %s；工具中斷說明 %d 次" % (okp, badp, first_int, [str(x[0])[:80] for x in rs[1:3]], count_text(ms, NOTE_TOOL)))

# L1e 一次三個呼叫，第二個中斷（第一個保留原結果）
ms = last_req("three2")
okp, badp = paired(ms)
us = [u["id"] for m in ms for u in uses_of(m)]
rs = [result_text(ms, i) for i in us]
keep1 = len(rs) >= 1 and "QA-A2" in str(rs[0][0])
int2 = len(rs) >= 2 and "Interrupted" in str(rs[1][0])
not3 = len(rs) >= 3 and "Interrupted" not in str(rs[2][0])
check("L1-e", okp and len(us) == 3 and keep1 and int2 and not3 and count_text(ms, NOTE_TOOL) == 1,
      "三個呼叫在第二個中斷：每個 tool_use 有同 id 結果=%s（缺 %s）；已完成的第 1 個保留原結果=%s；第 2 個中斷=%s；第 3 個 %s；工具中斷說明 %d 次" % (okp, badp, keep1, int2, [str(x[0])[:80] for x in rs[2:3]], count_text(ms, NOTE_TOOL)))

# L1f 連線中斷（D-109 紅線）：放棄的文字不進歷史，且不加使用者中斷說明
ms = last_req("cut")
s_all = all_text(ms)
cut_ok = "NEXT-OK" in "\n".join(R["cut"]["c"].screen().splitlines()) if "c" in R["cut"] else False
info("L1-f", "cut 畫面末段：%s" % ("\n".join(R["cut"]["c"].screen().splitlines()[-12:]) if "c" in R["cut"] else R["cut"]))
check("L1-f", "[00]" not in s_all and count_text(ms, NOTE_PLAIN) == 0 and count_text(ms, NOTE_TOOL) == 0 and cut_ok,
      "連線中斷：放棄的文字不進下一個請求=%s（[00] 出現=%s）；使用者中斷說明 %d 次（應為 0）" % ("[00]" not in s_all, "[00]" in s_all, count_text(ms, NOTE_PLAIN) + count_text(ms, NOTE_TOOL)))

# L1g 排隊訊息在中斷後送出：順序 tool_result → 說明 → 排隊訊息
ms = last_req("queue")
um = [m for m in ms if m.get("role") == "user" and isinstance(m.get("content"), list)]
order = []
if um:
    for b in um[-1]["content"]:
        if isinstance(b, dict):
            if b.get("type") == "tool_result":
                order.append("result")
            elif b.get("type") == "text" and b.get("text") == NOTE_TOOL:
                order.append("note")
            elif b.get("type") == "text" and b.get("text") == "QUEUED-1":
                order.append("queued")
seq_ok = order == ["result", "note", "queued"]
check("L1-g", seq_ok and count_text(ms, NOTE_TOOL) == 1, "排隊訊息在中斷後送出：順序 %s（應為 result、note、queued）；工具中斷說明 %d 次" % (order, count_text(ms, NOTE_TOOL)))

# ---- L2：--resume 與舊會話 ----
rs_ = R["resume"]
if "exc" in rs_:
    check("L2-a", False, "驅動例外：%s" % rs_["exc"])
else:
    rq = REQS.get("resume", [])[-1]["messages"] if len(REQS.get("resume", [])) > rs_["before"] else []
    okp, badp = paired(rq)
    has_res = any(b.get("type") == "tool_result" for m in rq for b in (m.get("content") if isinstance(m.get("content"), list) else []))
    check("L2-a", rs_["rc"] == 0 and bool(rq) and okp and count_text(rq, NOTE_TOOL) == 1 and "again" in all_text(rq) and has_res,
          "中斷後以 --resume 再送一則訊息：rc=%s；請求完整（tool_use 皆有結果=%s）；說明 %d 次；含 again=%s（會話 %s）" % (rs_["rc"], okp, count_text(rq, NOTE_TOOL), "again" in all_text(rq), rs_["sid"]))

lg = R["legacy"]
if "exc" in lg:
    check("L2-b", False, "驅動例外：%s" % lg["exc"])
else:
    rq = REQS.get("legacy", [])[-1]["messages"] if REQS.get("legacy") else []
    okp, badp = paired(rq)
    synth = [b for m in rq for b in results_of(m) if b.get("tool_use_id") == "toolu_legacy_1"]
    check("L2-b", lg["rc"] == 0 and okp and bool(synth) and lg["prefix_kept"],
          "恢復缺結果的舊會話：rc=%s；tool_use 皆有結果=%s（缺 %s）；自動補上的結果 %s；舊檔原有內容保留（前綴不變）=%s" % (lg["rc"], okp, badp, [str(s.get("content"))[:80] for s in synth], lg["prefix_kept"]))

# ---- L4：競爭（三個呼叫在第一個詢問按 Esc，連跑 50 次）----
race_tags = ["race%02d" % i for i in range(50)]
RR = par([lambda t=t: j_race(t)() for t in race_tags], 5)
bad_race = []
for t, r_ in zip(race_tags, RR):
    if not (r_["ask"] and r_["asks"] == 1 and r_["left"] == 0 and r_["req"] == 1 and not r_["files"]):
        bad_race.append((t, r_["ask"], r_["asks"], r_["left"], r_["req"], r_["files"]))
check("L4", not bad_race, "三個呼叫在第一個詢問按 Esc，連跑 50 次：不合條件的次數 %d（條件：詢問出現、按 Esc 前詢問恰 1 個、之後沒有詢問、請求僅 1 次、無檔案被寫入）；範例 %s" % (len(bad_race), bad_race[:3]))

# ---- L6：中斷 10 次後仍可對話，每次中斷只有一則說明 ----
ms = last_req("ten")
okp, badp = paired(ms)
tu = sum(len(uses_of(m)) for m in ms); tr = sum(len(results_of(m)) for m in ms)
check("L6", okp and count_text(ms, NOTE_TOOL) == 10 and tu == tr and "NEXT-OK" in "\n".join(R["ten"]["c"].screen().splitlines()),
      "中斷 10 次後：tool_use %d、tool_result %d；說明 %d 次（應為 10）；tool_use 皆有結果=%s；對話仍可進行=%s" % (tu, tr, count_text(ms, NOTE_TOOL), okp, "NEXT-OK" in "\n".join(R["ten"]["c"].screen().splitlines())))

# ---- 不在本腳本判定（SKIP，附理由）----
print("SKIP L3 CI 驗：AC-316 PTY 單元測試（d218_prompt_escape.rs，CI build-test）；本腳本以 L1-b、L4 的黑箱情境涵蓋 Esc／Ctrl+C 中斷詢問", flush=True)
print("SKIP L5 CI 驗：既有 cargo 測試（d149、d180、d184、d089 等，CI build-test）；不在黑箱驗收範圍", flush=True)
print("SKIP 端點拒絕缺少 tool_result 的請求：本機無真實金鑰（環境限制）；已驗證送出的內容正確", flush=True)
print("SKIP 非串流與 OpenAI 相容路徑：互動中斷路徑只走串流 Anthropic 格式；非串流僅經 agent-prompt 子命令（環境限制，未覆蓋）", flush=True)
finish()
PY

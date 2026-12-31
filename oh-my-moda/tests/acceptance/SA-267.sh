#!/usr/bin/env bash
# 驗收腳本 SA-267（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-261-mcp-event-subscription.md；D-098）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# D-098（PR #1075）後：訂閱由模型透過內建工具 McpEvents 發起，訂閱後以 notifications/events/event 通知送回主對話；
# 不再於 stderr 自動印 MCP ev267：事件，也不送 resources/subscribe；-p 單次執行不提供 McpEvents。
# 假 MCP 伺服器用 crates/.../tests/fixtures/d098_subscribe_server.py（server/discover、events/list、events/stream、.push 控制推送），不自編。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
command -v python3 >/dev/null || { echo "需要 python3"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # 沒有信任資料夾時，互動模式停在信任詢問，不會連線 MCP
export OMMD_MODEL=moda   # D-064 起未設模型不送請求；stub /v1/models 回 moda
export HOME="$SB/SA-267-home"; mkdir -p "$HOME" || exit 2
ROOT="$SB/acc-sa267-$(date +%H%M%S)-$$"; mkdir -p "$ROOT/tools" || exit 2
FIX=/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-mcp/tests/fixtures
cp "$FIX/d098_subscribe_server.py" "$ROOT/tools/srv.py"

KEY="sa267-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
SP=""; trap '[ -n "$SP" ] && kill $SP 2>/dev/null' EXIT

# newcase <名> <使用者 settings JSON> <專案 settings JSON 或空> <ENV KEY=VALUE …>
newcase() {
  [ -n "$SP" ] && kill $SP 2>/dev/null
  local name=$1 usr=$2 proj=$3; shift 3
  C="$ROOT/$name"; mkdir -p "$C/proj" "$SB/SA-267-home/$name/.ommd"
  export HOME="$SB/SA-267-home/$name"
  [ -n "$usr" ] && printf '%s\n' "$usr" > "$HOME/.ommd/settings.json"
  [ -n "$proj" ] && { mkdir -p "$C/proj/.claude"; printf '%s\n' "$proj" > "$C/proj/.claude/settings.json"; }
  : > "$C/stub.log"; : > "$C/rx.log"; : > "$C/screen.txt"; : > "$C/stderr"; : > "$C/stdout"
  jq -nc --arg s "$ROOT/tools/srv.py" --arg l "$C/rx.log" '{mcpServers:{ev:{type:"stdio",command:"python3",args:["-I",$s,$l]}}}' > "$C/mcp.json"
  timeout 300 python3 -I "$ROOT/tools/stub.py" "$C/port" "$C/stub.log" & SP=$!
  for _ in $(seq 1 50); do [ -s "$C/port" ] && break; sleep 0.2; done
  export OMMD_BASE_URL="http://127.0.0.1:$(cat "$C/port")" OMMD_API_KEY="$KEY"
  [ $# -gt 0 ] && export "$@"
}

# runpty <步驟> [ommd 參數…]
runpty() { local steps=$1; shift; (cd "$C/proj" && STEPS="$steps" timeout 110 python3 -I "$ROOT/tools/pty.py" 100 "$BIN" --interactive "$@" --mcp-config "$C/mcp.json" | head -c 1000000 > "$C/screen.txt"); }

SUB() { grep -c '"events/stream"' "$C/rx.log" 2>/dev/null; }
RESUB() { grep -c '"resources/subscribe"' "$C/rx.log" 2>/dev/null; }
EVS() { grep -h 'MCP ev267:' "$C/stderr" "$C/stdout" "$C/screen.txt" 2>/dev/null | head -6 | paste -sd'|'; }
# 工具清單含 McpEvents 的請求數
MCP_EVENTS() { jq -r 'select(.tools|index("McpEvents")) | .n' "$C/stub.log" 2>/dev/null | wc -l; }
LISTED() { grep -c '"tools/list"' "$C/rx.log" 2>/dev/null; }
# McpEvents 的工具結果
RESULT() { jq -r '.tool_result[]?' "$C/stub.log" 2>/dev/null | head -1 | tr '\n' ' ' | cut -c1-300; }
DELIVERED() { jq -r 'select(.event) | .n' "$C/stub.log" 2>/dev/null | wc -l; }
ASKED() { grep -c 'Claude wants to subscribe to build.finished' "$C/screen.txt" 2>/dev/null; }
MISSED() { grep -c 'MISS' "$C/screen.txt" 2>/dev/null; }

# ==== Anthropic 模型 stub：最後一則使用者訊息含 SUBSCRIBE-NOW 時呼叫 McpEvents 訂閱，其餘回文字。
# 記錄每個請求的工具清單、McpEvents 的結果，以及有沒有送來的事件（EVENT-SENTINEL）。 ====
cat > "$ROOT/tools/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
CNT = [0]


class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def _stream(self, blocks, stop):
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        ms = {"type": "message_start", "message": {
            "id": "m", "type": "message", "role": "assistant", "model": "moda",
            "content": [], "stop_reason": None, "stop_sequence": None,
            "usage": {"input_tokens": 1, "output_tokens": 0}}}
        for e, d in [("message_start", ms),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": blocks[0]}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": blocks[1]}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)))
        n = CNT[0]; CNT[0] += 1
        msgs = req.get("messages") or []
        last = msgs[-1].get("content") if msgs else None
        blocks = last if isinstance(last, list) else [{"type": "text", "text": last or ""}]
        texts = " ".join(c.get("text", "") for c in blocks if c.get("type") == "text")
        results = [json.dumps(c.get("content"), ensure_ascii=False) for c in blocks if c.get("type") == "tool_result"]
        with open(LOG, "a") as f:
            f.write(json.dumps({"n": n, "tools": [x.get("name") for x in req.get("tools") or []],
                                "tool_result": results, "event": "EVENT-SENTINEL" in json.dumps(msgs)}, ensure_ascii=False) + "\n")
        if "SUBSCRIBE-NOW" in texts and not results:
            blk = {"type": "tool_use", "id": "ev1", "name": "McpEvents",
                   "input": {"server": "ev", "event": "build.finished",
                             "arguments": {"branch_filter": "main"},
                             "description": "builds of main"}}; stop = "tool_use"
        else:
            blk = {"type": "text", "text": "STUB-DONE"}; stop = "end_turn"
        if not req.get("stream"):
            return self._json({"id": "msg_%d" % n, "type": "message", "role": "assistant",
                               "model": req.get("model", "moda"), "content": [blk],
                               "stop_reason": stop, "stop_sequence": None,
                               "usage": {"input_tokens": 1, "output_tokens": 1}})
        if blk["type"] == "text":
            blocks = [{"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}]
        else:
            blocks = [dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}]
        self._stream(blocks, stop)


s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

# ==== PTY 驅動（參照 SA-203 / 舊 SA-267）====
cat > "$ROOT/tools/pty.py" <<'PY'
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, time
tmo, argv = sys.argv[1], sys.argv[2:]
m, s = pty.openpty()
fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
env = dict(os.environ, TERM="xterm-256color", COLUMNS="160", LINES="40")
p = subprocess.Popen(["timeout", tmo] + argv, stdin=s, stdout=s, stderr=s, close_fds=True, env=env, start_new_session=True)
os.close(s); fcntl.fcntl(m, fcntl.F_SETFL, os.O_NONBLOCK)
out = bytearray(); CAP = 1 << 20
def pump(dt):
    end = time.time() + dt
    while time.time() < end and len(out) < CAP:
        r, _, _ = select.select([m], [], [], 0.1)
        if r:
            try: d = os.read(m, 65536)
            except OSError: return False
            if not d: return False
            out.extend(d)
            if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
        if p.poll() is not None: return False
    return True
def clean(b): return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b\][^\x07]*\x07|\x1b[()][A-Z0-9]|\x1b[=>78]", "", b.decode("utf-8", "replace"))
def send(x): os.write(m, x.encode()); out.extend(("\n<<SEND %r>>\n" % x).encode())
for st in json.loads(os.environ["STEPS"]):
    if "send" in st: send(st["send"])
    elif "sleep" in st: pump(st["sleep"])
    elif "mark" in st: out.extend(("\n<<MARK %s>>\n" % st["mark"]).encode())
    elif "wait" in st:
        start = len(out); end = time.time() + st.get("t", 10); hit = False
        while time.time() < end:
            if not pump(0.3): break
            if re.search(st["wait"], clean(bytes(out[start:]))): hit = True; break
        out.extend(("\n<<WAIT %r %s>>\n" % (st["wait"], "HIT" if hit else "MISS")).encode())
    elif "file" in st:  # 等檔案出現符合的內容；期間照常讀畫面
        end = time.time() + st.get("t", 30); hit = False
        while time.time() < end and not hit:
            if not pump(0.2): break
            hit = os.path.exists(st["file"]) and re.search(st["has"], open(st["file"]).read()) is not None
        out.extend(("\n<<FILE %r %s>>\n" % (st["has"], "HIT" if hit else "MISS")).encode())
    elif "touch" in st: open(st["touch"], "w").close()
    elif "yn" in st:
        pos = 0; end = time.time() + st.get("t", 20); hit = False; asked = 0
        while time.time() < end:
            if not pump(0.3): break
            seg = clean(bytes(out[pos:]))
            if re.search(st["until"], seg): hit = True; break
            if re.search(r"Allow this action\?|Do you want to|❯ 1\. Yes|❯ 2\. No|Claude wants to subscribe", seg):
                pump(0.4); send(st["yn"]); pump(0.2); pos = len(out); asked += 1
        out.extend(("\n<<YN answered=%d until %s>>\n" % (asked, "HIT" if hit else "MISS")).encode())
pump(1)
try: os.killpg(p.pid, 15); p.wait(timeout=5)
except Exception:
    try: os.killpg(p.pid, 9)
    except Exception: pass
sys.stdout.write(clean(bytes(out[:CAP]))); print("\n<<RC %s>>" % p.returncode)
PY

echo "  ROOT=$ROOT；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# ===== 1 AC-261-01：開關。未開啟時沒有事件、不訂閱、工具正常（保留舊案例）=====
newcase off-default '{"permissions":{"mode":"Manual"}}' ""
(cd "$C/proj" && timeout 60 "$BIN" -p --mcp-config "$C/mcp.json" "read the ev resource" </dev/null 2>"$C/stderr" | head -200 > "$C/stdout"; echo "${PIPESTATUS[0]}" > "$C/rc")
echo "  [off-default] rc=$(cat "$C/rc") mcpEvents=$(MCP_EVENTS) events/stream=$(SUB) resources/subscribe=$(RESUB) 事件=$(EVS)"
if [ "$(MCP_EVENTS)" = 0 ] && [ "$(LISTED)" -ge 1 ] && [ "$(SUB)" = 0 ] && [ "$(RESUB)" = 0 ] && [ -z "$(EVS)" ]; then
  ok 1a "未設定開關（預設）：工具清單無 McpEvents、伺服器未收 events/stream 與 resources/subscribe、無 MCP ev267: 輸出"
else
  ng 1a "預設應關閉：mcpEvents=$(MCP_EVENTS) events/stream=$(SUB) resources/subscribe=$(RESUB) 事件=[$(EVS)]"
fi

newcase off-false '{"permissions":{"mode":"Manual"},"mcpEventSubscriptions":false}' ""
(cd "$C/proj" && timeout 60 "$BIN" -p --mcp-config "$C/mcp.json" "read the ev resource" </dev/null 2>"$C/stderr" | head -200 > "$C/stdout"; echo "${PIPESTATUS[0]}" > "$C/rc")
echo "  [off-false] rc=$(cat "$C/rc") mcpEvents=$(MCP_EVENTS) events/stream=$(SUB) resources/subscribe=$(RESUB)"
if [ "$(MCP_EVENTS)" = 0 ] && [ "$(LISTED)" -ge 1 ] && [ "$(SUB)" = 0 ] && [ "$(RESUB)" = 0 ] && [ -z "$(EVS)" ]; then
  ok 1b "mcpEventSubscriptions=false：不訂閱、無事件（與 off-default 只差開關值）"
else
  ng 1b "false 仍開啟：mcpEvents=$(MCP_EVENTS) events/stream=$(SUB) resources/subscribe=$(RESUB) 事件=[$(EVS)]"
fi

# ===== 2 AC-261-03／02：開啟後模型訂閱，使用者核准，事件送回主對話 =====
# 先送一則暖身訊息並等伺服器連上，再送會觸發訂閱的訊息；每一步等確定會發生的事件，不等固定時間。
newcase_on() { newcase "$1" '' "" CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS=1; }
steps() { # <核准選單的回答；空字串表示不會詢問>
  local ask='' push='' result='{"file":"'$C'/stub.log","has":"\"tool_result\": \\[\""},'
  if [ -n "$1" ]; then ask='{"wait":"Claude wants to subscribe to build.finished","t":30},{"sleep":0.5},{"send":"'$1'"},'; fi
  if [ "$1" = 1 ]; then push='{"file":"'$C'/rx.log","has":"events/stream"},{"touch":"'$C'/rx.log.push"},{"file":"'$C'/stub.log","has":"\"event\": true"},'; fi
  # 拒絕會結束回合，不再送請求；另送一則訊息，確認之後的請求也沒有事件。
  if [ "$1" = 2 ]; then result='{"sleep":1},{"send":"after\r"},{"file":"'$C'/stub.log","has":"\"n\": 2"},'; fi
  echo '[{"wait":"[>❯] ","t":25},{"file":"'$C'/rx.log","has":"tools/list"},{"send":"warm\r"},{"file":"'$C'/stub.log","has":"\"n\": 0"},{"sleep":1},{"send":"SUBSCRIBE-NOW\r"},'"$ask$result$push"'{"sleep":1},{"send":"/exit\r"},{"sleep":1}]'
}
show() { echo "  [$1] 詢問=$(ASKED) events/stream=$(SUB) resources/subscribe=$(RESUB) 事件送達=$(DELIVERED) mcpEvents=$(MCP_EVENTS) 未等到=$(MISSED) 結果=$(RESULT)"; }

newcase_on on-env; runpty "$(steps 1)"; show on-env
if [ "$(ASKED)" -ge 1 ] && [ "$(SUB)" = 1 ] && [ "$(DELIVERED)" -ge 1 ] && [ "$(RESUB)" = 0 ] && [ -z "$(EVS)" ] && [ "$(MISSED)" = 0 ]; then
  ok 2a "開啟訂閱：詢問後核准，伺服器收到 events/stream，推送的事件出現在後續模型請求；沒有 resources/subscribe 與自動輸出"
else
  ng 2a "開啟訂閱未達成，見 $C"
fi

# 對照：只差核准結果。
newcase_on on-env-decline; runpty "$(steps 2)"; show on-env-decline
if [ "$(ASKED)" -ge 1 ] && [ "$(SUB)" = 0 ] && [ "$(RESUB)" = 0 ] && [ "$(DELIVERED)" = 0 ] && [ "$(MISSED)" = 0 ]; then
  ok 2b "使用者拒絕：不送 events/stream、沒有事件"
else
  ng 2b "拒絕後的結果不符，見 $C"
fi

# 對照：只差 -p。伺服器照樣連線，但工具清單沒有 McpEvents。
newcase_on on-env-print
(cd "$C/proj" && timeout 60 "$BIN" -p --mcp-config "$C/mcp.json" "SUBSCRIBE-NOW" </dev/null 2>"$C/stderr" | head -200 > "$C/stdout"; echo "${PIPESTATUS[0]}" > "$C/rc"); show on-env-print
if [ "$(LISTED)" -ge 1 ] && [ "$(MCP_EVENTS)" = 0 ] && [ "$(SUB)" = 0 ] && [ "$(RESUB)" = 0 ] && [ -z "$(EVS)" ]; then
  ok 2c "-p 單次執行：沒有 McpEvents、不訂閱"
else
  ng 2c "-p 的結果不符，見 $C"
fi

# 對照：只差權限模式。
newcase_on on-env-bypass; runpty "$(steps '')" --permission-mode bypassPermissions; show on-env-bypass
if RESULT | grep -q 'cannot subscribe to MCP events in bypassPermissions mode' && [ "$(ASKED)" = 0 ] && [ "$(SUB)" = 0 ] && [ "$(MISSED)" = 0 ]; then
  ok 2d "bypassPermissions：訂閱被拒絕，不詢問、不送 events/stream"
else
  ng 2d "bypassPermissions 的結果不符，見 $C"
fi

exit $fail

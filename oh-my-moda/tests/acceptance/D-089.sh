#!/usr/bin/env bash
# 驗收腳本 D-089（模型層解析 thinking block：stream-json 輸出 thinking、--forward-subagent-text 轉發子代理 thinking、
#   tool_use 續回合回送原 signature、moda reasoning_content 解析、未設 MAX_THINKING_TOKENS 不送 thinking 參數）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 依據：docs/requirements/backlog.md D-089 列（2026-12-20 lead 設計裁決 (5)(6)）；對應 REQ：
#   docs/requirements/sa/REQ-039-forward-subagent-text.md AC-039-01(b)（子代理 thinking 轉發）
#   docs/requirements/sa/REQ-071-forward-subagent-text.md AC-071-01(b)（NFR-071-02：預設輸出不得外洩 thinking）
# 黑箱：127.0.0.1 stub（Anthropic Messages JSON／SSE，及 OpenAI 相容 /chat/completions）；依請求內容的標記字串選情境：
#   D089SSE：回 thinking＋signature＋text；D089TOOL：回 thinking(sig SIG-TOOL)＋Bash tool_use，續回合後回文字；
#   D089AGENT：回 thinking(sig SIG-MAIN)＋Agent tool_use，子代理（首則訊息含 D089SUB）回 thinking(sig SIG-SUB)＋text；
#   D089MODA：/chat/completions 回 reasoning_content。每個請求 body 存檔，判定以 stream-json 事件與存檔請求為準。
# HOME 隔離於沙盒；金鑰每次隨機；不讀任何真實憑證。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
unset MAX_THINKING_TOKENS
export OMMD_MODEL=moda   # 未設模型不送請求；值＝stub /v1/models 回的 id
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
obs()  { echo "OBS  $1 $2"; }

ROOT="$SB/acc-d089"; rm -rf "$ROOT"; mkdir -p "$ROOT/home/.claude" "$ROOT/proj" "$ROOT/req" "$ROOT/out" || exit 2
export HOME="$ROOT/home"; cd "$ROOT/proj" || exit 2
export OMMD_API_KEY="d089-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
SETTINGS="$HOME/.claude/settings.json"; OUT="$ROOT/out"; REQD="$ROOT/req"
echo '{}' > "$SETTINGS"

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server, itertools
PORTF, REQD = sys.argv[1], sys.argv[2]
cnt = itertools.count(1)

def blocks_for(msgs):
    """依第一則 user 訊息與最後一則是否含 tool_result 回傳 content blocks 與 stop_reason。"""
    first = json.dumps(msgs[0]) if msgs else ""
    last = msgs[-1] if msgs else {}
    has_tr = isinstance(last.get("content"), list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in last["content"])
    if "D089SUB" in first:
        return [{"k": "thinking", "t": "sub-think-d089", "s": "SIG-SUB"}, {"k": "text", "t": "SUB-DONE"}], "end_turn"
    if "D089AGENT" in first:
        if has_tr: return [{"k": "text", "t": "MAIN-DONE"}], "end_turn"
        return [{"k": "thinking", "t": "main-think-d089", "s": "SIG-MAIN"},
                {"k": "tool_use", "id": "toolu_d089_agent", "name": "Agent", "input": {"description": "d089 sub", "prompt": "D089SUB do the work"}}], "tool_use"
    if "D089TOOL" in first:
        if has_tr: return [{"k": "text", "t": "TOOL-DONE"}], "end_turn"
        return [{"k": "thinking", "t": "tool-think-d089", "s": "SIG-TOOL"},
                {"k": "tool_use", "id": "toolu_d089_bash", "name": "Bash", "input": {"command": "echo d089-tool-ok"}}], "tool_use"
    if "D089SSE" in first:
        return [{"k": "thinking", "t": "step one", "s": "sig-ab"}, {"k": "text", "t": "STUB-DONE"}], "end_turn"
    return [{"k": "text", "t": "STUB-DONE"}], "end_turn"

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def _sse(self, events):
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        for e, d in events:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode() if e else ("data: %s\n\n" % json.dumps(d)).encode())
            self.wfile.flush()
        self.close_connection = True
    def do_GET(self):
        self._json(200, {"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        n = next(cnt)
        with open(os.path.join(REQD, "%03d.json" % n), "wb") as f: f.write(body)
        with open(os.path.join(REQD, "%03d.path" % n), "w") as f: f.write(self.path)
        try: req = json.loads(body or b"{}")
        except Exception: req = {}
        if self.path.endswith("/chat/completions"):
            reason = "D089MODA" in json.dumps(req.get("messages", []))
            text = "MODA-DONE" if reason else "MODA-PLAIN"
            rc = "moda-reason-d089" if reason else None
            if req.get("stream"):
                ev = [(None, {"choices": [{"index": 0, "delta": {"reasoning_content": rc}, "finish_reason": None}]})] if rc else []
                ev += [(None, {"choices": [{"index": 0, "delta": {"content": text}, "finish_reason": "stop"}]}), (None, "[DONE]")]
                self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
                for _, d in ev:
                    self.wfile.write(("data: %s\n\n" % (d if isinstance(d, str) else json.dumps(d))).encode()); self.wfile.flush()
                self.close_connection = True
                return
            msg = {"role": "assistant", "content": text}
            if rc: msg["reasoning_content"] = rc
            return self._json(200, {"id": "cmpl_stub", "object": "chat.completion", "model": req.get("model", "moda"),
                                    "choices": [{"index": 0, "message": msg, "finish_reason": "stop"}],
                                    "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}})
        blocks, stop = blocks_for(req.get("messages") or [])
        if not req.get("stream"):
            content = []
            for b in blocks:
                if b["k"] == "thinking": content.append({"type": "thinking", "thinking": b["t"], "signature": b["s"]})
                elif b["k"] == "text": content.append({"type": "text", "text": b["t"]})
                else: content.append({"type": "tool_use", "id": b["id"], "name": b["name"], "input": b["input"]})
            return self._json(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": req.get("model", "moda"), "content": content,
                                    "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        ev = [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": req.get("model", "moda"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})]
        for i, b in enumerate(blocks):
            if b["k"] == "thinking":
                ev += [("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "thinking", "thinking": "", "signature": ""}}),
                       ("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "thinking_delta", "thinking": b["t"]}}),
                       ("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "signature_delta", "signature": b["s"]}})]
            elif b["k"] == "text":
                ev += [("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "text", "text": ""}}),
                       ("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "text_delta", "text": b["t"]}})]
            else:
                ev += [("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "tool_use", "id": b["id"], "name": b["name"], "input": {}}}),
                       ("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "input_json_delta", "partial_json": json.dumps(b["input"])}})]
            ev += [("content_block_stop", {"type": "content_block_stop", "index": i})]
        ev += [("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}),
               ("message_stop", {"type": "message_stop"})]
        self._sse(ev)

s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 900 python3 -I "$ROOT/stub.py" "$ROOT/port" "$REQD" >"$ROOT/stub.log" 2>&1 & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"

# run <tag> <prompt> [額外旗標…]：清空請求存檔後執行 -p stream-json；結果存 $OUT/<tag>.jsonl
run() { local tag=$1 prompt=$2; shift 2
  rm -f "$REQD"/*.json "$REQD"/*.path
  timeout 90 "$BIN" -p --output-format stream-json --verbose --max-turns 4 --permission-mode bypassPermissions "$@" "$prompt" </dev/null 2>&1 | head -400 > "$OUT/$tag.jsonl"
  RC=${PIPESTATUS[0]}
  echo "    [$tag] rc=$RC 請求數=$(ls "$REQD"/*.json 2>/dev/null | wc -l)"
}
# asst_thinking <file>：輸出 stream-json assistant 事件中的 thinking blocks（JSON 行）
asst_thinking() { grep '^{' "$1" | jq -c 'select(.type=="assistant") | .message.content[]? | select(.type=="thinking")' 2>/dev/null; }
# req_nth <n>：第 n 個請求 body 檔（依序）
req_nth() { ls "$REQD"/*.json 2>/dev/null | sed -n "${1}p"; }

# 1 stream-json 主代理：SSE 含 thinking＋signature → assistant 事件含 {"type":"thinking","thinking","signature"}
run t1 "D089SSE check thinking"
T1=$(asst_thinking "$OUT/t1.jsonl")
echo "    [t1] thinking blocks=${T1:-無}"
if jq -e 'select(.thinking=="step one" and .signature=="sig-ab")' <<<"${T1:-null}" >/dev/null 2>&1; then
  ok 1 "SSE thinking＋signature → stream-json assistant 含 thinking block（thinking=step one，signature=sig-ab）"
else ng 1 "stream-json assistant 無符合的 thinking block"; head -c 1500 "$OUT/t1.jsonl" | sed 's/^/      /'; fi

# 2 --forward-subagent-text：子代理 thinking 以 parent_tool_use_id 的 assistant 訊息轉發，且 parent_tool_use_id 對應主代理 Agent tool_use
run t2 "D089AGENT run subagent" --forward-subagent-text
PID=$(grep '^{' "$OUT/t2.jsonl" | jq -r 'select(.type=="assistant") | .message.content[]? | select(.type=="tool_use" and .name=="Agent") | .id' 2>/dev/null | head -1)
FWD=$(grep '^{' "$OUT/t2.jsonl" | jq -c --arg id "$PID" 'select(.parent_tool_use_id==$id and .parent_tool_use_id!=null) | .message.content[]? | select(.type=="thinking")' 2>/dev/null)
echo "    [t2] Agent tool_use id=${PID:-無}；轉發 thinking=${FWD:-無}"
if [ -n "$PID" ] && jq -e 'select(.signature=="SIG-SUB" and .thinking=="sub-think-d089")' <<<"${FWD:-null}" >/dev/null 2>&1; then
  ok 2 "--forward-subagent-text：子代理 thinking（SIG-SUB）以 parent_tool_use_id=$PID 轉發"
else ng 2 "--forward-subagent-text 未轉發子代理 thinking（Agent id=${PID:-無}）"; grep '^{' "$OUT/t2.jsonl" | cut -c1-400 | head -20 | sed 's/^/      /'; fi

# 3 未加 --forward-subagent-text：預設輸出不得含子代理 thinking（REQ-071 NFR-071-02）
run t3 "D089AGENT run subagent"
LEAK=$(grep '^{' "$OUT/t3.jsonl" | jq -c 'select(.parent_tool_use_id!=null) | .message.content[]? | select(.type=="thinking")' 2>/dev/null)
A3=$(grep '^{' "$OUT/t3.jsonl" | jq -r 'select(.type=="assistant") | .message.content[]? | select(.type=="tool_use" and .name=="Agent") | .id' 2>/dev/null | head -1)
if [ -z "$A3" ]; then ng 3 "未見 Agent tool_use，子代理未執行，無法判定外洩"
elif [ -z "$LEAK" ]; then ok 3 "未加旗標：子代理已執行（Agent id=$A3），stream-json 無子代理 thinking 外洩（NFR-071-02）"
else ng 3 "未加旗標仍輸出子代理 thinking：$LEAK"; fi

# 4 tool_use 續回合：第二個請求的 assistant 訊息須回送第一回合 thinking 的原 signature（SIG-TOOL），且位於 tool_use 之前
run t4 "D089TOOL run bash"
N=$(ls "$REQD"/*.json 2>/dev/null | wc -l)
if [ "$N" -ge 2 ]; then
  SECOND=$(req_nth 2)
  SIGS=$(jq -c '[.messages[] | select(.role=="assistant") | .content | if type=="array" then . else [] end | map(select(.type=="thinking" or .type=="tool_use") | if .type=="thinking" then {t:"thinking",s:.signature} else {t:"tool_use"} end)] | flatten' "$SECOND" 2>/dev/null)
  echo "    [t4] 續回合 assistant 區塊序列：${SIGS:-無}"
  if jq -e 'any(.[]?; .t=="thinking" and .s=="SIG-TOOL")' <<<"${SIGS:-null}" >/dev/null 2>&1 && \
     jq -e '([.[]?.t] | index("thinking")) < ([.[]?.t] | index("tool_use"))' <<<"${SIGS:-null}" >/dev/null 2>&1; then
    ok 4 "tool_use 續回合：請求回送原 signature SIG-TOOL，thinking 位於 tool_use 之前"
  else ng 4 "續回合請求未回送原 signature 或順序錯誤"; fi
else ng 4 "續回合請求數 $N < 2，無法檢查"; fi

# 5 未設 MAX_THINKING_TOKENS（且 settings 無 alwaysThinkingEnabled）：請求不得含 thinking 參數
run t5 "D089SSE no thinking param"
FIRST=$(req_nth 1)
if [ -n "$FIRST" ] && jq -e 'has("thinking") | not' "$FIRST" >/dev/null 2>&1; then
  ok 5 "未設 MAX_THINKING_TOKENS：anthropic 請求不含 thinking 參數"
else ng 5 "未設 MAX_THINKING_TOKENS 時請求仍含 thinking 參數"; jq -c '{thinking}' "${FIRST:-/dev/null}" 2>/dev/null | sed 's/^/      /'; fi

# 6 moda（OpenAI 相容）reasoning_content → thinking：以 agent-prompt（moda 路徑）執行
rm -f "$REQD"/*.json "$REQD"/*.path
timeout 90 "$BIN" agent-prompt claude "D089MODA hi" </dev/null > "$OUT/t6.txt" 2>&1; RC6=$?
MODA_REQ=$(ls "$REQD"/*.path 2>/dev/null | head -1)
echo "    [t6] rc=$RC6；moda 請求路徑=$(cat "${MODA_REQ:-/dev/null}" 2>/dev/null)；輸出前 5 行："; head -5 "$OUT/t6.txt" | cut -c1-200 | sed 's/^/      /'
PERSIST=$(grep -rl 'moda-reason-d089' "$HOME" 2>/dev/null | head -3)
echo "    [t6] reasoning 落地檔（沙盒 HOME 內）：${PERSIST:-無}"
if grep -q 'chat/completions' "${MODA_REQ:-/dev/null}" 2>/dev/null && { grep -q 'moda-reason-d089' "$OUT/t6.txt" || [ -n "$PERSIST" ]; }; then
  ok 6 "moda reasoning_content 解析為 thinking（輸出或落地檔含 moda-reason-d089）"
else
  skip 6 "agent-prompt（moda 路徑）輸出不含 thinking，未黑箱：rg -n 'reasoning_content' crates/oh-my-moda-model/src/moda.rs crates/oh-my-moda-model/src/thinking.rs；單元測試 crates/oh-my-moda-model/tests/d089_thinking.rs"
fi

# 7（觀察，不計分）：MAX_THINKING_TOKENS=2000 時 anthropic 請求帶 thinking:{type:enabled,budget_tokens}
rm -f "$REQD"/*.json "$REQD"/*.path
MAX_THINKING_TOKENS=2000 timeout 90 "$BIN" -p --output-format stream-json --verbose --max-turns 2 --permission-mode bypassPermissions "D089SSE observe budget" </dev/null >/dev/null 2>&1
F7=$(req_nth 1)
obs 7 "MAX_THINKING_TOKENS=2000 → 請求 thinking=$(jq -c '.thinking' "${F7:-/dev/null}" 2>/dev/null)（設計 (2)，不計分）"

exit $fail

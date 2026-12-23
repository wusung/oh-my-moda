#!/usr/bin/env bash
# 驗收腳本 SA-039（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-039-forward-subagent-text.md）
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 模型請求只打 127.0.0.1 stub（隨機假金鑰，記錄每個請求）：
#   主代理第一回合回 Agent tool_use（id=toolu_sa039_main）；子代理請求（首則 user 訊息以 SA039-SUBTASK 開頭）
#   回 thinking（SA039-SUB-THINK）＋text（SA039-SUB-TEXT）；主代理收到 tool_result 後回 SA039-MAIN-DONE；分類器回 allow。
# HOME＝$SB/SA-039-home-*；settings 權限 bypassPermissions（讓 Agent 工具實際執行）。約 30 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done

TS="$(date +%H%M%S)-$$"
ROOT="$SB/acc-sa039-$TS"; mkdir -p "$ROOT/tools" "$ROOT/proj" "$ROOT/out" || exit 2
export HOME="$SB/SA-039-home-$TS"; mkdir -p "$HOME/.ommd" || exit 2
printf '%s\n' '{"permissions":{"mode":"bypassPermissions"}}' > "$HOME/.ommd/settings.json"
export OMMD_API_KEY="sa039-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=moda-sa039

cat > "$ROOT/tools/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
PARENT = "toolu_sa039_main"
def text_of(x):
    if isinstance(x, str): return x
    if isinstance(x, list): return " ".join(text_of(b.get("text", "") if isinstance(b, dict) else b) for b in x)
    return ""
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda-sa039", "type": "model", "display_name": "moda-sa039"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        req = json.loads(raw); model = req.get("model") or "moda-sa039"
        msgs = req.get("messages") or []
        last = msgs[-1] if msgs else {}; lc = last.get("content")
        trs = [b for b in lc if isinstance(b, dict) and b.get("type") == "tool_result"] if isinstance(lc, list) else []
        if b"permission classifier" in raw: kind, blks = "classifier", [{"type": "text", "text": "allow"}]
        elif text_of((msgs[0] if msgs else {}).get("content")).strip().startswith("SA039-SUBTASK"):
            kind, blks = "sub", [{"type": "thinking", "thinking": "SA039-SUB-THINK pondering", "signature": "sig-sa039"},
                                 {"type": "text", "text": "SA039-SUB-TEXT hello from subagent"}]
        elif trs: kind, blks = "main-final", [{"type": "text", "text": "SA039-MAIN-DONE"}]
        else: kind, blks = "main", [{"type": "tool_use", "id": PARENT, "name": "Agent",
                                     "input": {"description": "sa039 probe", "prompt": "SA039-SUBTASK say hi", "subagent_type": "general-purpose"}}]
        with open(LOG, "a") as f:
            f.write(json.dumps({"path": self.path, "kind": kind, "stream": bool(req.get("stream")), "model": req.get("model"),
                                "tools": [t.get("name") for t in req.get("tools") or []]}, ensure_ascii=False) + "\n")
        stop = "tool_use" if blks[-1]["type"] == "tool_use" else "end_turn"
        if not req.get("stream"):
            if self.path.endswith("/chat/completions"):
                return self._json({"id": "c1", "object": "chat.completion", "model": model, "choices": [{"index": 0, "message": {"role": "assistant", "content": blks[-1].get("text", "")}, "finish_reason": "stop"}], "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}})
            return self._json({"id": "msg_sa039", "type": "message", "role": "assistant", "model": model, "content": blks,
                               "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 3, "output_tokens": 2}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        evs = [("message_start", {"type": "message_start", "message": {"id": "msg_sa039", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 3, "output_tokens": 0}}})]
        for i, b in enumerate(blks):
            if b["type"] == "text":
                st, ds = {"type": "text", "text": ""}, [{"type": "text_delta", "text": b["text"]}]
            elif b["type"] == "thinking":
                st, ds = {"type": "thinking", "thinking": ""}, [{"type": "thinking_delta", "thinking": b["thinking"]}, {"type": "signature_delta", "signature": b["signature"]}]
            else:
                st, ds = dict(b, input={}), [{"type": "input_json_delta", "partial_json": json.dumps(b["input"])}]
            evs.append(("content_block_start", {"type": "content_block_start", "index": i, "content_block": st}))
            for d in ds: evs.append(("content_block_delta", {"type": "content_block_delta", "index": i, "delta": d}))
            evs.append(("content_block_stop", {"type": "content_block_stop", "index": i}))
        evs += [("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 2}}),
                ("message_stop", {"type": "message_stop"})]
        for e, d in evs:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

LOG="$ROOT/stub.log"; : > "$LOG"
timeout 300 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$LOG" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
cd "$ROOT/proj" || exit 2
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# run <tag> [旗標…] → RC、OUT 檔、NSUB（子代理請求數）
run() { local tag=$1; shift; : > "$LOG"
  timeout 90 "$BIN" "$@" "SA-039 delegate test" </dev/null 2>&1 | head -200 > "$ROOT/out/$tag.txt"
  RC=${PIPESTATUS[0]}; cp "$LOG" "$ROOT/out/$tag.log"; OUT="$ROOT/out/$tag.txt"
  NSUB=$(jq -r 'select(.kind=="sub") | .kind' "$LOG" | grep -c .)
}
# 只取 JSON 行
jl() { grep '^{' "$1" | jq -c '.' 2>/dev/null; }
# 子代理轉發事件：type∈{assistant,user} 且 parent_tool_use_id 非 null
fwd() { jl "$1" | jq -c 'select((.type=="assistant" or .type=="user") and (.parent_tool_use_id // .message.parent_tool_use_id // null) != null)'; }

# ---------- AC-039-01：--print --output-format=stream-json --forward-subagent-text → 子代理 text/thinking 以 assistant/user 訊息輸出 ----------
run fwd -p --output-format stream-json --verbose --max-turns 4 --forward-subagent-text
FWD=$(fwd "$OUT")
TXT=$(jq -c 'select(.type=="assistant") | select([.message.content[]? | select(.type=="text") | .text] | join(" ") | test("SA039-SUB-TEXT"))' <<<"$FWD" | head -1)
THK=$(jq -c 'select(.type=="assistant") | select([.message.content[]? | select(.type=="thinking") | .thinking] | join(" ") | test("SA039-SUB-THINK"))' <<<"$FWD" | head -1)
echo "  rc=$RC；子代理請求=$NSUB；轉發事件數=$(grep -c . <<<"$FWD")"
echo "  轉發事件（前 3 筆）："; head -3 <<<"$FWD" | cut -c1-400 | sed 's/^/    /'
if [ "$RC" = 0 ] && [ "$NSUB" -ge 1 ] && [ -n "$TXT" ]; then ok 01a "子代理 text 以 assistant 訊息轉發：$(cut -c1-220 <<<"$TXT")"
else ng 01a "未見子代理 text 轉發（rc=$RC，子代理請求=$NSUB）"; head -20 "$OUT"; fi
if [ -n "$THK" ]; then ok 01b "子代理 thinking 以 assistant 訊息轉發：$(cut -c1-220 <<<"$THK")"
else
  ng 01b "子代理 thinking（SA039-SUB-THINK）未出現在轉發訊息中"
  echo "    輸出中含 SA039-SUB-THINK 的行數：$(grep -c 'SA039-SUB-THINK' "$OUT")"
fi

# ---------- AC-039-02：轉發訊息帶正確 parent_tool_use_id（＝主代理 Agent tool_use id） ----------
PIDS=$(jq -r '.parent_tool_use_id // .message.parent_tool_use_id' <<<"$FWD" | sort -u | tr '\n' ' ')
TOP=$(jq -r '.parent_tool_use_id // "<無頂層>"' <<<"$FWD" | sort -u | tr '\n' ' ')
if [ -n "$FWD" ] && [ "$PIDS" = "toolu_sa039_main " ] && [ "$TOP" = "toolu_sa039_main " ]; then
  ok 02 "全部轉發事件頂層 parent_tool_use_id=toolu_sa039_main（＝主代理 Agent tool_use id）"
else ng 02 "轉發事件 parent_tool_use_id：[$PIDS]；頂層：[$TOP]；期望全為 toolu_sa039_main"; fi
# 觀察：主代理自身事件的 parent_tool_use_id（CC 為 null）
info obs02 "主代理 assistant 事件 parent_tool_use_id 值：$(jl "$OUT" | jq -r 'select(.type=="assistant") | select([.message.content[]? | .text? // "" ] | join(" ") | test("SA039-MAIN-DONE")) | (.parent_tool_use_id|tostring)' | sort -u | tr '\n' ' ')"

# ---------- AC-039-03：未加旗標或非 print+stream-json → 不轉發 ----------
# 3a：-p stream-json 無旗標
run nofwd -p --output-format stream-json --verbose --max-turns 4
F3=$(fwd "$OUT"); A3=$(jl "$OUT" | jq -c 'select(.type=="assistant") | select(tostring | test("SA039-SUB-TEXT|SA039-SUB-THINK"))')
if [ "$RC" = 0 ] && [ "$NSUB" -ge 1 ] && [ -z "$F3" ] && [ -z "$A3" ]; then
  ok 03a "無 --forward-subagent-text：子代理有執行（請求 $NSUB 次）但無 parent_tool_use_id 事件、無子代理 assistant 訊息"
else ng 03a "無旗標：rc=$RC；子代理請求=$NSUB；轉發事件=$(head -2 <<<"$F3" | cut -c1-200)；子代理 assistant=$(head -1 <<<"$A3" | cut -c1-200)"; fi
# 3b：-p 文字輸出＋旗標 → 拒絕或不轉發
run text -p --output-format text --max-turns 4 --forward-subagent-text
if { [ "$RC" != 0 ] && grep -q 'forward-subagent-text' "$OUT" && [ "$NSUB" = 0 ]; } || { ! grep -q 'SA039-SUB-THINK\|parent_tool_use_id' "$OUT"; }; then
  ok 03b "-p --output-format text＋旗標：rc=$RC；子代理請求=$NSUB；輸出：$(head -2 "$OUT" | tr '\n' ' ' | cut -c1-200)"
else ng 03b "text 模式仍轉發：rc=$RC；$(head -5 "$OUT" | tr '\n' ' ' | cut -c1-300)"; fi
# 3c：-p 單一 json 輸出＋旗標
run json -p --output-format json --max-turns 4 --forward-subagent-text
if { [ "$RC" != 0 ] && grep -q 'forward-subagent-text' "$OUT" && [ "$NSUB" = 0 ]; } || { ! grep -q 'SA039-SUB-THINK\|parent_tool_use_id' "$OUT"; }; then
  ok 03c "-p --output-format json＋旗標：rc=$RC；子代理請求=$NSUB；輸出：$(head -2 "$OUT" | tr '\n' ' ' | cut -c1-200)"
else ng 03c "json 模式仍轉發：rc=$RC；$(head -5 "$OUT" | tr '\n' ' ' | cut -c1-300)"; fi
# 3d：無 --print（stream-json＋旗標）→ 拒絕（不進入互動，不送請求；錯誤訊息含 requires --print）
run noprint --output-format stream-json --forward-subagent-text
if [ "$RC" != 0 ] && [ "$RC" != 124 ] && grep -q 'requires --print' "$OUT" && [ ! -s "$LOG" ]; then
  ok 03d "無 --print：rc=$RC，未送模型請求；訊息：$(head -2 "$OUT" | tr '\n' ' ' | cut -c1-200)"
else ng 03d "無 --print：rc=$RC；stub 請求=$(grep -c . "$LOG")；$(head -5 "$OUT" | tr '\n' ' ' | cut -c1-300)"; fi

info obs "子代理請求 model 欄位（D-074 觀察）：$(jq -r 'select(.kind=="sub") | .model // "<無>"' "$ROOT"/out/fwd.log | sort | uniq -c | tr '\n' ' ')"
exit $fail
